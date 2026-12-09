domain::newtype_nonempty! {
    /// Botanical or common species name, 1-255 characters after trimming.
    Species, "trees.tree.species", 1, 255
}

domain::newtype_nonempty! {
    /// Municipality-assigned tree identifier (e.g. `"FL-001"`), 1-64 characters.
    TreeNumber, "trees.tree.number", 1, 64
}

#[cfg(test)]
mod tests {
    use claims::{assert_err, assert_ok};
    use domain::shared::error::ValidationError;

    use super::*;
    use crate::planting_year::PlantingYear;

    #[test]
    fn species_rejects_empty() {
        assert_err!(Species::new(""));
    }

    #[test]
    fn species_accepts_valid() {
        assert_ok!(Species::new("Tilia cordata"));
    }

    #[test]
    fn tree_number_rejects_empty() {
        assert_err!(TreeNumber::new(""));
    }

    #[test]
    fn tree_number_accepts_valid() {
        assert_ok!(TreeNumber::new("FL-A-12"));
    }

    #[test]
    fn field_labels_carry_the_module_namespace() {
        let species = match Species::new("").unwrap_err() {
            ValidationError::EmptyString { field } => field,
            other => panic!("unexpected {other:?}"),
        };
        let number = match TreeNumber::new("").unwrap_err() {
            ValidationError::EmptyString { field } => field,
            other => panic!("unexpected {other:?}"),
        };
        let year = match PlantingYear::new(25).unwrap_err() {
            ValidationError::OutOfRange { field, .. } => field,
            other => panic!("unexpected {other:?}"),
        };
        assert_eq!(species, "trees.tree.species");
        assert_eq!(number, "trees.tree.number");
        assert_eq!(year, "trees.tree.planting_year");
    }
}
