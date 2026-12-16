//! What a schema holds, as one line per object, so that two schemas compare
//! without regard to the order their objects and columns were created in.

use std::collections::BTreeSet;

use sqlx::{Connection, Executor, PgConnection, Postgres, Transaction, migrate::Migrator};

const SCRATCH_SCHEMA: &str = "_history_check";

/// NOT NULL constraints (`contype = 'n'`, PostgreSQL 18) are skipped: the
/// column line covers them, and their names depend on how a table came to be.
const OBJECTS: &str = "
WITH ns AS (SELECT oid FROM pg_namespace WHERE nspname = $1),
rel AS (SELECT c.* FROM pg_class c, ns WHERE c.relnamespace = ns.oid AND c.relname <> '_sqlx_migrations'
        AND NOT EXISTS (SELECT 1 FROM pg_depend d WHERE d.objid = c.oid AND d.deptype = 'e'))
SELECT 'table '||relname||' kind='||relkind::text||' rls='||relrowsecurity FROM rel WHERE relkind IN ('r','p','v','m','S')
UNION ALL SELECT 'column '||r.relname||'.'||a.attname||' '||format_type(a.atttypid, a.atttypmod)||' notnull='||a.attnotnull
    ||' default='||coalesce(pg_get_expr(d.adbin, d.adrelid, true), '-')||' generated='||a.attgenerated::text||' identity='||a.attidentity::text
  FROM rel r JOIN pg_attribute a ON a.attrelid = r.oid AND a.attnum > 0 AND NOT a.attisdropped
  LEFT JOIN pg_attrdef d ON d.adrelid = r.oid AND d.adnum = a.attnum WHERE r.relkind IN ('r','p')
UNION ALL SELECT 'constraint '||r.relname||'.'||k.conname||' '||pg_get_constraintdef(k.oid, true)||' valid='||k.convalidated
  FROM rel r JOIN pg_constraint k ON k.conrelid = r.oid WHERE k.contype <> 'n'
UNION ALL SELECT 'index '||r.relname||' '||pg_get_indexdef(i.indexrelid, 0, true)||' valid='||i.indisvalid
  FROM rel r JOIN pg_index i ON i.indrelid = r.oid WHERE r.relkind IN ('r','p')
UNION ALL SELECT 'trigger '||r.relname||' '||pg_get_triggerdef(t.oid, true)||' '||t.tgenabled::text
  FROM rel r JOIN pg_trigger t ON t.tgrelid = r.oid WHERE NOT t.tgisinternal
UNION ALL SELECT 'enum '||t.typname||' '||string_agg(e.enumlabel, ',' ORDER BY e.enumsortorder)
  FROM pg_type t JOIN ns ON t.typnamespace = ns.oid JOIN pg_enum e ON e.enumtypid = t.oid GROUP BY t.typname
UNION ALL SELECT 'function '||p.proname||'('||pg_get_function_identity_arguments(p.oid)||') '||pg_get_function_result(p.oid)
    ||' '||p.provolatile::text||' '||md5(p.prosrc)
  FROM pg_proc p JOIN ns ON p.pronamespace = ns.oid
  WHERE NOT EXISTS (SELECT 1 FROM pg_depend d WHERE d.objid = p.oid AND d.deptype = 'e')";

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

fn quoted(identifier: &str) -> String {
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
