CREATE TABLE bins (
    id                      UUID PRIMARY KEY,
    organization_id         UUID NOT NULL REFERENCES organizations (id) ON DELETE RESTRICT,
    number                  TEXT NOT NULL,
    latitude                DOUBLE PRECISION NOT NULL,
    longitude               DOUBLE PRECISION NOT NULL,
    geometry                GEOMETRY(Point, 4326) NOT NULL,
    volume_liters           DOUBLE PRECISION NOT NULL CHECK (volume_liters > 0),
    depth_cm                INTEGER NOT NULL CHECK (depth_cm BETWEEN 1 AND 1000),
    provider                TEXT,
    additional_informations JSONB,
    updated_at              TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE UNIQUE INDEX bins_number_per_org ON bins (organization_id, number);
CREATE INDEX bins_organization_id_idx ON bins (organization_id);
CREATE INDEX bins_geometry ON bins USING GIST (geometry);

CREATE TRIGGER update_bins_updated_at
BEFORE UPDATE ON bins
FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
