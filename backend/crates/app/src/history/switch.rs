//! Takes a database from the archived history to the bases. Only the rows of
//! `_sqlx_migrations` change, and only after the schema has proven to be the
//! one the bases create.

use std::collections::HashSet;

use server::migrations::history_until;
use sqlx::{
    Connection, Executor, PgConnection,
    migrate::{Migrate, MigrateError, Migrator},
};

use super::{
    ARCHIVE,
    snapshot::{self, Difference, quoted},
};

/// The highest version among the bases. What comes later is an ordinary
/// migration and no part of the comparison.
pub const LAST_BASE: i64 = 20261218100400;

const MEASUREMENT_TABLES: [&str; 3] = [
    "sensor_data",
    "sensor_data_ability_values",
    "sensor_quality_acknowledgements",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    Empty,
    /// Only versions of the archive are applied; `pending` ones are missing.
    Legacy {
        pending: Vec<i64>,
    },
    /// No version of the archive is applied. Versions nobody knows count here
    /// too; the run of the new history rejects them.
    Current,
    /// The applied versions of both histories.
    Mixed {
        old: Vec<i64>,
        new: Vec<i64>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub applied_first: usize,
    pub old_rows: u64,
    pub new_rows: usize,
    pub measurements: Vec<Measurement>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Measurement {
    pub table: &'static str,
    pub before: i64,
    pub after: i64,
}

impl Measurement {
    /// Rows gone since the old migrations started, 0 if none are. No reason to
    /// stop: each old migration is committed by then, and the next run would
    /// start from the lower count. The old server keeps writing meanwhile, so
    /// a removed sensor lowers it too.
    pub fn lost(&self) -> i64 {
        (self.before - self.after).max(0)
    }
}

/// `applied_first` counts the old migrations this run had applied before it
/// stopped. They stay applied, the next run continues after them. `None`: the
/// connection was lost before they could be counted.
#[derive(Debug, thiserror::Error)]
pub enum HistoryError {
    #[error(
        "the schema of this database differs from the one the new migration history creates \
         (differences: {}); nothing was switched{}",
        differences.len(),
        kept(Some(*applied_first))
    )]
    Deviates {
        applied_first: usize,
        differences: Vec<Difference>,
    },
    #[error(
        "_sqlx_migrations lists {} migrations of the old history and {} of the new one, \
         which no run of this program leaves behind; nothing was changed",
        old.len(),
        new.len()
    )]
    Mixed { old: Vec<i64>, new: Vec<i64> },
    #[error(
        "the connection works in the schema {}, not in {schema}; nothing was changed",
        current.as_deref().unwrap_or("(none)")
    )]
    WrongSchema {
        schema: String,
        current: Option<String>,
    },
    #[error("the migrations stopped: {source}{}", kept(*applied_first))]
    Migrate {
        applied_first: Option<usize>,
        source: MigrateError,
    },
    #[error("the migration history could not be read or changed: {source}{}", kept(*applied_first))]
    Database {
        applied_first: Option<usize>,
        source: sqlx::Error,
    },
    #[error(
        "the database did not confirm the switch to the new migration history: {source}; \
         it is either complete or did not happen, the next run finds out{}",
        kept(Some(*applied_first))
    )]
    Unconfirmed {
        applied_first: usize,
        source: sqlx::Error,
    },
    #[error(
        "the switch to the new migration history is complete, but a migration after it \
         stopped: {source}"
    )]
    AfterSwitch {
        report: Report,
        source: MigrateError,
    },
}

impl HistoryError {
    /// How many old migrations this run applied before it stopped, `None` if
    /// the connection was lost before they could be counted.
    pub fn applied_first(&self) -> Option<usize> {
        match self {
            Self::Deviates { applied_first, .. } | Self::Unconfirmed { applied_first, .. } => {
                Some(*applied_first)
            }
            Self::Mixed { .. } | Self::WrongSchema { .. } => Some(0),
            Self::Migrate { applied_first, .. } | Self::Database { applied_first, .. } => {
                *applied_first
            }
            Self::AfterSwitch { report, .. } => Some(report.applied_first),
        }
    }
}

/// The tail of an error sentence that says how many old migrations stay applied.
pub fn kept(applied_first: Option<usize>) -> String {
    match applied_first {
        Some(0) => String::new(),
        Some(count) => format!("; old migrations applied before that, which stay: {count}"),
        None => "; old migrations applied before that stay, their number is unknown because \
                 the connection was lost"
            .to_owned(),
    }
}

/// Names the count at every call, so that no error claims that nothing was
/// applied when something was.
fn database(applied_first: Option<usize>) -> impl Fn(sqlx::Error) -> HistoryError + Copy {
    move |source| HistoryError::Database {
        applied_first,
        source,
    }
}

fn stopped(source: MigrateError, applied_first: Option<usize>) -> HistoryError {
    HistoryError::Migrate {
        applied_first,
        source,
    }
}

/// Only reads. `migrations` is the whole new history, bases and later ones.
pub async fn state(conn: &mut PgConnection, migrations: &Migrator) -> Result<State, HistoryError> {
    let applied = applied_versions(conn).await.map_err(database(Some(0)))?;
    if applied.is_empty() {
        return Ok(State::Empty);
    }
    let of = |history: &Migrator| -> Vec<i64> {
        applied
            .iter()
            .copied()
            .filter(|version| history.version_exists(*version))
            .collect()
    };
    let old = of(&ARCHIVE);
    let new = of(migrations);

    Ok(match (old.is_empty(), new.is_empty()) {
        (true, _) => State::Current,
        (false, false) => State::Mixed { old, new },
        (false, true) => {
            let applied: HashSet<i64> = applied.into_iter().collect();
            State::Legacy {
                pending: ARCHIVE
                    .iter()
                    .map(|migration| migration.version)
                    .filter(|version| !applied.contains(version))
                    .collect(),
            }
        }
    })
}

/// Applies what `up` has to: switches a database of the old history, then
/// runs `migrations`, the whole new history. Returns a report if it switched.
/// `schema` is the one the connection works in.
///
/// sqlx's own lock spans it all, so no other migration run comes in between.
pub async fn migrate(
    conn: &mut PgConnection,
    schema: &str,
    migrations: &Migrator,
) -> Result<Option<Report>, HistoryError> {
    conn.lock()
        .await
        .map_err(|source| stopped(source, Some(0)))?;
    let outcome = migrate_locked(conn, schema, migrations).await;
    unlock(conn).await;
    outcome
}

/// A failure is not reported: it would hide the outcome of the run, and the
/// lock ends with the connection at the latest.
async fn unlock(conn: &mut PgConnection) {
    let _ = conn.unlock().await;
}

async fn migrate_locked(
    conn: &mut PgConnection,
    schema: &str,
    migrations: &Migrator,
) -> Result<Option<Report>, HistoryError> {
    let report = match state(conn, migrations).await? {
        State::Mixed { old, new } => return Err(HistoryError::Mixed { old, new }),
        State::Legacy { .. } => Some(switch(conn, schema, migrations).await?),
        State::Empty | State::Current => None,
    };
    match (without_locking(migrations).run(conn).await, report) {
        (Ok(()), report) => Ok(report),
        (Err(source), Some(report)) => Err(HistoryError::AfterSwitch { report, source }),
        (Err(source), None) => Err(stopped(source, Some(0))),
    }
}

async fn switch(
    conn: &mut PgConnection,
    schema: &str,
    migrations: &Migrator,
) -> Result<Report, HistoryError> {
    ensure_working_in(conn, schema).await?;
    let before = count_measurements(conn, schema)
        .await
        .map_err(database(Some(0)))?;
    let applied_first = complete_old_history(conn).await?;
    let failed = database(Some(applied_first));

    let mut tx = conn.begin().await.map_err(failed)?;
    tx.execute("LOCK TABLE _sqlx_migrations IN EXCLUSIVE MODE")
        .await
        .map_err(failed)?;

    let bases = history_until(migrations, LAST_BASE);
    let differences = compare(&mut tx, schema, &bases).await.map_err(failed)?;
    if !differences.is_empty() {
        return Err(HistoryError::Deviates {
            applied_first,
            differences,
        });
    }

    let after = count_measurements(&mut tx, schema).await.map_err(failed)?;
    let measurements = measurements(before, after);
    let (old_rows, new_rows) = replace_bookkeeping(&mut tx, &bases).await.map_err(failed)?;
    tx.commit()
        .await
        .map_err(|source| HistoryError::Unconfirmed {
            applied_first,
            source,
        })?;

    Ok(Report {
        applied_first,
        old_rows,
        new_rows,
        measurements,
    })
}

/// What `switch` checks before it replaces the bookkeeping, for a caller that
/// must change nothing: the transaction is rolled back. `migrations` is the
/// whole new history.
pub async fn rehearse(
    conn: &mut PgConnection,
    schema: &str,
    migrations: &Migrator,
) -> Result<Vec<Difference>, HistoryError> {
    ensure_working_in(conn, schema).await?;
    let failed = database(Some(0));
    let mut tx = conn.begin().await.map_err(failed)?;
    let differences = compare(&mut tx, schema, &history_until(migrations, LAST_BASE)).await;
    tx.rollback().await.map_err(failed)?;
    differences.map_err(failed)
}

/// Must run inside a transaction opened through sqlx.
async fn compare(
    conn: &mut PgConnection,
    schema: &str,
    bases: &Migrator,
) -> Result<Vec<Difference>, sqlx::Error> {
    let instance = snapshot::of_schema(conn, schema).await?;
    let expected = snapshot::of_bases(conn, bases).await?;
    Ok(instance.differences(&expected))
}

/// sqlx finds its table through the search path, the comparison goes by name.
/// If the two disagreed, the rows of one schema would be replaced on the
/// evidence of another.
async fn ensure_working_in(conn: &mut PgConnection, schema: &str) -> Result<(), HistoryError> {
    let current: Option<String> = sqlx::query_scalar("SELECT current_schema()::text")
        .fetch_one(conn)
        .await
        .map_err(database(Some(0)))?;
    if current.as_deref() == Some(schema) {
        return Ok(());
    }
    Err(HistoryError::WrongSchema {
        schema: schema.to_owned(),
        current,
    })
}

async fn complete_old_history(conn: &mut PgConnection) -> Result<usize, HistoryError> {
    let before = applied_versions(conn)
        .await
        .map_err(database(Some(0)))?
        .len();
    let outcome = without_locking(&ARCHIVE).run(&mut *conn).await;
    let applied = applied_versions(conn)
        .await
        .map(|now| now.len().saturating_sub(before));
    match outcome {
        Ok(()) => applied.map_err(database(None)),
        Err(source) => Err(stopped(source, applied.ok())),
    }
}

/// `run` takes the lock once more but gives it back only if it succeeds, so a
/// failed run inside our own lock would leave it held.
fn without_locking(history: &Migrator) -> Migrator {
    let mut copy = history_until(history, i64::MAX);
    copy.set_locking(false);
    copy
}

/// Looks only where sqlx would create its table: with a search path of two
/// schemas the plain name could reach the table of the other one.
pub async fn applied_versions(conn: &mut PgConnection) -> Result<Vec<i64>, sqlx::Error> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM pg_tables
                         WHERE schemaname = current_schema() AND tablename = '_sqlx_migrations')",
    )
    .fetch_one(&mut *conn)
    .await?;
    if !exists {
        return Ok(Vec::new());
    }
    sqlx::query_scalar("SELECT version FROM _sqlx_migrations ORDER BY version")
        .fetch_all(conn)
        .await
}

/// A table that does not exist yet holds no rows.
async fn count_measurements(
    conn: &mut PgConnection,
    schema: &str,
) -> Result<[i64; MEASUREMENT_TABLES.len()], sqlx::Error> {
    let mut counts = [0; MEASUREMENT_TABLES.len()];
    for (count, table) in counts.iter_mut().zip(MEASUREMENT_TABLES) {
        let table = format!("{}.{table}", quoted(schema));
        let exists: bool = sqlx::query_scalar("SELECT to_regclass($1) IS NOT NULL")
            .bind(&table)
            .fetch_one(&mut *conn)
            .await?;
        if exists {
            *count = sqlx::query_scalar(&format!("SELECT count(*) FROM {table}"))
                .fetch_one(&mut *conn)
                .await?;
        }
    }
    Ok(counts)
}

fn measurements(
    before: [i64; MEASUREMENT_TABLES.len()],
    after: [i64; MEASUREMENT_TABLES.len()],
) -> Vec<Measurement> {
    MEASUREMENT_TABLES
        .into_iter()
        .zip(before.into_iter().zip(after))
        .map(|(table, (before, after))| Measurement {
            table,
            before,
            after,
        })
        .collect()
}

async fn replace_bookkeeping(
    conn: &mut PgConnection,
    bases: &Migrator,
) -> Result<(u64, usize), sqlx::Error> {
    let old_rows = conn
        .execute("DELETE FROM _sqlx_migrations")
        .await?
        .rows_affected();
    let mut new_rows = 0;
    for base in bases
        .iter()
        .filter(|base| !base.migration_type.is_down_migration())
    {
        sqlx::query(
            "INSERT INTO _sqlx_migrations (version, description, success, checksum, execution_time)
             VALUES ($1, $2, TRUE, $3, 0)",
        )
        .bind(base.version)
        .bind(&*base.description)
        .bind(&*base.checksum)
        .execute(&mut *conn)
        .await?;
        new_rows += 1;
    }
    Ok((old_rows, new_rows))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sensor_data(before: i64, after: i64) -> Measurement {
        Measurement {
            table: "sensor_data",
            before,
            after,
        }
    }

    #[test]
    fn new_readings_during_the_switch_are_fine() {
        assert_eq!(sensor_data(3, 3).lost(), 0);
        assert_eq!(sensor_data(3, 4).lost(), 0);
    }

    #[test]
    fn missing_readings_are_counted() {
        assert_eq!(sensor_data(3, 1).lost(), 2);
    }
}
