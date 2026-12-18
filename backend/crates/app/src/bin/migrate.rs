#[path = "migrate/text.rs"]
mod text;

use app::history::{self, ARCHIVE, HistoryError, State};
use module_kit::module::Module;
use module_kit::seeds::Seed;
use server::configuration::get_configuration;
use server::infra::pg_role_templates::PgRoleTemplates;
use server::seeds::{merged_seeds, run_seed_downs, run_seeds};
use server::service::role_templates::build_catalog;
use sqlx::migrate::Migrator;
use sqlx::postgres::PgConnectOptions;
use sqlx::{Connection, Executor, PgConnection, PgPool};
use std::collections::HashSet;
use std::env;
use std::process::ExitCode;

// Reset wipes app-owned objects in-place instead of DROP/CREATE DATABASE:
// managed Postgres (e.g. OVH) rejects connecting to template1 and forbids
// dropping databases. Extension objects (postgis' spatial_ref_sys, geometry
// type, pgcrypto) are skipped via pg_depend deptype='e' because the app user
// is not allowed to recreate them. Only the target `schema` is touched.
fn reset_sql(schema: &str) -> String {
    format!(
        r#"
DO $$
DECLARE
    r RECORD;
BEGIN
    FOR r IN
        SELECT c.relname
        FROM pg_class c
        JOIN pg_namespace n ON n.oid = c.relnamespace
        WHERE n.nspname = '{schema}'
          AND c.relkind = 'r'
          AND NOT EXISTS (
              SELECT 1 FROM pg_depend d WHERE d.objid = c.oid AND d.deptype = 'e'
          )
    LOOP
        EXECUTE format('DROP TABLE IF EXISTS %I.%I CASCADE', '{schema}', r.relname);
    END LOOP;

    FOR r IN
        SELECT t.typname
        FROM pg_type t
        JOIN pg_namespace n ON n.oid = t.typnamespace
        WHERE n.nspname = '{schema}'
          AND t.typtype = 'e'
          AND NOT EXISTS (
              SELECT 1 FROM pg_depend d WHERE d.objid = t.oid AND d.deptype = 'e'
          )
    LOOP
        EXECUTE format('DROP TYPE IF EXISTS %I.%I CASCADE', '{schema}', r.typname);
    END LOOP;
END $$;
"#
    )
}

// Reject anything that isn't a bare identifier: `schema` is interpolated into
// dynamic SQL (reset_sql / ensure_schema), so this is the injection guard.
fn validate_schema(schema: &str) -> Result<(), Box<dyn std::error::Error>> {
    let ok = !schema.is_empty()
        && schema
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_')
        && !schema.as_bytes()[0].is_ascii_digit();
    if ok {
        Ok(())
    } else {
        Err(format!("invalid schema name: {schema:?} (expected [A-Za-z_][A-Za-z0-9_]*)").into())
    }
}

async fn ensure_schema(
    conn: &mut PgConnection,
    schema: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    conn.execute(format!(r#"CREATE SCHEMA IF NOT EXISTS "{schema}""#).as_str())
        .await?;
    Ok(())
}

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(code) => code,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<ExitCode, Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let cmd = args.next().unwrap_or_else(|| "up".into());
    let flags: Vec<String> = args.collect();
    let with_seed = flags.iter().any(|f| f == "--with-seed");
    let schema_override = flags
        .iter()
        .position(|f| f == "--schema")
        .and_then(|i| flags.get(i + 1))
        .cloned();

    if matches!(cmd.as_str(), "-h" | "--help" | "help") {
        print_usage();
        return Ok(ExitCode::SUCCESS);
    }
    if !matches!(
        cmd.as_str(),
        "up" | "run" | "info" | "status" | "reset" | "seed" | "seed-down"
    ) {
        eprintln!("error: unknown command '{cmd}'\n");
        print_usage();
        return Ok(ExitCode::from(2));
    }

    let (app_options, schema) = resolve_options(schema_override)?;
    let modules = app::modules::registered();
    let migrator = server::migrations::migrator(&modules).await?;
    let seeds = || merged_seeds(&modules);

    match cmd.as_str() {
        "up" | "run" => {
            let mut conn = PgConnection::connect_with(&app_options).await?;
            ensure_schema(&mut conn, &schema).await?;
            if !migrate_and_print(&mut conn, &schema, &migrator).await {
                return Ok(ExitCode::FAILURE);
            }
            println!("Migrations applied");
            conn.close().await?;
            if with_seed {
                let pool = PgPool::connect_with(app_options).await?;
                apply_seeds(&pool, &modules, &seeds()?).await?;
            }
        }
        "info" | "status" => {
            let mut conn = PgConnection::connect_with(&app_options).await?;
            return status(&mut conn, &schema, &migrator).await;
        }
        "reset" => {
            let mut conn = PgConnection::connect_with(&app_options).await?;
            ensure_schema(&mut conn, &schema).await?;
            conn.execute(reset_sql(&schema).as_str()).await?;
            if !migrate_and_print(&mut conn, &schema, &migrator).await {
                return Ok(ExitCode::FAILURE);
            }
            println!("Schema '{schema}' wiped and migrated");
            conn.close().await?;
            if with_seed {
                let pool = PgPool::connect_with(app_options).await?;
                apply_seeds(&pool, &modules, &seeds()?).await?;
            }
        }
        "seed" => {
            let pool = PgPool::connect_with(app_options).await?;
            apply_seeds(&pool, &modules, &seeds()?).await?;
        }
        "seed-down" => {
            let pool = PgPool::connect_with(app_options).await?;
            revert_seeds(&pool, &seeds()?).await?;
        }
        other => unreachable!("the command '{other}' was checked above"),
    }
    Ok(ExitCode::SUCCESS)
}

/// Prints what happened and tells whether the database is migrated.
async fn migrate_and_print(conn: &mut PgConnection, schema: &str, migrator: &Migrator) -> bool {
    let (pending, was_legacy) = match history::state(conn, migrator).await {
        Ok(State::Legacy { pending }) => (describe_old(&pending), true),
        _ => (Vec::new(), false),
    };
    let result = history::migrate(conn, schema, migrator).await;
    text::up(&pending, was_legacy, &result).print();
    result.is_ok()
}

async fn status(
    conn: &mut PgConnection,
    schema: &str,
    migrator: &Migrator,
) -> Result<ExitCode, Box<dyn std::error::Error>> {
    // With a search path of two schemas a missing one would read the other's
    // bookkeeping, and nothing here may create it.
    let exists: bool =
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM pg_namespace WHERE nspname = $1)")
            .bind(schema)
            .fetch_one(&mut *conn)
            .await?;
    let state = if exists {
        match history::state(conn, migrator).await {
            Ok(state) => state,
            Err(error) => return Ok(fail(text::error(&error))),
        }
    } else {
        State::Empty
    };
    match state {
        State::Mixed { old, new } => Ok(fail(text::error(&HistoryError::Mixed { old, new }))),
        State::Empty | State::Current => {
            let applied = if exists {
                history::applied_versions(conn).await?
            } else {
                Vec::new()
            };
            let applied: HashSet<i64> = applied.into_iter().collect();
            for line in text::marked_list(migrator, &applied) {
                println!("{line}");
            }
            Ok(ExitCode::SUCCESS)
        }
        State::Legacy { pending } => {
            let total = ARCHIVE.iter().count();
            let rehearsal = if pending.is_empty() {
                match history::rehearse(conn, schema, migrator).await {
                    Ok(differences) => Some(differences),
                    Err(error) => return Ok(fail(text::error(&error))),
                }
            } else {
                None
            };
            let pending = describe_old(&pending);
            let later: Vec<_> = migrator
                .iter()
                .filter(|m| m.version > history::LAST_BASE && !m.migration_type.is_down_migration())
                .map(|m| (m.version, m.description.to_string()))
                .collect();
            let status = text::LegacyStatus {
                applied: total - pending.len(),
                total,
                pending: &pending,
                later: &later,
                bases: migrator
                    .iter()
                    .filter(|m| {
                        m.version <= history::LAST_BASE && !m.migration_type.is_down_migration()
                    })
                    .count(),
            };
            let (lines, ready) = text::legacy_status(&status, rehearsal.as_deref());
            lines.print();
            Ok(if ready {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            })
        }
    }
}

fn fail(stderr: Vec<String>) -> ExitCode {
    text::Lines {
        stdout: Vec::new(),
        stderr,
    }
    .print();
    ExitCode::FAILURE
}

fn describe_old(versions: &[i64]) -> Vec<text::Pending> {
    versions
        .iter()
        .map(|version| {
            let description = ARCHIVE
                .iter()
                .find(|migration| migration.version == *version)
                .map(|migration| migration.description.to_string())
                .unwrap_or_default();
            (*version, description)
        })
        .collect()
}

/// The seeds copy the role templates into their organizations, and only the
/// server start creates those; so reconcile first.
async fn apply_seeds(
    pool: &PgPool,
    modules: &[Box<dyn Module>],
    seeds: &[(String, Seed)],
) -> Result<(), Box<dyn std::error::Error>> {
    PgRoleTemplates::new(pool.clone())
        .reconcile(&build_catalog(modules)?)
        .await?;
    let count = run_seeds(pool, seeds).await?;
    println!("{count} seed file(s) applied");
    Ok(())
}

async fn revert_seeds(
    pool: &PgPool,
    seeds: &[(String, Seed)],
) -> Result<(), Box<dyn std::error::Error>> {
    let count = run_seed_downs(pool, seeds).await?;
    if count == 0 {
        println!("No seed-down files found");
    } else {
        println!("{count} seed-down file(s) applied");
    }
    Ok(())
}

fn resolve_options(
    schema_override: Option<String>,
) -> Result<(PgConnectOptions, String), Box<dyn std::error::Error>> {
    if let Ok(url) = env::var("DATABASE_URL") {
        let schema = schema_override
            .or_else(|| env::var("APP_DATABASE__SCHEMA").ok())
            .unwrap_or_else(|| "public".into());
        validate_schema(&schema)?;
        let options = url.parse::<PgConnectOptions>()?.options([(
            "search_path",
            server::configuration::search_path_for(&schema),
        )]);
        Ok((options, schema))
    } else {
        let mut db = get_configuration()?.database;
        if let Some(schema) = schema_override {
            db.schema = schema;
        }
        validate_schema(&db.schema)?;
        Ok((db.connection_options(), db.schema))
    }
}

fn print_usage() {
    eprintln!(
        "Usage: migrate [up|info|reset|seed|seed-down|help] [--with-seed] [--schema NAME]\n\
         \n\
         Commands:\n\
           up         Apply all pending migrations (default); switches a database of the\n\
                      old migration history to the new one\n\
           info       Show applied/pending migrations; on the old history, whether it can be switched\n\
           reset      Wipe all app tables/types in the target schema, then migrate (DESTRUCTIVE)\n\
           seed       Apply the seed files of the core and the registered modules (dev/demo data)\n\
           seed-down  Apply all *.down.sql files in reverse order to remove seed data\n\
           help       Show this message\n\
         \n\
         Flags:\n\
           --with-seed   After up/reset, also apply all seed files\n\
           --schema NAME Target schema (default: public, or APP_DATABASE__SCHEMA)\n\
         \n\
         Configuration: reads APP_DATABASE__* env vars (same as the server),\n\
         or DATABASE_URL as override."
    );
}
