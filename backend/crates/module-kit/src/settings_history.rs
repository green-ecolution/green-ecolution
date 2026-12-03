use domain::{Id, RepositoryError, organization::Organization};
use uuid::Uuid;

pub struct SettingChange<'a> {
    pub organization: Id<Organization>,
    pub key: &'a str,
    pub previous: Option<serde_json::Value>,
    pub new: Option<serde_json::Value>,
    pub actor: Option<Uuid>,
}

/// Runs inside the caller's transaction so a failing history row rolls the value back with it.
pub async fn record_setting_change(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    change: SettingChange<'_>,
) -> Result<(), RepositoryError> {
    if change.previous == change.new {
        return Ok(());
    }
    sqlx::query!(
        r#"INSERT INTO organization_settings_history
               (id, organization_id, setting_key, previous_value, new_value, changed_by)
           VALUES ($1, $2, $3, $4, $5, $6)"#,
        Uuid::now_v7(),
        change.organization.value(),
        change.key,
        change.previous,
        change.new,
        change.actor,
    )
    .execute(&mut **tx)
    .await?;
    Ok(())
}
