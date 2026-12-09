use std::collections::HashMap;

use domain::{Id, RepositoryError};
use irrigation_domain::tree_state::{TreeState, TreeStateReader};
use trees_domain::tree::Tree;

/// One state per id, in the order of `ids`; a tree irrigation never touched
/// gets an empty one.
pub async fn states_of(
    reader: &dyn TreeStateReader,
    ids: &[Id<Tree>],
) -> Result<Vec<TreeState>, RepositoryError> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let mut stored: HashMap<Id<Tree>, TreeState> = reader
        .by_ids(ids)
        .await?
        .into_iter()
        .map(|s| (s.tree_id, s))
        .collect();
    Ok(ids
        .iter()
        .map(|id| stored.remove(id).unwrap_or_else(|| TreeState::empty(*id)))
        .collect())
}

pub async fn state_of(
    reader: &dyn TreeStateReader,
    id: Id<Tree>,
) -> Result<TreeState, RepositoryError> {
    Ok(states_of(reader, &[id])
        .await?
        .pop()
        .unwrap_or_else(|| TreeState::empty(id)))
}
