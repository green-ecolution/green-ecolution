use std::collections::HashMap;

use domain::{
    Id, RepositoryError,
    organization::Organization,
    settings::{InheritLevel, Patch, inherit},
    shared::error::ValidationError,
};
use serde_json::Value;

use super::SettingsDeclaration;

/// What one organization stored for a module, keyed by setting.
#[derive(Debug, Clone)]
pub struct StoredLevel {
    pub organization_id: Id<Organization>,
    pub values: HashMap<String, Value>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FieldResolution {
    pub key: &'static str,
    pub unit: &'static str,
    pub value: Value,
    /// What applies without the organization's own value.
    pub inherited: Value,
}

/// `chain` runs root first, target last. Keys no field declares any more are skipped.
pub fn resolve(
    decl: &SettingsDeclaration,
    chain: &[StoredLevel],
    target: Id<Organization>,
) -> Result<Vec<FieldResolution>, RepositoryError> {
    decl.fields()
        .iter()
        .map(|field| {
            let levels = chain
                .iter()
                .map(|level| {
                    Ok(InheritLevel {
                        organization_id: level.organization_id,
                        value: level
                            .values
                            .get(field.key)
                            .map(|raw| field.normalize(raw))
                            .transpose()?,
                    })
                })
                .collect::<Result<Vec<_>, ValidationError>>()?;
            let inherited = inherit(field.default.clone(), &levels, target);
            Ok(FieldResolution {
                key: field.key,
                unit: field.unit,
                value: inherited.value,
                inherited: inherited.inherited,
            })
        })
        .collect()
}

/// Turns a submitted body into patches in declaration order. `null` is no
/// change; a value equal to the inherited one drops the own value.
pub fn settle(
    decl: &SettingsDeclaration,
    inherited: &[FieldResolution],
    submitted: HashMap<String, Option<Value>>,
) -> Result<Vec<(&'static str, Patch<Value>)>, ValidationError> {
    if let Some(unknown) = submitted.keys().find(|key| decl.get(key).is_none()) {
        return Err(ValidationError::InvalidFormat {
            field: "settings",
            reason: format!("unknown setting `{unknown}`"),
        });
    }
    let mut patches = Vec::new();
    for field in decl.fields() {
        let Some(Some(raw)) = submitted.get(field.key) else {
            continue;
        };
        let value = field.normalize(raw)?;
        let current = inherited.iter().find(|f| f.key == field.key);
        let patch = match current {
            Some(f) if f.inherited == value => Patch::Clear,
            // Effective but not inherited means it is the own value; the store holds it
            // raw (a migrated 55 for 55.0), so only this normalized comparison sees no change.
            Some(f) if f.value == value => continue,
            _ => Patch::Set(value),
        };
        patches.push((field.key, patch));
    }
    Ok(patches)
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use domain::{Id, RepositoryError, organization::Organization, settings::Patch};
    use serde_json::{Value, json};

    use super::*;
    use crate::settings::{ResolvedSettings, Setting, SettingsDeclaration};

    fn demand_of(liters: f64) -> Result<f64, domain::shared::error::ValidationError> {
        if (1.0..=1000.0).contains(&liters) {
            Ok(liters)
        } else {
            Err(domain::shared::error::ValidationError::OutOfRange {
                field: "settings.demand",
                min: 1.0,
                max: 1000.0,
                got: liters,
            })
        }
    }

    fn ttl_of(secs: i64) -> Result<i64, domain::shared::error::ValidationError> {
        if (3_600..=1_209_600).contains(&secs) {
            Ok(secs)
        } else {
            Err(domain::shared::error::ValidationError::OutOfRange {
                field: "settings.ttl",
                min: 3_600.0,
                max: 1_209_600.0,
                got: secs as f64,
            })
        }
    }

    const DEMAND: Setting<f64, f64> = Setting::new("demand", "l", demand_of, |v| *v);
    const TTL: Setting<i64, i64> = Setting::new("ttl_secs", "s", ttl_of, |v| *v);

    fn declaration() -> SettingsDeclaration {
        SettingsDeclaration::new()
            .field(DEMAND, 80.0)
            .unwrap()
            .field(TTL, 86_400)
            .unwrap()
    }

    fn level(org: Id<Organization>, values: &[(&str, Value)]) -> StoredLevel {
        StoredLevel {
            organization_id: org,
            values: values
                .iter()
                .map(|(k, v)| ((*k).to_string(), v.clone()))
                .collect(),
        }
    }

    fn field<'a>(resolved: &'a [FieldResolution], key: &str) -> &'a FieldResolution {
        resolved.iter().find(|f| f.key == key).unwrap()
    }

    fn submitted(values: &[(&str, Option<Value>)]) -> HashMap<String, Option<Value>> {
        values
            .iter()
            .map(|(k, v)| ((*k).to_string(), v.clone()))
            .collect()
    }

    #[test]
    fn defaults_apply_without_values() {
        let (root, leaf) = (Id::new_v7(), Id::new_v7());
        let r = resolve(&declaration(), &[level(root, &[]), level(leaf, &[])], leaf).unwrap();
        let demand = field(&r, "demand");
        assert_eq!(demand.value, json!(80.0));
        assert_eq!(demand.inherited, json!(80.0));
        assert_eq!(demand.unit, "l");
        assert_eq!(field(&r, "ttl_secs").value, json!(86_400));
    }

    #[test]
    fn inherited_value_comes_from_the_nearest_ancestor() {
        let (root, leaf) = (Id::new_v7(), Id::new_v7());
        let chain = [level(root, &[("demand", json!(50))]), level(leaf, &[])];
        let r = resolve(&declaration(), &chain, leaf).unwrap();
        assert_eq!(field(&r, "demand").value, json!(50.0));
        assert_eq!(field(&r, "demand").inherited, json!(50.0));
    }

    #[test]
    fn an_own_value_overrides_and_keeps_the_inherited_one() {
        let (root, leaf) = (Id::new_v7(), Id::new_v7());
        let chain = [level(root, &[]), level(leaf, &[("demand", json!(120))])];
        let r = resolve(&declaration(), &chain, leaf).unwrap();
        assert_eq!(field(&r, "demand").value, json!(120.0));
        assert_eq!(field(&r, "demand").inherited, json!(80.0));
    }

    #[test]
    fn a_stored_key_nobody_declares_is_ignored() {
        let root = Id::new_v7();
        let chain = [level(root, &[("gone", json!(1))])];
        assert!(resolve(&declaration(), &chain, root).is_ok());
    }

    #[test]
    fn a_stored_value_outside_the_range_is_a_data_integrity_error() {
        let root = Id::new_v7();
        let chain = [level(root, &[("demand", json!(0.5))])];
        assert!(matches!(
            resolve(&declaration(), &chain, root),
            Err(RepositoryError::DataIntegrity(_))
        ));
    }

    #[test]
    fn a_value_equal_to_the_inherited_one_settles_to_clear() {
        let root = Id::new_v7();
        let decl = declaration();
        let inherited = resolve(&decl, &[level(root, &[])], root).unwrap();
        let patches = settle(
            &decl,
            &inherited,
            submitted(&[
                ("demand", Some(json!(80))),
                ("ttl_secs", Some(json!(7_200))),
            ]),
        )
        .unwrap();
        assert_eq!(
            patches,
            vec![
                ("demand", Patch::Clear),
                ("ttl_secs", Patch::Set(json!(7_200)))
            ]
        );
    }

    #[test]
    fn a_set_value_is_stored_normalized() {
        let root = Id::new_v7();
        let decl = declaration();
        let inherited = resolve(&decl, &[level(root, &[])], root).unwrap();
        let patches = settle(&decl, &inherited, submitted(&[("demand", Some(json!(60)))])).unwrap();
        assert_eq!(patches, vec![("demand", Patch::Set(json!(60.0)))]);
    }

    #[test]
    fn resubmitting_the_own_value_changes_nothing() {
        let root = Id::new_v7();
        let decl = declaration();
        let current = resolve(&decl, &[level(root, &[("demand", json!(55))])], root).unwrap();
        let patches = settle(&decl, &current, submitted(&[("demand", Some(json!(55.0)))])).unwrap();
        assert!(patches.is_empty());
    }

    #[test]
    fn null_is_omitted() {
        let root = Id::new_v7();
        let decl = declaration();
        let inherited = resolve(&decl, &[level(root, &[])], root).unwrap();
        let patches = settle(&decl, &inherited, submitted(&[("demand", None)])).unwrap();
        assert!(patches.is_empty());
    }

    #[test]
    fn an_unknown_key_is_refused() {
        let root = Id::new_v7();
        let decl = declaration();
        let inherited = resolve(&decl, &[level(root, &[])], root).unwrap();
        let err = settle(&decl, &inherited, submitted(&[("nope", Some(json!(1)))])).unwrap_err();
        assert!(err.to_string().contains("nope"), "{err}");
    }

    #[test]
    fn out_of_range_and_wrong_types_are_refused() {
        let root = Id::new_v7();
        let decl = declaration();
        let inherited = resolve(&decl, &[level(root, &[])], root).unwrap();
        for bad in [
            ("demand", json!(0)),
            ("demand", json!("80")),
            ("ttl_secs", json!(3_600.5)),
        ] {
            let result = settle(
                &decl,
                &inherited,
                submitted(&[(bad.0, Some(bad.1.clone()))]),
            );
            assert!(result.is_err(), "{bad:?} was accepted");
        }
    }

    #[test]
    fn typed_access_returns_the_value_object() {
        let root = Id::new_v7();
        let chain = [level(root, &[("ttl_secs", json!(7_200))])];
        let resolved = ResolvedSettings::from(resolve(&declaration(), &chain, root).unwrap());
        assert_eq!(resolved.get(&TTL).unwrap(), 7_200);
        assert_eq!(resolved.get(&DEMAND).unwrap(), 80.0);
    }

    #[test]
    fn a_duplicate_key_is_refused() {
        assert!(declaration().field(DEMAND, 10.0).is_err());
    }
}
