use std::{
    borrow::Cow,
    collections::{BTreeMap, BTreeSet},
    time::Duration,
};

use app::history::{
    self, ARCHIVE, HistoryError, LAST_BASE, Measurement, Report, State,
    snapshot::{self, Difference, Side, Snapshot},
};
use domain::module::ModuleKind;
use server::{
    infra::pg_role_templates::PgRoleTemplates, migrations::history_until,
    service::role_templates::build_catalog,
};
use sqlx::{
    Connection, Executor, PgConnection, PgPool,
    migrate::{Migrate, MigrateError, Migration, MigrationType, Migrator},
};

async fn all_migrations() -> Migrator {
    server::migrations::migrator(&app::modules::registered())
        .await
        .unwrap()
}

async fn bases() -> Migrator {
    history_until(&all_migrations().await, LAST_BASE)
}

async fn database_after(history: &Migrator) -> PgPool {
    let pool = testkit::empty_database().await;
    history.run(&pool).await.unwrap();
    pool
}

async fn of_public(conn: &mut PgConnection) -> Snapshot {
    snapshot::of_schema(conn, "public").await.unwrap()
}

#[tokio::test]
async fn a_changed_object_is_named() {
    use Side::{OnlyExpected, OnlyInstance};
    let mut cases: Vec<(&str, &[(Side, &str)])> = vec![
        (
            "ALTER TABLE vehicles ADD COLUMN colour text",
            &[(
                OnlyInstance,
                "column vehicles.colour text notnull=false default=- generated= identity=",
            )],
        ),
        (
            "DROP INDEX idx_vehicles_type",
            &[(
                OnlyExpected,
                "index vehicles CREATE INDEX idx_vehicles_type ON vehicles USING btree (type) valid=true",
            )],
        ),
        (
            "ALTER TABLE vehicles ALTER COLUMN width SET DEFAULT 2",
            &[
                (
                    OnlyExpected,
                    "column vehicles.width double precision notnull=true default=0 generated= identity=",
                ),
                (
                    OnlyInstance,
                    "column vehicles.width double precision notnull=true default=2 generated= identity=",
                ),
            ],
        ),
        (
            "ALTER TABLE vehicles DISABLE TRIGGER update_vehicles_updated_at",
            &[
                (
                    OnlyInstance,
                    "trigger vehicles CREATE TRIGGER update_vehicles_updated_at BEFORE UPDATE ON vehicles FOR EACH ROW EXECUTE FUNCTION update_updated_at_column() D",
                ),
                (
                    OnlyExpected,
                    "trigger vehicles CREATE TRIGGER update_vehicles_updated_at BEFORE UPDATE ON vehicles FOR EACH ROW EXECUTE FUNCTION update_updated_at_column() O",
                ),
            ],
        ),
        (
            "ALTER TYPE vehicle_type ADD VALUE 'bicycle'",
            &[
                (OnlyExpected, "enum vehicle_type transporter,trailer"),
                (
                    OnlyInstance,
                    "enum vehicle_type transporter,trailer,bicycle",
                ),
            ],
        ),
        (
            "CREATE OR REPLACE FUNCTION update_updated_at_column() RETURNS trigger
             LANGUAGE plpgsql AS 'BEGIN RETURN NEW; END;'",
            &[
                (
                    OnlyExpected,
                    "function update_updated_at_column() trigger v language=plpgsql definer=false strict=false config=- 06bcf30ac3d0a7f279a54cbf228a7bec",
                ),
                (
                    OnlyInstance,
                    "function update_updated_at_column() trigger v language=plpgsql definer=false strict=false config=- fcf4acddd23cbe6473d05ee87175eeaf",
                ),
            ],
        ),
        (
            "UPDATE sensor_models SET description = 'by hand' WHERE name = 'EcoDrizzler'",
            &[
                (
                    OnlyExpected,
                    "model EcoDrizzler 3x Watermark (soil_tension @ 30/60/90 cm) + 1x SMT-100 (soil_moisture/temperature/humidity @ 15 cm). With on-board GPS.",
                ),
                (OnlyInstance, "model EcoDrizzler by hand"),
            ],
        ),
        (
            "DELETE FROM sensor_model_abilities x USING sensor_models m
             WHERE m.id = x.sensor_model_id AND m.name = 'GES-1000' AND x.depth_cm = 0",
            &[(OnlyExpected, "model-ability GES-1000 battery 0")],
        ),
        (
            "INSERT INTO sensor_abilities (id, ability, unit)
             VALUES (gen_random_uuid(), 'salinity', 'percent')",
            &[(OnlyInstance, "ability salinity percent")],
        ),
        (
            "ALTER TABLE vehicle_capacities
                 DROP CONSTRAINT vehicle_capacities_amount_check,
                 ADD CONSTRAINT vehicle_capacities_amount_check CHECK (amount > 0)",
            &[
                (
                    OnlyInstance,
                    "constraint vehicle_capacities.vehicle_capacities_amount_check CHECK (amount > 0::double precision) valid=true",
                ),
                (
                    OnlyExpected,
                    "constraint vehicle_capacities.vehicle_capacities_amount_check CHECK (amount >= 0::double precision) valid=true",
                ),
            ],
        ),
        (
            "ALTER TABLE role_assignments DISABLE TRIGGER ALL",
            &[
                (
                    OnlyInstance,
                    "internal trigger role_assignments.role_assignments_role_id_fkey D",
                ),
                (
                    OnlyInstance,
                    "internal trigger role_assignments.role_assignments_user_id_fkey D",
                ),
            ],
        ),
        (
            "DROP EXTENSION pgcrypto",
            &[(OnlyExpected, "extension pgcrypto")],
        ),
        (
            r#"ALTER TABLE vehicles ALTER COLUMN number_plate TYPE text COLLATE "C""#,
            &[
                (
                    OnlyExpected,
                    "column vehicles.number_plate text notnull=true default=- generated= identity=",
                ),
                (
                    OnlyInstance,
                    "column vehicles.number_plate text notnull=true default=- generated= identity= collate=C",
                ),
            ],
        ),
        (
            "ALTER FUNCTION uuidv7_timestamp(uuid)
                 SECURITY DEFINER STRICT SET search_path = public",
            &[
                (
                    OnlyExpected,
                    "function uuidv7_timestamp(u uuid) timestamp without time zone i language=plpgsql definer=false strict=false config=- 636671a8f87c76cd9dcba96726eabcbc",
                ),
                (
                    OnlyInstance,
                    "function uuidv7_timestamp(u uuid) timestamp without time zone i language=plpgsql definer=true strict=true config=search_path=public 636671a8f87c76cd9dcba96726eabcbc",
                ),
            ],
        ),
        (
            "CREATE RULE keep AS ON DELETE TO vehicles DO INSTEAD NOTHING",
            &[(
                OnlyInstance,
                "rule vehicles CREATE RULE keep AS ON DELETE TO vehicles DO INSTEAD NOTHING; O",
            )],
        ),
        (
            "ALTER TABLE comments SET UNLOGGED",
            &[
                (
                    OnlyExpected,
                    "table comments kind=r persistence=p rls=false forced=false",
                ),
                (
                    OnlyInstance,
                    "table comments kind=r persistence=u rls=false forced=false",
                ),
            ],
        ),
        (
            "ALTER TABLE comments FORCE ROW LEVEL SECURITY",
            &[
                (
                    OnlyExpected,
                    "table comments kind=r persistence=p rls=false forced=false",
                ),
                (
                    OnlyInstance,
                    "table comments kind=r persistence=p rls=false forced=true",
                ),
            ],
        ),
        (
            "CREATE POLICY own ON comments FOR UPDATE USING (body <> '') WITH CHECK (FALSE)",
            &[(
                OnlyInstance,
                "policy comments.own command=w permissive=true roles=public using=body <> ''::text check=false",
            )],
        ),
        (
            "CREATE DOMAIN share AS double precision DEFAULT 1 CHECK (VALUE <= 1)",
            &[(
                OnlyInstance,
                "domain share double precision notnull=false default=1 share_check CHECK (VALUE <= 1::double precision) valid=true",
            )],
        ),
        (
            "CREATE TYPE span AS (first_day date, days integer)",
            &[(OnlyInstance, "composite span first_day date, days integer")],
        ),
    ];

    let bases = bases().await;
    let pool = database_after(&bases).await;
    let mut conn = pool.acquire().await.unwrap();

    // Only PostgreSQL 18 knows a NOT NULL that existing rows may break.
    let version: i32 = sqlx::query_scalar("SELECT current_setting('server_version_num')::int")
        .fetch_one(&mut *conn)
        .await
        .unwrap();
    if version >= 180_000 {
        cases.push((
            "ALTER TABLE vehicles ALTER COLUMN model DROP NOT NULL;
             ALTER TABLE vehicles ADD CONSTRAINT by_hand NOT NULL model NOT VALID",
            &[(
                OnlyInstance,
                "constraint vehicles NOT NULL model NOT VALID valid=false",
            )],
        ));
    }

    for (change, expected) in cases {
        let mut tx = conn.begin().await.unwrap();
        tx.execute(change).await.unwrap();
        let expected_by_bases = snapshot::of_bases(&mut tx, &bases).await.unwrap();
        let differences = of_public(&mut tx).await.differences(&expected_by_bases);
        tx.rollback().await.unwrap();

        let differences: Vec<(Side, &str)> = differences
            .iter()
            .map(|d| (d.side, d.object.as_str()))
            .collect();
        assert_eq!(differences, expected, "{change}");
    }
}

/// PostgreSQL 18 names NOT NULL constraints after the table and column at
/// creation and keeps that name through a rename.
#[tokio::test]
async fn not_null_names_are_no_difference() {
    let pool = testkit::empty_database().await;
    let mut conn = pool.acquire().await.unwrap();
    conn.execute(
        "CREATE SCHEMA grown;
         CREATE TABLE grown.old_bins (number text);
         ALTER TABLE grown.old_bins ALTER COLUMN number SET NOT NULL;
         ALTER TABLE grown.old_bins RENAME TO bins;
         CREATE SCHEMA direct;
         CREATE TABLE direct.bins (number text NOT NULL);",
    )
    .await
    .unwrap();

    let grown = snapshot::of_schema(&mut conn, "grown").await.unwrap();
    let direct = snapshot::of_schema(&mut conn, "direct").await.unwrap();

    assert_eq!(grown.differences(&direct), []);
    assert_ne!(
        grown,
        snapshot::of_schema(&mut conn, "public").await.unwrap()
    );
}

#[tokio::test]
async fn bases_equal_the_old_history() {
    let pool = database_after(&ARCHIVE).await;
    let mut conn = pool.acquire().await.unwrap();

    let instance = of_public(&mut conn).await;
    let expected = snapshot::of_bases(&mut conn, &bases().await).await.unwrap();

    assert_eq!(instance.differences(&expected), []);
}

#[tokio::test]
async fn a_schema_beside_public_reads_alike() {
    let bases = bases().await;
    let pool = database_after(&bases).await;
    let mut conn = pool.acquire().await.unwrap();
    conn.execute(
        r#"UPDATE sensor_models SET description = 'only in public';
           CREATE SCHEMA "Odd ""tenant";
           SET search_path TO "Odd ""tenant", public;"#,
    )
    .await
    .unwrap();
    bases.run(&mut *conn).await.unwrap();

    let tenant = snapshot::of_schema(&mut conn, r#"Odd "tenant"#)
        .await
        .unwrap();
    let expected = snapshot::of_bases(&mut conn, &bases).await.unwrap();

    assert_eq!(tenant.differences(&expected), []);
    let changed: Vec<String> = of_public(&mut conn)
        .await
        .differences(&expected)
        .into_iter()
        .filter(|difference| difference.side == Side::OnlyInstance)
        .map(|difference| difference.object)
        .collect();
    assert!(changed.contains(&"model EcoDrizzler only in public".to_owned()));
}

async fn traces(conn: &mut PgConnection) -> (String, bool) {
    sqlx::query_as(
        "SELECT current_setting('search_path'),
                EXISTS (SELECT 1 FROM pg_namespace WHERE nspname = '_history_check')",
    )
    .fetch_one(conn)
    .await
    .unwrap()
}

fn error_code(error: sqlx::Error) -> Option<String> {
    Some(error.as_database_error()?.code()?.into_owned())
}

#[tokio::test]
async fn building_the_bases_leaves_nothing_behind() {
    let broken = Migrator {
        migrations: Cow::Owned(vec![Migration::new(
            1,
            Cow::Borrowed("broken"),
            MigrationType::Simple,
            Cow::Borrowed("CREATE TABLE half_done (id INT); SELECT no_such_function();"),
            false,
        )]),
        ..Migrator::DEFAULT
    };
    let bases = bases().await;
    let pool = testkit::empty_database().await;
    let mut conn = pool.acquire().await.unwrap();
    conn.execute("SET search_path TO public, pg_temp")
        .await
        .unwrap();
    let before = traces(&mut conn).await;
    assert!(!before.1);

    for (history, succeeds) in [(&bases, true), (&broken, false)] {
        let outside = snapshot::of_bases(&mut conn, history).await;
        assert_eq!(outside.is_ok(), succeeds);
        assert_eq!(traces(&mut conn).await, before);
        let no_transaction = conn.execute("SAVEPOINT probe").await.unwrap_err();
        assert_eq!(error_code(no_transaction).as_deref(), Some("25P01"));

        let mut tx = conn.begin().await.unwrap();
        tx.execute("CREATE TABLE kept (id INT)").await.unwrap();
        let inside = snapshot::of_bases(&mut tx, history).await;
        assert_eq!(inside.is_ok(), succeeds);
        assert_eq!(traces(&mut tx).await, before);
        tx.execute("INSERT INTO kept VALUES (1)").await.unwrap();
        for savepoint in ["history_check", "_sqlx_savepoint_1"] {
            tx.execute("SAVEPOINT probe").await.unwrap();
            let gone = tx
                .execute(format!("RELEASE SAVEPOINT {savepoint}").as_str())
                .await;
            assert_eq!(
                gone.err().and_then(error_code).as_deref(),
                Some("3B001"),
                "{savepoint}"
            );
            tx.execute("ROLLBACK TO SAVEPOINT probe").await.unwrap();
        }
        tx.rollback().await.unwrap();
    }
}

fn versions<'a>(migrations: impl IntoIterator<Item = &'a Migration>) -> Vec<i64> {
    migrations.into_iter().map(|m| m.version).collect()
}

/// The first migration of an owner is its base; later ones may interleave.
/// Core, inventories and tasks, in this order.
async fn base_versions_by_layer() -> [Vec<i64>; 3] {
    let core = server::migrations::migrator(&[]).await.unwrap();
    let mut layers = [versions(core.iter()), Vec::new(), Vec::new()];
    layers[0].truncate(1);
    for module in app::modules::registered() {
        let layer = match module.kind() {
            ModuleKind::Inventory => 1,
            ModuleKind::Task { .. } => 2,
        };
        layers[layer].extend(versions(&module.migrations()).first());
    }
    layers
}

#[tokio::test]
async fn the_last_base_closes_the_bases() {
    let one_per_owner: BTreeSet<i64> = base_versions_by_layer()
        .await
        .into_iter()
        .flatten()
        .collect();

    assert_eq!(one_per_owner.last(), Some(&LAST_BASE));
    assert!(versions(bases().await.iter()).into_iter().eq(one_per_owner));
}

#[tokio::test]
async fn bases_run_core_then_inventories_then_tasks() {
    let layers = base_versions_by_layer().await;
    let mut last = versions(ARCHIVE.iter()).into_iter().max();
    for layer in &layers {
        assert!(last < layer.iter().copied().min(), "{layers:?}");
        last = layer.iter().copied().max();
    }
}

/// A table belongs to the module whose key it carries, else to the core.
#[tokio::test]
async fn no_table_points_at_a_later_layer() {
    let modules: BTreeMap<String, ModuleKind> = app::modules::registered()
        .iter()
        .map(|module| (module.key().to_string(), module.kind()))
        .collect();
    let owner = |table: &str| {
        modules
            .keys()
            .find(|key| table == key.as_str() || table.starts_with(&format!("{key}_")))
    };
    let pool = database_after(&bases().await).await;
    let references: Vec<(String, String)> = sqlx::query_as(
        "SELECT conrelid::regclass::text, confrelid::regclass::text
           FROM pg_constraint WHERE contype = 'f'",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert!(references.iter().any(|(from, _)| owner(from).is_some()));

    let wrong: Vec<_> = references
        .iter()
        .filter(|(from, to)| match (owner(from), owner(to)) {
            (_, None) => false,
            (None, Some(_)) => true,
            (Some(from), Some(to)) => {
                from != to && modules[from].builds_on().map(|key| key.as_str()) != Some(to)
            }
        })
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

type RoleRow = (
    Option<String>,
    Option<String>,
    String,
    Option<String>,
    Vec<String>,
);

async fn reconciled_roles(history: &Migrator) -> BTreeSet<RoleRow> {
    let pool = database_after(history).await;
    let catalog = build_catalog(&app::modules::registered()).unwrap();
    PgRoleTemplates::new(pool.clone())
        .reconcile(&catalog)
        .await
        .unwrap();
    let roles: Vec<RoleRow> = sqlx::query_as(
        "SELECT organization_id::text, template_key, name, description,
                ARRAY(SELECT unnest(permissions) ORDER BY 1)
           FROM roles",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    roles.into_iter().collect()
}

#[tokio::test]
async fn role_templates_equal_the_old_history() {
    let new = reconciled_roles(&bases().await).await;
    assert!(!new.is_empty());
    assert_eq!(new, reconciled_roles(&ARCHIVE).await);
}

/// The last migration of release v0.9.0; 18 old ones came after it.
const V0_9_0: i64 = 20261029100000;

async fn legacy_database(cutoff: i64) -> PgPool {
    let pool = database_after(&history_until(&ARCHIVE, cutoff)).await;
    insert_readings(&pool).await;
    pool.execute(
        "INSERT INTO sensor_quality_acknowledgements (sensor_id, acknowledged_at, acknowledged_by)
           VALUES ('probe', now(), gen_random_uuid())",
    )
    .await
    .unwrap();
    pool
}

async fn insert_readings(pool: &PgPool) {
    pool.execute(
        "INSERT INTO sensors (id, model_id, type, organization_id)
           SELECT 'probe', m.id, 'lorawan', o.id
             FROM sensor_models m, organizations o
            WHERE m.name = 'EcoDrizzler' AND o.parent_id IS NULL;
         INSERT INTO sensor_data (id, sensor_id, data)
           SELECT gen_random_uuid(), 'probe', jsonb_build_object('n', n) FROM generate_series(1, 3) n;
         INSERT INTO sensor_data_ability_values (sensor_data_id, sensor_model_ability_id, value)
           SELECT d.id, a.id, 1
             FROM sensor_data d, (SELECT id FROM sensor_model_abilities LIMIT 2) a;",
    )
    .await
    .unwrap();
}

fn unchanged_measurements(acknowledgements: i64) -> Vec<Measurement> {
    [
        ("sensor_data", 3),
        ("sensor_data_ability_values", 6),
        ("sensor_quality_acknowledgements", acknowledgements),
    ]
    .map(|(table, rows)| Measurement {
        table,
        before: rows,
        after: rows,
    })
    .to_vec()
}

fn with_later_migration(history: Migrator, sql: &'static str) -> Migrator {
    let later = Migration::new(
        20991231000000,
        Cow::Borrowed("later"),
        MigrationType::Simple,
        Cow::Borrowed(sql),
        false,
    );
    Migrator {
        migrations: history.iter().cloned().chain([later]).collect(),
        ..Migrator::DEFAULT
    }
}

async fn migrate(conn: &mut PgConnection) -> Result<Option<Report>, HistoryError> {
    history::migrate(conn, "public", &all_migrations().await).await
}

/// Every row of the bookkeeping, timestamps included.
async fn bookkeeping(pool: &PgPool) -> Vec<String> {
    sqlx::query_scalar("SELECT m::text FROM _sqlx_migrations m ORDER BY version")
        .fetch_all(pool)
        .await
        .unwrap()
}

type BookkeepingRow = (i64, String, bool, Vec<u8>);

async fn assert_bookkeeping_equals(pool: &PgPool, history: &Migrator) {
    let rows: Vec<BookkeepingRow> = sqlx::query_as(
        "SELECT version, description, success, checksum FROM _sqlx_migrations ORDER BY version",
    )
    .fetch_all(pool)
    .await
    .unwrap();
    let expected: Vec<BookkeepingRow> = history
        .iter()
        .map(|m| {
            (
                m.version,
                m.description.to_string(),
                true,
                m.checksum.to_vec(),
            )
        })
        .collect();
    assert_eq!(rows, expected);
}

async fn data_tables(pool: &PgPool) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT quote_ident(relname) FROM pg_class
          WHERE relnamespace = 'public'::regnamespace AND relkind = 'r'
            AND relname <> '_sqlx_migrations'
          ORDER BY relname",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

async fn content(pool: &PgPool) -> BTreeMap<String, Option<String>> {
    let mut digests = BTreeMap::new();
    for table in data_tables(pool).await {
        let digest = sqlx::query_scalar(&format!(
            "SELECT md5(string_agg(t::text, '' ORDER BY t::text)) FROM {table} t"
        ))
        .fetch_one(pool)
        .await
        .unwrap();
        digests.insert(table, digest);
    }
    digests
}

/// To be called while the connection that migrated is still open, since a
/// closed one has no locks left.
async fn assert_nothing_is_held(pool: &PgPool) {
    let mut other = pool.acquire().await.unwrap();
    tokio::time::timeout(Duration::from_secs(5), other.lock())
        .await
        .expect("the advisory lock is still held")
        .unwrap();
    other.unlock().await.unwrap();
    assert!(!traces(&mut other).await.1);
    other
        .execute("SET lock_timeout TO '5s'; LOCK TABLE _sqlx_migrations")
        .await
        .unwrap();
}

#[tokio::test]
async fn the_state_follows_from_the_applied_versions() {
    let migrations = with_later_migration(all_migrations().await, "SELECT 1");
    let pool = testkit::empty_database().await;
    let mut conn = pool.acquire().await.unwrap();
    let insert = async |version: i64| {
        sqlx::query("INSERT INTO _sqlx_migrations VALUES ($1, '', now(), true, '', 0)")
            .bind(version)
            .execute(&pool)
            .await
            .unwrap();
    };
    let archived = versions(ARCHIVE.iter());

    assert_eq!(
        history::state(&mut conn, &migrations).await.unwrap(),
        State::Empty
    );
    conn.ensure_migrations_table().await.unwrap();
    assert_eq!(
        history::state(&mut conn, &migrations).await.unwrap(),
        State::Empty
    );
    insert(LAST_BASE).await;
    assert_eq!(
        history::state(&mut conn, &migrations).await.unwrap(),
        State::Current
    );
    insert(archived[0]).await;
    assert_eq!(
        history::state(&mut conn, &migrations).await.unwrap(),
        State::Mixed {
            old: vec![archived[0]],
            new: vec![LAST_BASE]
        }
    );
    conn.execute("DELETE FROM _sqlx_migrations WHERE version > 20261218000000")
        .await
        .unwrap();
    assert_eq!(
        history::state(&mut conn, &migrations).await.unwrap(),
        State::Legacy {
            pending: archived[1..].to_vec()
        }
    );
    insert(20991231000000).await;
    assert!(matches!(
        history::state(&mut conn, &migrations).await.unwrap(),
        State::Mixed { new, .. } if new == [20991231000000]
    ));
}

#[tokio::test]
async fn an_old_instance_is_switched() {
    let pool = legacy_database(i64::MAX).await;
    let mut conn = pool.acquire().await.unwrap();
    let schema = of_public(&mut conn).await;
    let data = content(&pool).await;

    let report = migrate(&mut conn).await.unwrap();

    assert_eq!(
        report,
        Some(Report {
            applied_first: 0,
            old_rows: 107,
            new_rows: 5,
            measurements: unchanged_measurements(1),
        })
    );
    assert_bookkeeping_equals(&pool, &bases().await).await;
    assert_eq!(content(&pool).await, data);
    assert_eq!(of_public(&mut conn).await, schema);
    assert_nothing_is_held(&pool).await;

    let switched = bookkeeping(&pool).await;
    assert_eq!(migrate(&mut conn).await.unwrap(), None);
    assert_eq!(bookkeeping(&pool).await, switched);
    assert_nothing_is_held(&pool).await;
}

#[tokio::test]
async fn missing_old_migrations_are_applied_first() {
    let pool = legacy_database(V0_9_0).await;
    let mut conn = pool.acquire().await.unwrap();

    let report = migrate(&mut conn).await.unwrap().unwrap();

    assert_eq!(report.applied_first, 18);
    assert_eq!(report.old_rows, 107);
    assert_eq!(report.measurements, unchanged_measurements(1));
    assert_bookkeeping_equals(&pool, &bases().await).await;
}

#[tokio::test]
async fn migrations_after_the_bases_run_after_the_switch() {
    let migrations = with_later_migration(all_migrations().await, "CREATE TABLE later (id INT)");
    let pool = legacy_database(i64::MAX).await;
    let mut conn = pool.acquire().await.unwrap();

    let report = history::migrate(&mut conn, "public", &migrations)
        .await
        .unwrap()
        .unwrap();

    assert_eq!(report.new_rows, 5);
    assert_bookkeeping_equals(&pool, &migrations).await;
    assert!(data_tables(&pool).await.contains(&"later".to_owned()));
}

#[tokio::test]
async fn a_measurement_table_the_archive_still_creates_counts_as_empty() {
    const BEFORE_ACKNOWLEDGEMENTS: i64 = 20260828102826;
    let pool = database_after(&history_until(&ARCHIVE, BEFORE_ACKNOWLEDGEMENTS)).await;
    insert_readings(&pool).await;
    let missing = !data_tables(&pool)
        .await
        .contains(&"sensor_quality_acknowledgements".to_owned());
    assert!(missing);
    let mut conn = pool.acquire().await.unwrap();

    let report = migrate(&mut conn).await.unwrap().unwrap();

    assert_eq!(report.measurements, unchanged_measurements(0));
    assert_bookkeeping_equals(&pool, &bases().await).await;
}

/// The later migration waits for a lock this test holds, so the moment
/// between the switch and the end of the run can be looked at.
#[tokio::test]
async fn the_lock_is_held_until_the_later_migrations_are_through() {
    const GATE: &str = "4711";
    let migrations =
        with_later_migration(all_migrations().await, "SELECT pg_advisory_xact_lock(4711)");
    let pool = legacy_database(i64::MAX).await;
    let mut conn = pool.acquire().await.unwrap();
    let mut observer = pool.acquire().await.unwrap();
    observer
        .execute(format!("SET lock_timeout TO '200ms'; SELECT pg_advisory_lock({GATE})").as_str())
        .await
        .unwrap();

    let observe = async {
        tokio::time::timeout(Duration::from_secs(30), async {
            while !waits_for_an_advisory_lock(&pool).await {
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        })
        .await
        .expect("the later migration never started");
        assert_bookkeeping_equals(&pool, &bases().await).await;
        let taken = observer.lock().await.unwrap_err();
        let MigrateError::Execute(taken) = taken else {
            panic!("{taken:?}");
        };
        assert_eq!(error_code(taken).as_deref(), Some("55P03"));
        observer
            .execute(format!("SELECT pg_advisory_unlock({GATE})").as_str())
            .await
            .unwrap();
    };
    let (outcome, ()) = tokio::join!(history::migrate(&mut conn, "public", &migrations), observe);

    assert!(outcome.unwrap().is_some());
    assert_bookkeeping_equals(&pool, &migrations).await;
    assert_nothing_is_held(&pool).await;
}

async fn waits_for_an_advisory_lock(pool: &PgPool) -> bool {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM pg_locks l JOIN pg_database d ON d.oid = l.database
                         WHERE l.locktype = 'advisory' AND NOT l.granted
                           AND d.datname = current_database())",
    )
    .fetch_one(pool)
    .await
    .unwrap()
}

#[tokio::test]
async fn a_failing_later_migration_leaves_the_switched_history() {
    let broken = with_later_migration(all_migrations().await, "SELECT no_such_function()");
    let pool = legacy_database(i64::MAX).await;
    let mut conn = pool.acquire().await.unwrap();

    let error = history::migrate(&mut conn, "public", &broken)
        .await
        .unwrap_err();

    let HistoryError::AfterSwitch { report, source } = &error else {
        panic!("{error:?}");
    };
    assert_eq!(report.old_rows, 107);
    assert!(matches!(
        source,
        MigrateError::ExecuteMigration(_, 20991231000000)
    ));
    assert!(error.to_string().contains("no_such_function"), "{error}");
    assert_bookkeeping_equals(&pool, &bases().await).await;
    assert_nothing_is_held(&pool).await;

    let repaired = with_later_migration(all_migrations().await, "SELECT 1");
    let second = history::migrate(&mut conn, "public", &repaired).await;
    assert_eq!(second.unwrap(), None);
    assert_bookkeeping_equals(&pool, &repaired).await;
}

#[tokio::test]
async fn a_deviating_instance_is_left_alone() {
    let pool = legacy_database(i64::MAX).await;
    pool.execute("CREATE INDEX handmade_idx ON vehicles (height)")
        .await
        .unwrap();
    let before = bookkeeping(&pool).await;
    let mut conn = pool.acquire().await.unwrap();

    let error = migrate(&mut conn).await.unwrap_err();

    let HistoryError::Deviates {
        applied_first: 0,
        differences,
    } = error
    else {
        panic!("{error:?}");
    };
    assert_eq!(
        differences,
        [Difference {
            side: Side::OnlyInstance,
            object: "index vehicles CREATE INDEX handmade_idx ON vehicles USING btree (height) \
                     valid=true"
                .to_owned(),
        }]
    );
    assert_eq!(bookkeeping(&pool).await, before);
    assert_nothing_is_held(&pool).await;
}

#[tokio::test]
async fn old_migrations_applied_before_a_deviation_stay_and_are_counted() {
    let pool = legacy_database(V0_9_0).await;
    pool.execute("CREATE INDEX handmade_idx ON vehicles (height)")
        .await
        .unwrap();
    let mut conn = pool.acquire().await.unwrap();

    let error = migrate(&mut conn).await.unwrap_err();

    assert!(
        matches!(&error, HistoryError::Deviates { applied_first: 18, differences } if differences.len() == 1),
        "{error:?}"
    );
    assert!(error.to_string().contains("18"), "{error}");
    assert_bookkeeping_equals(&pool, &ARCHIVE).await;

    pool.execute("DROP INDEX handmade_idx").await.unwrap();
    let report = migrate(&mut conn).await.unwrap().unwrap();
    assert_eq!(report.applied_first, 0);
    assert_bookkeeping_equals(&pool, &bases().await).await;
}

/// Lives beside `public`, so the comparison of the schemas does not see it.
async fn on_new_bookkeeping_rows(pool: &PgPool, statement: &str) {
    pool.execute(
        format!(
            "CREATE SCHEMA handmade;
             CREATE FUNCTION handmade.interfere() RETURNS trigger LANGUAGE plpgsql AS $$
               BEGIN {statement}; RETURN NEW; END $$;
             CREATE TRIGGER interfere BEFORE INSERT ON _sqlx_migrations
               FOR EACH ROW EXECUTE FUNCTION handmade.interfere();"
        )
        .as_str(),
    )
    .await
    .unwrap();
}

#[tokio::test]
async fn a_failure_before_commit_keeps_the_old_history() {
    let pool = legacy_database(i64::MAX).await;
    on_new_bookkeeping_rows(&pool, "RAISE EXCEPTION 'interfered'").await;
    let before = bookkeeping(&pool).await;
    let mut conn = pool.acquire().await.unwrap();

    let error = migrate(&mut conn).await.unwrap_err();

    assert!(
        matches!(
            error,
            HistoryError::Database {
                applied_first: Some(0),
                ..
            }
        ),
        "{error:?}"
    );
    assert!(error.to_string().contains("interfered"), "{error}");
    assert_eq!(bookkeeping(&pool).await, before);
    assert_nothing_is_held(&pool).await;

    pool.execute("DROP TRIGGER interfere ON _sqlx_migrations")
        .await
        .unwrap();
    assert!(migrate(&mut conn).await.unwrap().is_some());
    assert_bookkeeping_equals(&pool, &bases().await).await;
}

#[tokio::test]
async fn a_failing_old_migration_frees_the_lock() {
    let pool = legacy_database(V0_9_0).await;
    pool.execute("CREATE TABLE module_settings (id INT)")
        .await
        .unwrap();
    let mut conn = pool.acquire().await.unwrap();

    let error = migrate(&mut conn).await.unwrap_err();

    assert!(
        matches!(
            error,
            HistoryError::Migrate {
                applied_first: Some(5),
                source: MigrateError::ExecuteMigration(_, 20261204100000),
            }
        ),
        "{error:?}"
    );
    assert!(error.to_string().contains("already exists"), "{error}");
    assert_bookkeeping_equals(&pool, &history_until(&ARCHIVE, 20261130100000)).await;
    assert_nothing_is_held(&pool).await;
}

#[tokio::test]
async fn a_lost_connection_keeps_what_was_committed() {
    let pool = legacy_database(V0_9_0).await;
    on_new_bookkeeping_rows(
        &pool,
        "IF NEW.version = 20261123120000 THEN PERFORM pg_terminate_backend(pg_backend_pid()); END IF",
    )
    .await;
    let mut conn = pool.acquire().await.unwrap();

    let error = migrate(&mut conn).await.unwrap_err();

    assert!(
        matches!(
            error,
            HistoryError::Migrate {
                applied_first: None,
                ..
            }
        ),
        "{error:?}"
    );
    assert_bookkeeping_equals(&pool, &history_until(&ARCHIVE, 20261119204847)).await;
    assert_nothing_is_held(&pool).await;
}

/// A deferred trigger ends the session while it commits.
#[tokio::test]
async fn a_connection_lost_in_the_commit_leaves_the_answer_to_the_next_run() {
    let pool = legacy_database(i64::MAX).await;
    pool.execute(
        "CREATE SCHEMA handmade;
         CREATE FUNCTION handmade.hang_up() RETURNS trigger LANGUAGE plpgsql AS $$
           BEGIN PERFORM pg_terminate_backend(pg_backend_pid()); RETURN NULL; END $$;
         CREATE CONSTRAINT TRIGGER hang_up AFTER INSERT ON _sqlx_migrations
           DEFERRABLE INITIALLY DEFERRED
           FOR EACH ROW EXECUTE FUNCTION handmade.hang_up();",
    )
    .await
    .unwrap();
    let before = bookkeeping(&pool).await;
    let mut conn = pool.acquire().await.unwrap();

    let error = migrate(&mut conn).await.unwrap_err();

    assert!(
        matches!(
            error,
            HistoryError::Unconfirmed {
                applied_first: 0,
                ..
            }
        ),
        "{error:?}"
    );
    assert!(
        error.to_string().contains("the next run finds out"),
        "{error}"
    );
    assert_eq!(bookkeeping(&pool).await, before);
    assert_nothing_is_held(&pool).await;

    pool.execute("DROP TRIGGER hang_up ON _sqlx_migrations")
        .await
        .unwrap();
    let mut next = pool.acquire().await.unwrap();
    assert!(migrate(&mut next).await.unwrap().is_some());
}

/// An event trigger stands in for an old migration that deletes readings.
#[tokio::test]
async fn a_lower_count_is_reported_and_does_not_stop_the_switch() {
    let pool = legacy_database(V0_9_0).await;
    pool.execute(
        "CREATE SCHEMA handmade;
         CREATE FUNCTION handmade.forget() RETURNS event_trigger LANGUAGE plpgsql AS $$
           BEGIN DELETE FROM public.sensor_quality_acknowledgements; END $$;
         CREATE EVENT TRIGGER forget ON ddl_command_end EXECUTE FUNCTION handmade.forget();",
    )
    .await
    .unwrap();
    let mut conn = pool.acquire().await.unwrap();

    let report = migrate(&mut conn).await.unwrap().unwrap();

    let lost: Vec<(&str, i64)> = report
        .measurements
        .iter()
        .map(|measurement| (measurement.table, measurement.lost()))
        .collect();
    assert_eq!(
        lost,
        [
            ("sensor_data", 0),
            ("sensor_data_ability_values", 0),
            ("sensor_quality_acknowledgements", 1),
        ]
    );
    assert_bookkeeping_equals(&pool, &bases().await).await;
}

#[tokio::test]
async fn parallel_runs_switch_once() {
    let pool = legacy_database(i64::MAX).await;
    let mut one = pool.acquire().await.unwrap();
    let mut other = pool.acquire().await.unwrap();

    let (one, other) = tokio::join!(migrate(&mut one), migrate(&mut other));

    let switched = [one.unwrap(), other.unwrap()];
    assert_eq!(switched.iter().flatten().count(), 1, "{switched:?}");
    assert_bookkeeping_equals(&pool, &bases().await).await;
}

/// The old server keeps serving meanwhile: not even a lock that only lets
/// readers through may hold the switch up.
#[tokio::test]
async fn the_switch_only_reads_the_data_tables() {
    let pool = legacy_database(i64::MAX).await;
    let tables = data_tables(&pool).await.join(", ");
    let mut server = pool.begin().await.unwrap();
    server
        .execute(format!("LOCK TABLE {tables} IN EXCLUSIVE MODE").as_str())
        .await
        .unwrap();
    let mut conn = pool.acquire().await.unwrap();
    conn.execute("SET lock_timeout TO '5s'").await.unwrap();

    assert!(migrate(&mut conn).await.unwrap().is_some());
}

#[tokio::test]
async fn an_unknown_or_failed_old_migration_aborts() {
    let pool = legacy_database(V0_9_0).await;
    let mut conn = pool.acquire().await.unwrap();
    let abort = async |conn: &mut PgConnection, change: &str| {
        pool.execute(change).await.unwrap();
        let before = (bookkeeping(&pool).await, content(&pool).await);
        let error = migrate(conn).await.unwrap_err();
        assert_eq!((bookkeeping(&pool).await, content(&pool).await), before);
        assert_nothing_is_held(&pool).await;
        error
    };

    let unknown = abort(
        &mut conn,
        "INSERT INTO _sqlx_migrations VALUES (42, 'foreign', now(), true, '', 0)",
    )
    .await;
    assert!(
        matches!(
            unknown,
            HistoryError::Migrate {
                applied_first: Some(0),
                source: MigrateError::VersionMissing(42),
            }
        ),
        "{unknown:?}"
    );

    let failed = abort(
        &mut conn,
        "DELETE FROM _sqlx_migrations WHERE version = 42;
         UPDATE _sqlx_migrations SET success = false WHERE version = 20261029100000",
    )
    .await;
    assert!(
        matches!(
            failed,
            HistoryError::Migrate {
                applied_first: Some(0),
                source: MigrateError::Dirty(V0_9_0),
            }
        ),
        "{failed:?}"
    );
}

#[tokio::test]
async fn a_mixed_history_aborts() {
    let pool = legacy_database(i64::MAX).await;
    pool.execute(
        format!("INSERT INTO _sqlx_migrations VALUES ({LAST_BASE}, '', now(), true, '', 0)")
            .as_str(),
    )
    .await
    .unwrap();
    let before = bookkeeping(&pool).await;
    let mut conn = pool.acquire().await.unwrap();

    let error = migrate(&mut conn).await.unwrap_err();

    assert!(
        matches!(&error, HistoryError::Mixed { old, new } if old.len() == 107 && *new == [LAST_BASE]),
        "{error:?}"
    );
    assert_eq!(bookkeeping(&pool).await, before);
    assert_nothing_is_held(&pool).await;
}

#[tokio::test]
async fn an_empty_database_runs_the_bases() {
    let pool = testkit::empty_database().await;
    let mut conn = pool.acquire().await.unwrap();

    assert_eq!(migrate(&mut conn).await.unwrap(), None);

    assert_bookkeeping_equals(&pool, &all_migrations().await).await;
    assert_nothing_is_held(&pool).await;
}

/// `public` is already switched and holds no readings here, so a look into
/// the wrong schema shows.
#[tokio::test]
async fn a_schema_beside_public_is_switched() {
    let pool = database_after(&all_migrations().await).await;
    let mut conn = pool.acquire().await.unwrap();
    conn.execute(
        r#"CREATE SCHEMA "Odd ""tenant";
           SET search_path TO "Odd ""tenant", public;"#,
    )
    .await
    .unwrap();
    let migrations = all_migrations().await;
    assert_eq!(
        history::state(&mut conn, &migrations).await.unwrap(),
        State::Empty
    );
    ARCHIVE.run(&mut *conn).await.unwrap();
    conn.execute(
        "INSERT INTO sensors (id, model_id, type, organization_id)
           SELECT 'probe', m.id, 'lorawan', o.id
             FROM sensor_models m, organizations o
            WHERE m.name = 'EcoDrizzler' AND o.parent_id IS NULL;
         INSERT INTO sensor_data (id, sensor_id, data) VALUES (gen_random_uuid(), 'probe', '{}');",
    )
    .await
    .unwrap();

    let wrong = history::migrate(&mut conn, "public", &migrations).await;
    assert!(
        matches!(
            &wrong,
            Err(HistoryError::WrongSchema { schema, current: Some(current) })
                if schema == "public" && current == r#"Odd "tenant"#
        ),
        "{wrong:?}"
    );

    let report = history::migrate(&mut conn, r#"Odd "tenant"#, &migrations)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(report.old_rows, 107);
    assert_eq!(report.measurements[0].before, 1);
}
