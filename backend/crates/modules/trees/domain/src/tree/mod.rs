//! The `Tree` aggregate: a street or park tree as inventory master data.
//!
//! Invariants:
//! - The owning organization changes only through `transfer_to`.
//! - Watering state and cluster membership are not part of the inventory; task
//!   modules own them.

mod error;
mod marker;
mod repository;
mod snapshot;
mod sort;
mod view;

use domain::{
    Id,
    authorization::Visibility,
    events::DomainEvent,
    organization::Organization,
    shared::{
        coordinates::Coordinate,
        geo::BoundingBox,
        provenance::{Provenance, ProviderId},
    },
};

pub use error::TreeError;
pub use marker::TreeMarker;
pub use repository::{TreeReader, TreeSearchPage, TreeWriter};
#[doc(hidden)]
pub use snapshot::TreeSnapshot;
pub use sort::{TreeSort, TreeSortField};
pub use view::{TreeView, TreeViewWithDistance};

use crate::{
    events::TreeRelocated,
    planting_year::PlantingYear,
    values::{Species, TreeNumber},
};

#[derive(Debug, Clone, PartialEq)]
pub struct Tree {
    pub id: Id<Tree>,
    pub planting_year: PlantingYear,
    pub species: Species,
    pub tree_number: TreeNumber,
    pub coordinate: Coordinate,
    pub description: Option<String>,
    organization_id: Id<Organization>,
    provenance: Provenance,
}

/// Input for creating a new [`Tree`].
#[derive(Debug, Clone)]
pub struct TreeDraft {
    pub planting_year: PlantingYear,
    pub species: Species,
    pub tree_number: TreeNumber,
    pub coordinate: Coordinate,
    pub description: Option<String>,
    pub provenance: Provenance,
    pub organization_id: Id<Organization>,
}

/// Filter inputs for tree list queries.
#[derive(Debug, Default, Clone)]
pub struct TreeSearchQuery {
    pub planting_years: Vec<PlantingYear>,
    pub ids: Vec<Id<Tree>>,
    pub has_sensor: Option<bool>,
    pub provider: Option<ProviderId>,
    pub bbox: Option<BoundingBox>,
    /// Case-insensitive text filter on tree number or species.
    pub q: Option<String>,
    /// Result order. Defaults to tree number ascending.
    pub sort: TreeSort,
    /// Narrows the result to one owning organization. Independent of
    /// `visible`: the caller asks for a single org, `visible` decides whether
    /// they are allowed to see it at all.
    pub organization_id: Option<Id<Organization>>,
    /// Which organizations may see the result. Callers must set this per
    /// request; defaults to unrestricted for internal consumers.
    pub visible: Visibility,
}

impl Tree {
    #[doc(hidden)]
    pub fn reconstitute(snap: TreeSnapshot) -> Self {
        Self {
            id: Id::new(snap.id),
            planting_year: PlantingYear::reconstitute(snap.planting_year as u32),
            species: Species::reconstitute(snap.species),
            tree_number: TreeNumber::reconstitute(snap.tree_number),
            coordinate: Coordinate::new(snap.latitude, snap.longitude)
                .expect("DB coordinate values must be valid"),
            description: snap.description,
            provenance: Provenance::reconstitute(snap.provider, snap.additional_info),
            organization_id: Id::new(snap.organization_id),
        }
    }

    pub fn organization_id(&self) -> Id<Organization> {
        self.organization_id
    }

    pub fn provenance(&self) -> &Provenance {
        &self.provenance
    }

    /// Replaces all freely editable fields. Only a coordinate change emits an
    /// event; the other fields have no subscribers.
    pub fn replace_details(
        &mut self,
        species: Species,
        tree_number: TreeNumber,
        planting_year: PlantingYear,
        coordinate: Coordinate,
        description: Option<String>,
        provenance: Provenance,
    ) -> Vec<DomainEvent> {
        let mut events = Vec::new();
        if self.coordinate != coordinate {
            events.push(TreeRelocated { tree_id: self.id }.into_domain());
        }
        self.species = species;
        self.tree_number = tree_number;
        self.planting_year = planting_year;
        self.coordinate = coordinate;
        self.description = description;
        self.provenance = provenance;
        events
    }

    pub fn transfer_to(&mut self, target: Id<Organization>) {
        self.organization_id = target;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixed_tree() -> Tree {
        Tree {
            id: Id::new_v7(),
            planting_year: PlantingYear::new(2020).unwrap(),
            species: Species::new("Quercus robur").unwrap(),
            tree_number: TreeNumber::new("FL-001").unwrap(),
            coordinate: Coordinate::new(54.7937, 9.4469).unwrap(),
            description: None,
            provenance: Provenance::default(),
            organization_id: Id::new_v7(),
        }
    }

    #[test]
    fn relocating_emits_tree_relocated() {
        let mut t = fixed_tree();
        let new_coord = Coordinate::new(54.5, 9.5).unwrap();
        let events = t.replace_details(
            t.species.clone(),
            t.tree_number.clone(),
            t.planting_year,
            new_coord,
            None,
            Provenance::default(),
        );
        assert_eq!(t.coordinate, new_coord);
        assert_eq!(events.len(), 1);
        assert_eq!(
            TreeRelocated::from_domain(&events[0]),
            Some(&TreeRelocated { tree_id: t.id })
        );
    }

    #[test]
    fn replace_details_with_same_coordinate_emits_no_event() {
        let mut t = fixed_tree();
        let same_coord = t.coordinate;
        let events = t.replace_details(
            Species::new("Different species").unwrap(),
            t.tree_number.clone(),
            t.planting_year,
            same_coord,
            Some("new desc".into()),
            Provenance::default(),
        );
        assert_eq!(t.coordinate, same_coord);
        assert!(events.is_empty(), "non-coordinate fields don't emit events");
    }

    #[test]
    fn transfer_to_changes_only_the_organization() {
        let mut t = fixed_tree();
        let before = t.clone();
        let target: Id<Organization> = Id::new_v7();
        t.transfer_to(target);
        assert_eq!(t.organization_id(), target);
        assert_eq!(t.species, before.species);
        assert_eq!(t.coordinate, before.coordinate);
    }

    #[test]
    fn reconstitute_keeps_the_stored_values() {
        let id = uuid::Uuid::now_v7();
        let org = uuid::Uuid::now_v7();
        let t = Tree::reconstitute(TreeSnapshot {
            id,
            planting_year: 2019,
            species: "Tilia".into(),
            tree_number: "T-9".into(),
            latitude: 54.7,
            longitude: 9.4,
            description: Some("note".into()),
            provider: None,
            additional_info: None,
            organization_id: org,
        });
        assert_eq!(t.id.value(), id);
        assert_eq!(t.planting_year.year(), 2019);
        assert_eq!(t.organization_id().value(), org);
    }

    #[test]
    fn not_yet_planted_has_its_own_error() {
        assert_eq!(
            TreeError::NotYetPlanted.to_string(),
            "tree is not planted yet"
        );
    }
}
