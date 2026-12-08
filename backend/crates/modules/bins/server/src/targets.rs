//! Bins as targets the core can point at.

use std::{collections::HashMap, sync::Arc};

use bins_domain::{
    BIN_KIND,
    bin::{Bin, BinReader},
    bin_target, is_bin,
};
use domain::{
    Id, RepositoryError,
    organization::Organization,
    shared::coordinates::Coordinate,
    target::{TargetCatalog, TargetError, TargetKindSpec, TargetPurpose, TargetRef},
};

use crate::resources;

const KINDS: [TargetKindSpec; 1] = [TargetKindSpec {
    kind: BIN_KIND,
    accepts_sensors: true,
    commentable: true,
    resource: resources::WASTE_BIN,
}];

pub struct BinTargets {
    bins: Arc<dyn BinReader>,
}

impl BinTargets {
    pub fn new(bins: Arc<dyn BinReader>) -> Self {
        Self { bins }
    }

    async fn bins_of(&self, targets: &[TargetRef]) -> Result<Vec<Bin>, RepositoryError> {
        let ids: Vec<Id<Bin>> = targets
            .iter()
            .filter(|t| is_bin(t))
            .map(|t| Id::new(t.id))
            .collect();
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        self.bins.by_ids(&ids).await
    }
}

#[async_trait::async_trait]
impl TargetCatalog for BinTargets {
    fn kinds(&self) -> &'static [TargetKindSpec] {
        &KINDS
    }

    async fn admit(
        &self,
        target: &TargetRef,
        _purpose: TargetPurpose,
    ) -> Result<Id<Organization>, TargetError> {
        if !is_bin(target) {
            return Err(TargetError::NotFound);
        }
        match self.bins.by_id(Id::new(target.id)).await {
            Ok(bin) => Ok(bin.organization_id()),
            Err(RepositoryError::NotFound) => Err(TargetError::NotFound),
            Err(e) => Err(TargetError::Repository(e)),
        }
    }

    async fn locate(
        &self,
        targets: &[TargetRef],
    ) -> Result<HashMap<TargetRef, Coordinate>, RepositoryError> {
        Ok(self
            .bins_of(targets)
            .await?
            .into_iter()
            .map(|bin| (bin_target(bin.id), bin.coordinate))
            .collect())
    }

    async fn label(
        &self,
        targets: &[TargetRef],
    ) -> Result<HashMap<TargetRef, String>, RepositoryError> {
        Ok(self
            .bins_of(targets)
            .await?
            .into_iter()
            .map(|bin| (bin_target(bin.id), bin.number.as_str().to_owned()))
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use bins_domain::bin::{BinSnapshot, BinView};
    use uuid::Uuid;

    fn bin(number: &str) -> Bin {
        Bin::reconstitute(BinSnapshot {
            id: Uuid::now_v7(),
            number: number.into(),
            latitude: 54.79,
            longitude: 9.44,
            volume_liters: 1100.0,
            depth_cm: 120,
            organization_id: Uuid::now_v7(),
            provider: None,
            additional_informations: None,
        })
        .unwrap()
    }

    struct Bins(Vec<Bin>);

    #[async_trait]
    impl BinReader for Bins {
        async fn by_id(&self, id: Id<Bin>) -> Result<Bin, RepositoryError> {
            self.0
                .iter()
                .find(|b| b.id == id)
                .cloned()
                .ok_or(RepositoryError::NotFound)
        }
        async fn by_ids(&self, ids: &[Id<Bin>]) -> Result<Vec<Bin>, RepositoryError> {
            Ok(self
                .0
                .iter()
                .filter(|b| ids.contains(&b.id))
                .cloned()
                .collect())
        }
        async fn view_by_id(&self, _: Id<Bin>) -> Result<BinView, RepositoryError> {
            unimplemented!()
        }
    }

    fn catalog(bins: Vec<Bin>) -> BinTargets {
        BinTargets::new(Arc::new(Bins(bins)))
    }

    #[tokio::test]
    async fn admit_returns_the_organization_of_the_bin() {
        let b = bin("AB-1");
        let org = b.organization_id();
        let id = b.id;
        let got = catalog(vec![b])
            .admit(&bin_target(id), TargetPurpose::Sensor)
            .await
            .unwrap();
        assert_eq!(got, org);
    }

    #[tokio::test]
    async fn admit_rejects_an_unknown_bin() {
        let err = catalog(vec![])
            .admit(&bin_target(Id::new_v7()), TargetPurpose::Sensor)
            .await
            .unwrap_err();
        assert!(matches!(err, TargetError::NotFound));
    }

    #[tokio::test]
    async fn admit_rejects_a_bin_under_another_module_key() {
        let b = bin("AB-1");
        let foreign = TargetRef::new("waste", BIN_KIND, b.id.value()).unwrap();
        let err = catalog(vec![b])
            .admit(&foreign, TargetPurpose::Sensor)
            .await
            .unwrap_err();
        assert!(matches!(err, TargetError::NotFound));
    }

    #[tokio::test]
    async fn label_is_the_bin_number_and_locate_its_coordinate() {
        let b = bin("AB-1");
        let target = bin_target(b.id);
        let c = catalog(vec![b]);
        let labels = c.label(std::slice::from_ref(&target)).await.unwrap();
        assert_eq!(labels[&target], "AB-1");
        assert_eq!(
            c.locate(std::slice::from_ref(&target)).await.unwrap().len(),
            1
        );
    }

    #[test]
    fn bins_take_sensors_and_comments() {
        let spec = KINDS.iter().find(|k| k.kind == BIN_KIND).unwrap();
        assert!(spec.allows(TargetPurpose::Sensor) && spec.allows(TargetPurpose::Comment));
    }

    #[test]
    fn bin_target_uses_the_bins_keys() {
        let id = Uuid::now_v7();
        let target = bin_target(Id::new(id));
        assert_eq!(target.module.as_str(), "bins");
        assert_eq!(target.kind.as_str(), "bin");
        assert_eq!(target.id, id);
    }
}
