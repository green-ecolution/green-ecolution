//! Brings the stored role templates and their organization copies up to the
//! declared catalog. Additive only: nothing is removed, renamed or restored.

use std::collections::{BTreeMap, BTreeSet};

use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use domain::{
    Id, RepositoryError,
    role::{DeclaredTemplate, Role, RoleTemplateCatalog, RoleTemplateKey, TemplateChange},
};

/// Replicas start concurrently; without the lock two of them would both see a
/// new template as missing and race on its copies.
const ROLE_TEMPLATE_LOCK: i64 = 0x726f_6c65_5f74_706c;

pub struct PgRoleTemplates {
    pool: PgPool,
}

impl PgRoleTemplates {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    #[tracing::instrument(level = "trace", skip_all)]
    pub async fn reconcile(
        &self,
        catalog: &RoleTemplateCatalog,
    ) -> Result<Vec<(RoleTemplateKey, TemplateChange)>, RepositoryError> {
        let mut tx = self.pool.begin().await?;
        sqlx::query!(
            "SELECT 1 AS locked FROM pg_advisory_xact_lock($1)",
            ROLE_TEMPLATE_LOCK
        )
        .fetch_one(&mut *tx)
        .await?;

        let stored: BTreeMap<String, BTreeSet<String>> = sqlx::query!(
            r#"SELECT template_key AS "template_key!", permissions
               FROM roles
               WHERE organization_id IS NULL AND template_key IS NOT NULL"#
        )
        .fetch_all(&mut *tx)
        .await?
        .into_iter()
        .map(|row| (row.template_key, row.permissions.into_iter().collect()))
        .collect();

        let mut changes = Vec::with_capacity(catalog.templates().len());
        for template in catalog.templates() {
            let change =
                TemplateChange::between(stored.get(template.key.as_str()), &template.permissions);
            match &change {
                TemplateChange::Create => create(&mut tx, template).await?,
                TemplateChange::Extend { previous, next } => {
                    extend(&mut tx, &template.key, previous, next).await?
                }
                TemplateChange::Unchanged => {}
            }
            changes.push((template.key.clone(), change));
        }
        tx.commit().await?;
        Ok(changes)
    }
}

async fn create(
    conn: &mut PgConnection,
    template: &DeclaredTemplate,
) -> Result<(), RepositoryError> {
    let permissions: Vec<String> = template
        .permissions
        .iter()
        .map(ToString::to_string)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let description = template.description.as_ref().map(|d| d.as_str());

    // Ids are minted here, not by the database, because a role's created_at
    // is read back from its v7 id.
    sqlx::query!(
        "INSERT INTO roles (id, organization_id, name, description, permissions, template_key)
         VALUES ($1, NULL, $2, $3, $4, $5)",
        Id::<Role>::new_v7().value(),
        template.name.as_str(),
        description,
        &permissions,
        template.key.as_str(),
    )
    .execute(&mut *conn)
    .await?;

    let organizations: Vec<Uuid> = sqlx::query_scalar!("SELECT id FROM organizations")
        .fetch_all(&mut *conn)
        .await?;
    let ids: Vec<Uuid> = organizations
        .iter()
        .map(|_| Id::<Role>::new_v7().value())
        .collect();
    // An organization already owning a role of that name keeps it and gets no copy.
    sqlx::query!(
        "INSERT INTO roles (id, organization_id, name, description, permissions, template_key)
         SELECT copy.id, copy.organization_id, $3, $4, $5, $6
         FROM unnest($1::uuid[], $2::uuid[]) AS copy(id, organization_id)
         ON CONFLICT (organization_id, name) DO NOTHING",
        &ids,
        &organizations,
        template.name.as_str(),
        description,
        &permissions,
        template.key.as_str(),
    )
    .execute(&mut *conn)
    .await?;
    Ok(())
}

async fn extend(
    conn: &mut PgConnection,
    key: &RoleTemplateKey,
    previous: &BTreeSet<String>,
    next: &BTreeSet<String>,
) -> Result<(), RepositoryError> {
    let previous: Vec<String> = previous.iter().cloned().collect();
    let next: Vec<String> = next.iter().cloned().collect();

    sqlx::query!(
        "UPDATE roles SET permissions = $2
         WHERE organization_id IS NULL AND template_key = $1",
        key.as_str(),
        &next,
    )
    .execute(&mut *conn)
    .await?;

    // A copy whose set differs from the template's previous set was edited and
    // stays as it is. Mutual containment compares as sets, independent of order,
    // duplicates and the database collation a sorted comparison would depend on.
    sqlx::query!(
        "UPDATE roles SET permissions = $2
         WHERE organization_id IS NOT NULL AND template_key = $1
           AND permissions @> $3 AND permissions <@ $3",
        key.as_str(),
        &next,
        &previous,
    )
    .execute(&mut *conn)
    .await?;
    Ok(())
}
