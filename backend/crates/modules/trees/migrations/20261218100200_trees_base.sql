CREATE TABLE trees (
    id                      UUID PRIMARY KEY,
    organization_id         UUID NOT NULL REFERENCES organizations (id) ON DELETE RESTRICT,
    number                  TEXT NOT NULL,
    species                 TEXT NOT NULL,
    planting_year           INTEGER NOT NULL,
    description             TEXT,
    latitude                DOUBLE PRECISION NOT NULL,
    longitude               DOUBLE PRECISION NOT NULL,
    geometry                GEOMETRY(Point, 4326),
    provider                TEXT,
    additional_informations JSONB,
    updated_at              TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX trees_organization_id_idx ON trees (organization_id);
CREATE INDEX idx_trees_provider ON trees (provider);
CREATE INDEX idx_trees_geometry ON trees USING GIST (geometry);
-- The radius queries compare as geography, which the geometry index cannot serve.
CREATE INDEX idx_trees_geography ON trees USING GIST ((geometry::geography));
-- The tree list's default order; the expressions must stay identical to
-- TREE_SORT_COLUMNS in pg_tree.rs.
CREATE INDEX idx_trees_number_sort ON trees (
    substring(number from '^\D*'),
    (NULLIF(substring(number from '\d+'), '')::numeric),
    id
);
-- Free-text search uses ILIKE '%term%', which only a trigram index can serve.
CREATE INDEX idx_trees_number_trgm ON trees USING GIN (number gin_trgm_ops);
CREATE INDEX idx_trees_species_trgm ON trees USING GIN (species gin_trgm_ops);

CREATE TRIGGER update_trees_updated_at
BEFORE UPDATE ON trees
FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

-- The id a plugin knows a tree by.
CREATE TABLE trees_plugin_refs (
    plugin_id   UUID NOT NULL REFERENCES plugins (id) ON DELETE CASCADE,
    external_id TEXT NOT NULL,
    tree_id     UUID NOT NULL REFERENCES trees (id) ON DELETE CASCADE,
    PRIMARY KEY (plugin_id, external_id),
    UNIQUE (plugin_id, tree_id)
);
