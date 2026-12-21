-- Cluster membership, watering status and last watering of a tree are
-- irrigation's, the tree itself belongs to the inventory `trees`. A tree
-- without any of the three gets no row and reads as `unknown`, clusterless.
CREATE TABLE irrigation_tree_states (
    tree_id         UUID PRIMARY KEY REFERENCES trees (id) ON DELETE CASCADE,
    cluster_id      UUID REFERENCES tree_clusters (id) ON DELETE SET NULL,
    watering_status watering_status NOT NULL DEFAULT 'unknown',
    last_watered    TIMESTAMP
);

CREATE INDEX idx_irrigation_tree_states_cluster_id
    ON irrigation_tree_states (cluster_id) WHERE cluster_id IS NOT NULL;

INSERT INTO irrigation_tree_states (tree_id, cluster_id, watering_status, last_watered)
SELECT id, tree_cluster_id, watering_status, last_watered
FROM trees
WHERE tree_cluster_id IS NOT NULL OR watering_status <> 'unknown' OR last_watered IS NOT NULL;

DROP INDEX idx_trees_cluster_id;
DROP INDEX idx_trees_watering_status;

ALTER TABLE trees
    DROP CONSTRAINT trees_tree_cluster_id_fkey,
    DROP COLUMN tree_cluster_id,
    DROP COLUMN watering_status,
    DROP COLUMN last_watered;
