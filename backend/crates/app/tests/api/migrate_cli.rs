//! The `migrate` binary against a database of its own. `DATABASE_URL` is set
//! per call and the rest of the environment is dropped, so that a shell that
//! exports a shared development database is never reached.

use std::process::Stdio;

use app::history::{ARCHIVE, LAST_BASE};
use server::migrations::history_until;
use sqlx::{Connection, Executor, PgPool};
use tokio::process::Command;

use crate::history_support::{
    V0_9_0, all_migrations, bases, bookkeeping, database_after, legacy_database,
};

const CLOSING: &str = "Nothing was switched. Old migrations that were applied stay applied; a server older than the last of them no longer fits this database.";

struct Output {
    code: i32,
    stdout: String,
    stderr: String,
}

impl Output {
    fn stdout_lines(&self) -> Vec<&str> {
        self.stdout.lines().collect()
    }

    fn stderr_lines(&self) -> Vec<&str> {
        self.stderr.lines().collect()
    }
}

fn url(pool: &PgPool) -> String {
    let options = pool.connect_options();
    format!(
        "postgres://postgres:postgres@{}:{}/{}",
        options.get_host(),
        options.get_port(),
        options.get_database().expect("the pool names a database"),
    )
}

async fn migrate_at(database_url: &str, args: &[&str]) -> Output {
    let output = Command::new(env!("CARGO_BIN_EXE_migrate"))
        .args(args)
        .env_clear()
        .env("DATABASE_URL", database_url)
        .stdin(Stdio::null())
        .output()
        .await
        .expect("the migrate binary runs");
    Output {
        code: output.status.code().expect("no signal"),
        stdout: String::from_utf8(output.stdout).unwrap(),
        stderr: String::from_utf8(output.stderr).unwrap(),
    }
}

async fn migrate(pool: &PgPool, args: &[&str]) -> Output {
    migrate_at(&url(pool), args).await
}

async fn schemas(pool: &PgPool) -> Vec<String> {
    sqlx::query_scalar("SELECT nspname::text FROM pg_namespace ORDER BY nspname")
        .fetch_all(pool)
        .await
        .unwrap()
}

async fn applied_old_migrations(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM _sqlx_migrations")
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn with_extra_index(pool: &PgPool) {
    pool.execute("CREATE INDEX by_hand ON vehicles (model)")
        .await
        .unwrap();
}

async fn assert_bookkeeping_is_the_bases(pool: &PgPool) {
    let versions: Vec<i64> = sqlx::query_scalar("SELECT version FROM _sqlx_migrations ORDER BY 1")
        .fetch_all(pool)
        .await
        .unwrap();
    let expected: Vec<i64> = bases().await.iter().map(|m| m.version).collect();
    assert_eq!(versions, expected);
}

#[tokio::test]
async fn up_on_an_empty_database_prints_what_it_printed_before() {
    let pool = testkit::empty_database().await;

    let output = migrate(&pool, &["up"]).await;

    assert_eq!(output.code, 0, "{}", output.stderr);
    assert_eq!(output.stdout, "Migrations applied\n");
    assert_eq!(output.stderr, "");
    assert_eq!(
        applied_old_migrations(&pool).await as usize,
        all_migrations().await.iter().count()
    );
}

#[tokio::test]
async fn up_switches_and_prints_the_row_counts() {
    let pool = legacy_database(i64::MAX).await;

    let output = migrate(&pool, &["up"]).await;

    assert_eq!(output.code, 0, "{}", output.stderr);
    assert_eq!(
        output.stdout_lines(),
        [
            "switched to the new migration history: 107 rows of _sqlx_migrations became 5",
            "sensor_data: 3 before, 3 after",
            "sensor_data_ability_values: 6 before, 6 after",
            "sensor_quality_acknowledgements: 1 before, 1 after",
            "Migrations applied",
        ]
    );
    assert_eq!(output.stderr, "");
    assert_bookkeeping_is_the_bases(&pool).await;

    let again = migrate(&pool, &["up"]).await;
    assert_eq!(again.code, 0);
    assert_eq!(again.stdout, "Migrations applied\n");
}

#[tokio::test]
async fn up_lists_the_old_migrations_it_applied_first() {
    let pool = legacy_database(V0_9_0).await;

    let output = migrate(&pool, &["up"]).await;

    assert_eq!(output.code, 0, "{}", output.stderr);
    let lines = output.stdout_lines();
    let applied: Vec<&&str> = lines
        .iter()
        .filter(|line| line.starts_with("applied old migration "))
        .collect();
    assert_eq!(applied.len(), 18, "{lines:#?}");
    assert!(
        lines.contains(
            &"switched to the new migration history: 107 rows of _sqlx_migrations became 5"
        )
    );
    assert_eq!(lines.last(), Some(&"Migrations applied"));
    assert_bookkeeping_is_the_bases(&pool).await;
}

#[tokio::test]
async fn up_reports_a_deviation_and_fails() {
    let pool = legacy_database(i64::MAX).await;
    with_extra_index(&pool).await;
    let before = bookkeeping(&pool).await;

    let output = migrate(&pool, &["up"]).await;

    assert_eq!(output.code, 1);
    let lines = output.stderr_lines();
    assert_eq!(lines.last(), Some(&CLOSING), "{lines:#?}");
    assert!(
        lines
            .iter()
            .any(|line| line.starts_with("only here: index vehicles CREATE INDEX by_hand ")),
        "{lines:#?}"
    );
    assert!(!output.stdout.contains("Migrations applied"));
    assert!(!output.stderr.contains("Error:"), "{}", output.stderr);
    assert_eq!(bookkeeping(&pool).await, before);
}

#[tokio::test]
async fn a_deviation_after_old_migrations_names_them() {
    let pool = legacy_database(V0_9_0).await;
    pool.execute("INSERT INTO sensor_models (id, name) VALUES (gen_random_uuid(), 'by hand')")
        .await
        .unwrap();

    let output = migrate(&pool, &["up"]).await;

    assert_eq!(output.code, 1);
    assert_eq!(
        output
            .stdout_lines()
            .iter()
            .filter(|line| line.starts_with("applied old migration "))
            .count(),
        18
    );
    assert_eq!(output.stderr_lines().last(), Some(&CLOSING));
    assert!(
        output.stderr.contains("only here: model by hand"),
        "{}",
        output.stderr
    );
}

#[tokio::test]
async fn status_writes_nothing() {
    let clean = legacy_database(i64::MAX).await;
    let deviating = legacy_database(i64::MAX).await;
    with_extra_index(&deviating).await;
    let behind = legacy_database(V0_9_0).await;

    for (pool, code) in [(&clean, 0), (&deviating, 1), (&behind, 0)] {
        let rows = bookkeeping(pool).await;
        let schemas_before = schemas(pool).await;

        let output = migrate(pool, &["status"]).await;

        assert_eq!(output.code, code, "{}{}", output.stdout, output.stderr);
        assert_eq!(bookkeeping(pool).await, rows);
        assert_eq!(schemas(pool).await, schemas_before);
    }

    let output = migrate(&clean, &["status"]).await;
    assert_eq!(
        output.stdout_lines(),
        [
            "old history, 107 of 107 applied",
            "ready to switch: 107 rows become 5"
        ]
    );

    let output = migrate(&deviating, &["status"]).await;
    assert!(
        output
            .stdout
            .contains("only here: index vehicles CREATE INDEX by_hand ")
            || output
                .stderr
                .contains("only here: index vehicles CREATE INDEX by_hand "),
        "{}{}",
        output.stdout,
        output.stderr
    );

    let output = migrate(&behind, &["status"]).await;
    let lines = output.stdout_lines();
    assert_eq!(lines[0], "old history, 89 of 107 applied");
    assert_eq!(
        lines.iter().filter(|line| line.starts_with("[ ] ")).count(),
        18
    );
    assert_eq!(
        lines.last(),
        Some(&"the comparison needs them applied; rehearse on a restored backup")
    );
}

#[tokio::test]
async fn status_of_a_schema_that_does_not_exist_creates_nothing() {
    let pool = testkit::empty_database().await;
    let before = schemas(&pool).await;

    let output = migrate(&pool, &["status", "--schema", "tenant_x"]).await;

    assert_eq!(output.code, 0, "{}", output.stderr);
    assert!(output.stdout.lines().all(|line| line.starts_with("[ ] ")));
    assert_eq!(schemas(&pool).await, before);
    let tables: i64 =
        sqlx::query_scalar("SELECT count(*) FROM pg_tables WHERE tablename = '_sqlx_migrations'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(tables, 0);
}

#[tokio::test]
async fn status_of_the_new_history_marks_what_is_applied() {
    let pool = database_after(&history_until(&all_migrations().await, LAST_BASE)).await;

    let output = migrate(&pool, &["info"]).await;

    assert_eq!(output.code, 0);
    assert_eq!(output.stdout_lines().len(), 5);
    assert!(output.stdout.lines().all(|line| line.starts_with("[x] ")));
}

#[tokio::test]
async fn status_on_an_unreachable_database_fails() {
    let output = migrate_at(
        "postgres://postgres:postgres@127.0.0.1:1/postgres",
        &["status"],
    )
    .await;

    assert_eq!(output.code, 1);
    assert_eq!(output.stdout, "");
    assert!(output.stderr.starts_with("error: "), "{}", output.stderr);
    assert!(!output.stderr.contains("Error:"), "{}", output.stderr);
}

#[tokio::test]
async fn both_histories_at_once_fail_up_and_status() {
    let pool = legacy_database(i64::MAX).await;
    pool.execute(
        format!("INSERT INTO _sqlx_migrations VALUES ({LAST_BASE}, '', now(), true, '', 0)")
            .as_str(),
    )
    .await
    .unwrap();
    let before = bookkeeping(&pool).await;

    for command in ["up", "status"] {
        let output = migrate(&pool, &[command]).await;

        assert_eq!(output.code, 1, "{command}");
        let lines = output.stderr_lines();
        assert_eq!(lines.len(), 1, "{lines:#?}");
        assert!(lines[0].starts_with("error: "), "{}", lines[0]);
        assert!(lines[0].contains("20261218100400"), "{}", lines[0]);
        assert!(lines[0].contains("107"), "{}", lines[0]);
        assert!(lines[0].contains("20240825201224"), "{}", lines[0]);
        assert_eq!(output.stdout, "");
    }
    assert_eq!(bookkeeping(&pool).await, before);
}

#[tokio::test]
async fn a_version_nobody_knows_is_explained() {
    let pool = database_after(&bases().await).await;
    pool.execute("INSERT INTO _sqlx_migrations VALUES (20991231000000, '', now(), true, '', 0)")
        .await
        .unwrap();

    let output = migrate(&pool, &["up"]).await;

    assert_eq!(output.code, 1);
    assert!(
        output
            .stderr
            .contains("migration 20991231000000 is applied but neither the core"),
        "{}",
        output.stderr
    );
}

#[tokio::test]
async fn a_version_nobody_knows_in_the_old_history_is_explained() {
    let pool = legacy_database(i64::MAX).await;
    pool.execute("INSERT INTO _sqlx_migrations VALUES (20991231000000, '', now(), true, '', 0)")
        .await
        .unwrap();
    let before = bookkeeping(&pool).await;

    let output = migrate(&pool, &["up"]).await;

    assert_eq!(output.code, 1);
    assert!(
        output
            .stderr
            .contains("20991231000000, which this image does not know")
            && output.stderr.contains("newer image"),
        "{}",
        output.stderr
    );
    assert_eq!(output.stderr_lines().last(), Some(&CLOSING));
    assert_eq!(bookkeeping(&pool).await, before);
}

#[tokio::test]
async fn reset_with_seed_leaves_an_old_database_on_the_bases() {
    let pool = legacy_database(i64::MAX).await;

    let output = migrate(&pool, &["reset", "--with-seed"]).await;

    assert_eq!(output.code, 0, "{}{}", output.stdout, output.stderr);
    assert!(output.stdout.contains("Schema 'public' wiped and migrated"));
    assert_bookkeeping_is_the_bases(&pool).await;
    let role: String = sqlx::query_scalar(
        "SELECT r.name FROM role_assignments a JOIN roles r ON r.id = a.role_id
          WHERE a.user_id = '01980000-0000-7000-8001-000000000001'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(role, "Administrator");
}

#[tokio::test]
async fn up_works_in_a_schema_other_than_public() {
    let pool = database_after(&all_migrations().await).await;
    let public = bookkeeping(&pool).await;
    let mut conn = sqlx::PgConnection::connect(&url(&pool)).await.unwrap();
    conn.execute("CREATE SCHEMA tenant_x; SET search_path TO tenant_x, public;")
        .await
        .unwrap();
    ARCHIVE.run(&mut conn).await.unwrap();
    conn.execute(
        "INSERT INTO sensors (id, model_id, type, organization_id)
           SELECT 'probe', m.id, 'lorawan', o.id
             FROM sensor_models m, organizations o
            WHERE m.name = 'EcoDrizzler' AND o.parent_id IS NULL;
         INSERT INTO sensor_data (id, sensor_id, data) VALUES (gen_random_uuid(), 'probe', '{}');",
    )
    .await
    .unwrap();

    let output = migrate(&pool, &["up", "--schema", "tenant_x"]).await;

    assert_eq!(output.code, 0, "{}", output.stderr);
    assert!(
        output.stdout.contains("sensor_data: 1 before, 1 after"),
        "{}",
        output.stdout
    );
    let versions: Vec<i64> =
        sqlx::query_scalar("SELECT version FROM tenant_x._sqlx_migrations ORDER BY 1")
            .fetch_all(&pool)
            .await
            .unwrap();
    let expected: Vec<i64> = bases().await.iter().map(|m| m.version).collect();
    assert_eq!(versions, expected);
    assert_eq!(bookkeeping(&pool).await, public);
}

#[tokio::test]
async fn a_rerun_after_a_deviation_lists_no_old_migration_again() {
    let pool = legacy_database(V0_9_0).await;
    with_extra_index(&pool).await;

    let first = migrate(&pool, &["up"]).await;
    let after_first = bookkeeping(&pool).await;
    let second = migrate(&pool, &["up"]).await;

    let applied = |output: &Output| {
        output
            .stdout_lines()
            .iter()
            .filter(|line| line.starts_with("applied old migration "))
            .count()
    };
    for output in [&first, &second] {
        assert_eq!(output.code, 1);
        assert!(
            output
                .stderr
                .contains("only here: index vehicles CREATE INDEX by_hand "),
            "{}",
            output.stderr
        );
        assert_eq!(output.stderr_lines().last(), Some(&CLOSING));
    }
    assert_eq!(applied(&first), 18);
    assert_eq!(applied(&second), 0);
    assert_eq!(bookkeeping(&pool).await, after_first);
    assert_eq!(
        applied_old_migrations(&pool).await as usize,
        ARCHIVE.iter().count()
    );
    let scratch: i64 =
        sqlx::query_scalar("SELECT count(*) FROM pg_namespace WHERE nspname = '_history_check'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(scratch, 0);
}
