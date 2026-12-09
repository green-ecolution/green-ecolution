use domain::shared::sort::SortDirection;

/// The sortable columns of the tree list. `as_sql_key` is the literal the
/// repository's `ORDER BY` compares against; the set is closed, so no
/// caller-supplied text reaches SQL.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TreeSortField {
    #[default]
    Number,
    Species,
    PlantingYear,
}

impl TreeSortField {
    pub fn as_sql_key(self) -> &'static str {
        match self {
            Self::Number => "number",
            Self::Species => "species",
            Self::PlantingYear => "planting_year",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TreeSort {
    pub field: TreeSortField,
    pub direction: SortDirection,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sql_keys_are_exactly_the_contracted_set() {
        let keys: Vec<&str> = [
            TreeSortField::Number,
            TreeSortField::Species,
            TreeSortField::PlantingYear,
        ]
        .into_iter()
        .map(TreeSortField::as_sql_key)
        .collect();

        assert_eq!(keys, vec!["number", "species", "planting_year"]);
    }

    #[test]
    fn defaults_to_number_ascending() {
        let sort = TreeSort::default();
        assert_eq!(sort.field, TreeSortField::Number);
        assert_eq!(sort.direction, SortDirection::Ascending);
    }
}
