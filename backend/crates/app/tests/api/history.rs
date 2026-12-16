use std::{
    borrow::Cow,
    collections::{BTreeMap, BTreeSet},
};

use app::history::{
    ARCHIVE,
    snapshot::{self, Side, Snapshot},
};
use domain::module::ModuleKind;
use server::{infra::pg_role_templates::PgRoleTemplates, service::role_templates::build_catalog};
use sqlx::{
    Connection, Executor, PgConnection, PgPool,
    migrate::{Migration, MigrationType, Migrator},
};

async fn bases() -> Migrator {
    server::migrations::migrator(&app::modules::registered())
        .await
        .unwrap()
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
#[tokio::test]
async fn bases_run_core_then_inventories_then_tasks() {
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
