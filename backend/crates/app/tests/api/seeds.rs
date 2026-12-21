use std::collections::BTreeSet;

use server::infra::pg_role_templates::PgRoleTemplates;
use server::seeds::{merged_seeds, run_seeds};
use server::service::role_templates::build_catalog;
use uuid::{Uuid, uuid};

use crate::helpers::spawn_app;

const ROOT: Uuid = uuid!("01980000-0000-7000-8000-000000000001");
const TBZ: Uuid = uuid!("01980000-0000-7000-8000-000000000002");
const EXTERN_A: Uuid = uuid!("01980000-0000-7000-8000-000000000003");
const EXTERN_B: Uuid = uuid!("01980000-0000-7000-8000-000000000004");
const ADMIN_USER: Uuid = uuid!("01980000-0000-7000-8001-000000000001");

#[tokio::test]
async fn seeded_organizations_hold_every_template() {
    let app = spawn_app().await;
    let pool = &app.db_pool;
    let modules = app::modules::registered();
    let catalog = build_catalog(&modules).expect("catalog");

    sqlx::query("DELETE FROM roles")
        .execute(pool)
        .await
        .expect("clear roles");
    PgRoleTemplates::new(pool.clone())
        .reconcile(&catalog)
        .await
        .expect("reconcile");
    run_seeds(pool, &merged_seeds(&modules).expect("seeds"))
        .await
        .expect("seeds apply");

    let declared: BTreeSet<String> = catalog
        .templates()
        .iter()
        .map(|t| t.key.as_str().to_string())
        .collect();
    assert!(!declared.is_empty());

    for org in [TBZ, EXTERN_A, EXTERN_B] {
        let keys: Vec<Option<String>> = sqlx::query_scalar(
            "SELECT template_key FROM roles WHERE organization_id = $1 ORDER BY template_key",
        )
        .bind(org)
        .fetch_all(pool)
        .await
        .expect("roles of org");
        let keys: Vec<String> = keys
            .into_iter()
            .map(|key| key.expect("copy keeps its template key"))
            .collect();
        assert_eq!(
            keys.iter().cloned().collect::<BTreeSet<_>>(),
            declared,
            "organization {org}"
        );
        assert_eq!(keys.len(), declared.len(), "one copy per template in {org}");
    }

    let root_keys: BTreeSet<String> = sqlx::query_scalar(
        "SELECT template_key FROM roles WHERE organization_id = $1 AND template_key IS NOT NULL",
    )
    .bind(ROOT)
    .fetch_all(pool)
    .await
    .expect("roles of root")
    .into_iter()
    .collect();
    assert_eq!(root_keys, declared, "root organization");

    let foreign_versions: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM roles
         WHERE organization_id = ANY($1) AND uuid_extract_version(id) IS DISTINCT FROM 7",
    )
    .bind([TBZ, EXTERN_A, EXTERN_B].as_slice())
    .fetch_one(pool)
    .await
    .expect("count non-v7 ids");
    assert_eq!(foreign_versions, 0, "seeded copies carry v7 ids");

    let assigned: BTreeSet<(Uuid, Uuid, String)> = sqlx::query_as(
        "SELECT a.user_id, r.organization_id, r.name FROM role_assignments a
         JOIN roles r ON r.id = a.role_id",
    )
    .fetch_all(pool)
    .await
    .expect("assignments")
    .into_iter()
    .collect();
    assert_eq!(assigned, expected_assignments());
}

fn expected_assignments() -> BTreeSet<(Uuid, Uuid, String)> {
    let names = [
        "Administrator",
        "Baumpflege",
        "Sensorik",
        "Routenplanung",
        "Beobachter",
    ];
    let mut expected = BTreeSet::from([
        (ADMIN_USER, ROOT, "Administrator".to_string()),
        (Uuid::nil(), TBZ, "Administrator".to_string()),
    ]);
    for (org, prefix) in [(TBZ, 0x10_u128), (EXTERN_A, 0x20), (EXTERN_B, 0x30)] {
        for (i, name) in names.iter().enumerate() {
            let user = ADMIN_USER.as_u128() + prefix + i as u128;
            expected.insert((Uuid::from_u128(user), org, name.to_string()));
        }
    }
    expected
}
