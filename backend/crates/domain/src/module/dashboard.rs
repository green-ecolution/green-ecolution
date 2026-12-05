use std::collections::BTreeMap;

use async_trait::async_trait;

use crate::{
    Id, RepositoryError, authorization::ResourceKey, authorization::Visibility,
    organization::Organization, target::TargetRef,
};

/// `Critical` sorts before `Warning`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Severity {
    Critical,
    Warning,
}

/// `kind` is a stable discriminator the client labels; the core adds the module key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DashboardFigure {
    pub kind: &'static str,
    pub count: i64,
    pub severity: Option<Severity>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AttentionItem {
    pub target: TargetRef,
    pub label: String,
    pub organization_id: Id<Organization>,
    pub severity: Severity,
    /// Within one severity, higher comes first. Range 0.0..=1.0.
    pub weight: f64,
    pub reason_code: &'static str,
    pub reason_values: BTreeMap<&'static str, i64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectTotal {
    pub kind: &'static str,
    pub count: i64,
}

/// A module's contribution to the start page. Every method sees only the
/// organizations in `visible`.
#[async_trait]
pub trait DashboardProvider: Send + Sync {
    /// The right a caller needs to see this module's part at all.
    fn resource(&self) -> ResourceKey;

    async fn figures(&self, visible: &Visibility) -> Result<Vec<DashboardFigure>, RepositoryError>;

    async fn attention(
        &self,
        visible: &Visibility,
        limit: usize,
    ) -> Result<Vec<AttentionItem>, RepositoryError>;

    async fn totals(&self, visible: &Visibility) -> Result<Vec<ObjectTotal>, RepositoryError>;
}

/// Severity first, then weight descending, then label ascending.
pub fn rank_attention(items: Vec<AttentionItem>, limit: usize) -> Vec<AttentionItem> {
    rank_by(items, limit, |i| (i.severity, i.weight, i.label.as_str()))
}

/// [`rank_attention`] for any row type; `key` yields severity, weight and label.
pub fn rank_by<T>(
    mut items: Vec<T>,
    limit: usize,
    key: impl for<'a> Fn(&'a T) -> (Severity, f64, &'a str),
) -> Vec<T> {
    items.sort_by(|a, b| {
        let (a, b) = (key(a), key(b));
        a.0.cmp(&b.0)
            .then_with(|| b.1.total_cmp(&a.1))
            .then_with(|| a.2.cmp(b.2))
    });
    items.truncate(limit);
    items
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;

    fn item(label: &str, severity: Severity, weight: f64) -> AttentionItem {
        AttentionItem {
            target: TargetRef::new("alpha", "thing", Uuid::now_v7()).unwrap(),
            label: label.to_string(),
            organization_id: Id::new_v7(),
            severity,
            weight,
            reason_code: "test",
            reason_values: BTreeMap::new(),
        }
    }

    fn labels(items: &[AttentionItem]) -> Vec<&str> {
        items.iter().map(|i| i.label.as_str()).collect()
    }

    #[test]
    fn rank_puts_critical_before_warning() {
        let ranked = rank_attention(
            vec![
                item("warn", Severity::Warning, 1.0),
                item("crit", Severity::Critical, 0.1),
            ],
            6,
        );
        assert_eq!(labels(&ranked), ["crit", "warn"]);
    }

    #[test]
    fn rank_orders_by_weight_then_label() {
        let ranked = rank_attention(
            vec![
                item("Bleeck", Severity::Critical, 0.9),
                item("Am Hafen", Severity::Critical, 0.9),
                item("Zoo", Severity::Critical, 0.95),
            ],
            6,
        );
        assert_eq!(labels(&ranked), ["Zoo", "Am Hafen", "Bleeck"]);
    }

    #[test]
    fn rank_truncates_to_limit() {
        let items = (0..8)
            .map(|i| item(&format!("n{i}"), Severity::Warning, 0.5))
            .collect();
        assert_eq!(rank_attention(items, 6).len(), 6);
    }
}
