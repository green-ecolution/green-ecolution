//! The `Bin` aggregate: a container as inventory master data.
//!
//! Invariants:
//! - The owning organization changes only through `transfer_to`.
//! - Fill level and emptying are not part of the inventory; task modules own them.

mod repository;
mod snapshot;
mod view;

use domain::{
    Id,
    organization::Organization,
    shared::{coordinates::Coordinate, error::ValidationError, provenance::Provenance},
};

pub use repository::{BinReader, BinWriter};
#[doc(hidden)]
pub use snapshot::BinSnapshot;
pub use view::BinView;

use crate::values::{BinDepth, BinNumber, BinVolume};

#[derive(Debug, Clone)]
pub struct Bin {
    pub id: Id<Bin>,
    pub number: BinNumber,
    pub coordinate: Coordinate,
    pub volume: BinVolume,
    pub depth: BinDepth,
    organization_id: Id<Organization>,
    provenance: Provenance,
}

#[derive(Debug, Clone)]
pub struct BinDraft {
    pub number: BinNumber,
    pub coordinate: Coordinate,
    pub volume: BinVolume,
    pub depth: BinDepth,
    pub organization_id: Id<Organization>,
    pub provenance: Provenance,
}

#[derive(Debug, Clone)]
pub struct BinUpdate {
    pub number: BinNumber,
    pub coordinate: Coordinate,
    pub volume: BinVolume,
    pub depth: BinDepth,
}

#[derive(Debug, Clone, Default)]
pub struct BinSearchQuery {
    pub number: Option<String>,
    pub organization_id: Option<Id<Organization>>,
}

impl Bin {
    #[doc(hidden)]
    pub fn reconstitute(snap: BinSnapshot) -> Result<Self, ValidationError> {
        Ok(Self {
            id: Id::new(snap.id),
            number: BinNumber::new(snap.number)?,
            coordinate: Coordinate::new(snap.latitude, snap.longitude)?,
            volume: BinVolume::new(snap.volume_liters)?,
            depth: BinDepth::new(i64::from(snap.depth_cm))?,
            organization_id: Id::new(snap.organization_id),
            provenance: Provenance::reconstitute(snap.provider, snap.additional_informations),
        })
    }

    pub fn organization_id(&self) -> Id<Organization> {
        self.organization_id
    }

    pub fn provenance(&self) -> &Provenance {
        &self.provenance
    }

    pub fn relocate(&mut self, coordinate: Coordinate) {
        self.coordinate = coordinate;
    }

    pub fn replace_details(&mut self, update: BinUpdate) {
        self.number = update.number;
        self.coordinate = update.coordinate;
        self.volume = update.volume;
        self.depth = update.depth;
    }

    pub fn transfer_to(&mut self, organization: Id<Organization>) {
        self.organization_id = organization;
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;

    fn bin() -> Bin {
        Bin::reconstitute(BinSnapshot {
            id: Uuid::now_v7(),
            number: "B-1".into(),
            latitude: 54.79,
            longitude: 9.44,
            volume_liters: 1100.0,
            depth_cm: 100,
            organization_id: Uuid::now_v7(),
            provider: None,
            additional_informations: None,
        })
        .unwrap()
    }

    #[test]
    fn replace_details_keeps_organization() {
        let mut bin = bin();
        let org = bin.organization_id();
        let update = BinUpdate {
            number: BinNumber::new("B-2").unwrap(),
            coordinate: Coordinate::new(54.5, 9.5).unwrap(),
            volume: BinVolume::new(240.0).unwrap(),
            depth: BinDepth::new(90).unwrap(),
        };
        bin.replace_details(update.clone());

        assert_eq!(bin.number, update.number);
        assert_eq!(bin.coordinate, update.coordinate);
        assert_eq!(bin.volume, update.volume);
        assert_eq!(bin.depth, update.depth);
        assert_eq!(bin.organization_id(), org);
    }

    #[test]
    fn relocate_moves_the_coordinate_only() {
        let mut bin = bin();
        let before = bin.clone();
        let target = Coordinate::new(54.5, 9.5).unwrap();

        bin.relocate(target);

        assert_eq!(bin.coordinate, target);
        assert_ne!(before.coordinate, target);
        assert_eq!(bin.number, before.number);
        assert_eq!(bin.volume, before.volume);
        assert_eq!(bin.depth, before.depth);
        assert_eq!(bin.organization_id(), before.organization_id());
    }

    #[test]
    fn transfer_moves_the_organization_only() {
        let mut bin = bin();
        let before = bin.clone();
        let target = Id::<Organization>::new(Uuid::now_v7());

        bin.transfer_to(target);

        assert_eq!(bin.organization_id(), target);
        assert_ne!(before.organization_id(), target);
        assert_eq!(bin.id, before.id);
        assert_eq!(bin.number, before.number);
        assert_eq!(bin.coordinate, before.coordinate);
        assert_eq!(bin.volume, before.volume);
        assert_eq!(bin.depth, before.depth);
    }
}
