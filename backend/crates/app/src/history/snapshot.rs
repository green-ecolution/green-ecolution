//! What a schema holds, as one line per object, so that two schemas compare
//! without regard to the order their objects and columns were created in.

use std::collections::BTreeSet;

use sqlx::{Connection, Executor, PgConnection, Postgres, Transaction, migrate::Migrator};

const SCRATCH_SCHEMA: &str = "_history_check";

/// Owners and grants are left out, they differ per instance on purpose. So are
/// valid NOT NULL constraints (`contype = 'n'`, PostgreSQL 18): the column line
/// covers them, and their names depend on how a table came to be. One that is
/// NOT VALID counts, because the column claims to be NOT NULL all the same.
/// Of the extensions only those the bases ask for count; images and managed
/// servers bring others along.
const OBJECTS: &str = r"
WITH ns AS (SELECT oid FROM pg_namespace WHERE nspname = $1),
ext AS (SELECT classid, objid FROM pg_depend WHERE deptype = 'e'),
rel AS (SELECT c.* FROM pg_class c JOIN ns ON c.relnamespace = ns.oid WHERE c.relname <> '_sqlx_migrations'
        AND NOT EXISTS (SELECT 1 FROM ext WHERE classid = 'pg_class'::regclass AND objid = c.oid)),
typ AS (SELECT t.* FROM pg_type t JOIN ns ON t.typnamespace = ns.oid
        WHERE NOT EXISTS (SELECT 1 FROM ext WHERE classid = 'pg_type'::regclass AND objid = t.oid))
SELECT 'table '||relname||' kind='||relkind::text||' persistence='||relpersistence::text
    ||' rls='||relrowsecurity||' forced='||relforcerowsecurity
  FROM rel WHERE relkind IN ('r','p','v','m','S')
UNION ALL SELECT 'column '||r.relname||'.'||a.attname||' '||format_type(a.atttypid, a.atttypmod)||' notnull='||a.attnotnull
    ||' default='||coalesce(pg_get_expr(d.adbin, d.adrelid, true), '-')||' generated='||a.attgenerated::text||' identity='||a.attidentity::text
    ||coalesce(' collate='||l.collname, '')
  FROM rel r JOIN pg_attribute a ON a.attrelid = r.oid AND a.attnum > 0 AND NOT a.attisdropped
  JOIN pg_type t ON t.oid = a.atttypid
  LEFT JOIN pg_collation l ON l.oid = a.attcollation AND a.attcollation <> t.typcollation
  LEFT JOIN pg_attrdef d ON d.adrelid = r.oid AND d.adnum = a.attnum WHERE r.relkind IN ('r','p')
UNION ALL SELECT 'constraint '||r.relname||CASE k.contype WHEN 'n' THEN '' ELSE '.'||k.conname END
    ||' '||pg_get_constraintdef(k.oid, true)||' valid='||k.convalidated
  FROM rel r JOIN pg_constraint k ON k.conrelid = r.oid WHERE k.contype <> 'n' OR NOT k.convalidated
UNION ALL SELECT 'index '||r.relname||' '||pg_get_indexdef(i.indexrelid, 0, true)||' valid='||i.indisvalid
  FROM rel r JOIN pg_index i ON i.indrelid = r.oid WHERE r.relkind IN ('r','p')
UNION ALL SELECT 'trigger '||r.relname||' '||pg_get_triggerdef(t.oid, true)||' '||t.tgenabled::text
  FROM rel r JOIN pg_trigger t ON t.tgrelid = r.oid WHERE NOT t.tgisinternal
-- These enforce the foreign keys; their own names contain OIDs.
UNION ALL SELECT 'internal trigger '||r.relname||'.'||coalesce(k.conname, '-')||' '||t.tgenabled::text
  FROM rel r JOIN pg_trigger t ON t.tgrelid = r.oid LEFT JOIN pg_constraint k ON k.oid = t.tgconstraint
  WHERE t.tgisinternal AND t.tgenabled <> 'O'
UNION ALL SELECT 'rule '||r.relname||' '||regexp_replace(pg_get_ruledef(w.oid, true), '\s+', ' ', 'g')||' '||w.ev_enabled::text
  FROM rel r JOIN pg_rewrite w ON w.ev_class = r.oid WHERE w.rulename <> '_RETURN'
UNION ALL SELECT 'policy '||r.relname||'.'||p.polname||' command='||p.polcmd::text||' permissive='||p.polpermissive
    ||' roles='||coalesce((SELECT string_agg(rolname, ',' ORDER BY rolname) FROM pg_roles WHERE oid = ANY(p.polroles)), 'public')
    ||' using='||coalesce(pg_get_expr(p.polqual, p.polrelid, true), '-')
    ||' check='||coalesce(pg_get_expr(p.polwithcheck, p.polrelid, true), '-')
  FROM rel r JOIN pg_policy p ON p.polrelid = r.oid
UNION ALL SELECT 'enum '||t.typname||' '||string_agg(e.enumlabel, ',' ORDER BY e.enumsortorder)
  FROM typ t JOIN pg_enum e ON e.enumtypid = t.oid GROUP BY t.typname
UNION ALL SELECT 'domain '||t.typname||' '||format_type(t.typbasetype, t.typtypmod)||' notnull='||t.typnotnull
    ||' default='||coalesce(t.typdefault, '-')||coalesce(' collate='||l.collname, '')
    ||coalesce((SELECT string_agg(' '||k.conname||' '||pg_get_constraintdef(k.oid, true)||' valid='||k.convalidated, '' ORDER BY k.conname)
                  FROM pg_constraint k WHERE k.contypid = t.oid AND k.contype = 'c'), '')
  FROM typ t JOIN pg_type b ON b.oid = t.typbasetype
  LEFT JOIN pg_collation l ON l.oid = t.typcollation AND t.typcollation <> b.typcollation
  WHERE t.typtype = 'd'
UNION ALL SELECT 'composite '||t.typname||' '||coalesce((SELECT string_agg(a.attname||' '||format_type(a.atttypid, a.atttypmod), ', ' ORDER BY a.attnum)
                  FROM pg_attribute a WHERE a.attrelid = t.typrelid AND a.attnum > 0 AND NOT a.attisdropped), '-')
  FROM typ t JOIN pg_class c ON c.oid = t.typrelid AND c.relkind = 'c'
UNION ALL SELECT 'function '||p.proname||'('||pg_get_function_identity_arguments(p.oid)||') '||coalesce(pg_get_function_result(p.oid), '-')
    ||' '||p.provolatile::text||' language='||l.lanname||' definer='||p.prosecdef||' strict='||p.proisstrict
    ||' config='||coalesce(array_to_string(p.proconfig, ','), '-')||' '||md5(p.prosrc)
  FROM pg_proc p JOIN ns ON p.pronamespace = ns.oid JOIN pg_language l ON l.oid = p.prolang
  WHERE NOT EXISTS (SELECT 1 FROM ext WHERE classid = 'pg_proc'::regclass AND objid = p.oid)
UNION ALL SELECT 'extension '||extname FROM pg_extension WHERE extname IN ('postgis', 'pgcrypto', 'pg_trgm')";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot(BTreeSet<String>);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    OnlyInstance,
    OnlyExpected,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Difference {
    pub side: Side,
    pub object: String,
}

impl Snapshot {
    /// `self` is the instance. A changed object shows up once per side.
    pub fn differences(&self, expected: &Snapshot) -> Vec<Difference> {
        self.0
            .symmetric_difference(&expected.0)
            .map(|object| Difference {
                side: if self.0.contains(object) {
                    Side::OnlyInstance
                } else {
                    Side::OnlyExpected
                },
                object: object.clone(),
            })
            .collect()
    }
}

/// Inside a transaction the caller must have opened it through sqlx
/// (`Connection::begin`); sqlx does not see one started by a plain `BEGIN`.
pub async fn of_schema(conn: &mut PgConnection, schema: &str) -> Result<Snapshot, sqlx::Error> {
    let mut scratch = open_scratch(conn).await?;
    let snapshot = read(&mut scratch, schema).await;
    discard(scratch).await?;
    snapshot
}

/// What `bases` create, built in a scratch schema next to the instance and
/// rolled back. The same rule for open transactions as for `of_schema`.
pub async fn of_bases(conn: &mut PgConnection, bases: &Migrator) -> Result<Snapshot, sqlx::Error> {
    let mut scratch = open_scratch(conn).await?;
    let snapshot = build_and_read(&mut scratch, bases).await;
    discard(scratch).await?;
    snapshot
}

async fn open_scratch(conn: &mut PgConnection) -> Result<Transaction<'_, Postgres>, sqlx::Error> {
    let mut transaction = conn.begin().await?;
    transaction.execute("SAVEPOINT history_check").await?;
    Ok(transaction)
}

/// Commits the emptied transaction instead of rolling it back: inside an open
/// transaction sqlx's rollback would leave its savepoint behind.
async fn discard(mut transaction: Transaction<'_, Postgres>) -> Result<(), sqlx::Error> {
    transaction
        .execute("ROLLBACK TO SAVEPOINT history_check")
        .await?;
    transaction.commit().await
}

async fn build_and_read(
    conn: &mut PgConnection,
    bases: &Migrator,
) -> Result<Snapshot, sqlx::Error> {
    conn.execute(format!("CREATE SCHEMA {SCRATCH_SCHEMA}").as_str())
        .await?;
    look_into(conn, SCRATCH_SCHEMA).await?;
    for base in bases
        .iter()
        .filter(|base| !base.migration_type.is_down_migration())
    {
        conn.execute(&*base.sql).await?;
    }
    read(conn, SCRATCH_SCHEMA).await
}

async fn read(conn: &mut PgConnection, schema: &str) -> Result<Snapshot, sqlx::Error> {
    look_into(conn, schema).await?;
    let mut lines: BTreeSet<String> = sqlx::query_scalar(OBJECTS)
        .bind(schema)
        .fetch_all(&mut *conn)
        .await?
        .into_iter()
        .collect();
    lines.extend(master_data(conn, schema).await?);
    Ok(Snapshot(lines))
}

/// PostgreSQL leaves the schema name out of a definition only for what the
/// search path reaches.
async fn look_into(conn: &mut PgConnection, schema: &str) -> Result<(), sqlx::Error> {
    conn.execute(format!("SET LOCAL search_path TO {}, public", quoted(schema)).as_str())
        .await?;
    Ok(())
}

pub(super) fn quoted(identifier: &str) -> String {
    format!("\"{}\"", identifier.replace('"', "\"\""))
}

/// Rows the migrations deliver, by natural key because their ids differ per
/// database. Without all four tables there is nothing to read, and the object
/// lines name the missing one.
async fn master_data(conn: &mut PgConnection, schema: &str) -> Result<Vec<String>, sqlx::Error> {
    let table = |name: &str| format!("{}.{name}", quoted(schema));
    let abilities = table("sensor_abilities");
    let models = table("sensor_models");
    let model_abilities = table("sensor_model_abilities");
    let organizations = table("organizations");

    let complete: bool = sqlx::query_scalar(
        "SELECT bool_and(to_regclass(name) IS NOT NULL) FROM unnest($1::text[]) name",
    )
    .bind(vec![&abilities, &models, &model_abilities, &organizations])
    .fetch_one(&mut *conn)
    .await?;
    if !complete {
        return Ok(Vec::new());
    }
    sqlx::query_scalar(&format!(
        "SELECT 'ability '||ability||' '||unit FROM {abilities}
         UNION ALL SELECT 'model '||name||' '||coalesce(description, '-') FROM {models}
         UNION ALL SELECT 'model-ability '||m.name||' '||a.ability||' '||x.depth_cm
           FROM {model_abilities} x
           JOIN {models} m ON m.id = x.sensor_model_id
           JOIN {abilities} a ON a.id = x.sensor_ability_id
         UNION ALL SELECT 'root-organization '||count(*) FROM {organizations} WHERE parent_id IS NULL"
    ))
    .fetch_all(conn)
    .await
}
