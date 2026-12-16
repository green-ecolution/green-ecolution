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
const TBZ_TREE_CARE_USER: Uuid = uuid!("01980000-0000-7000-8001-000000000012");

async fn role_of(pool: &sqlx::PgPool, user: Uuid) -> (Uuid, String) {
    sqlx::query_as(
        "SELECT r.organization_id, r.name FROM role_assignments a
         JOIN roles r ON r.id = a.role_id WHERE a.user_id = $1",
    )
    .bind(user)
    .fetch_one(pool)
    .await
    .expect("user holds exactly one role")
}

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

    assert_eq!(
        role_of(pool, ADMIN_USER).await,
        (ROOT, "Administrator".to_string())
    );
    assert_eq!(
        role_of(pool, TBZ_TREE_CARE_USER).await,
        (TBZ, "Baumpflege".to_string())
    );
    assert_eq!(
        role_of(pool, Uuid::nil()).await,
        (TBZ, "Administrator".to_string())
    );
}
