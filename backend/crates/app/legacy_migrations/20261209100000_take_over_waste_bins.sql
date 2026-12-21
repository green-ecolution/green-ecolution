-- Bins become the inventory module `bins`. Where waste's table exists, the
-- table, the object references the core keeps for them and the release state
-- move over from `waste`; its fill columns stay until waste takes them into
-- its own table. A build without waste creates the table as it ends up after
-- the move.
DO $$
BEGIN
    IF to_regclass('waste_bins') IS NOT NULL THEN
        ALTER TABLE waste_bins RENAME TO bins;
        ALTER INDEX waste_bins_pkey RENAME TO bins_pkey;
        ALTER INDEX waste_bins_number_per_org RENAME TO bins_number_per_org;
        ALTER INDEX waste_bins_geometry RENAME TO bins_geometry;
        ALTER INDEX waste_bins_organization_id_idx RENAME TO bins_organization_id_idx;
        ALTER TABLE bins RENAME CONSTRAINT waste_bins_organization_id_fkey TO bins_organization_id_fkey;
        ALTER TABLE bins RENAME CONSTRAINT waste_bins_volume_liters_check TO bins_volume_liters_check;
        ALTER TABLE bins RENAME CONSTRAINT waste_bins_depth_cm_check TO bins_depth_cm_check;
        ALTER TRIGGER update_waste_bins_updated_at ON bins RENAME TO update_bins_updated_at;

        UPDATE sensor_attachments SET module_key = 'bins'
        WHERE module_key = 'waste' AND target_kind = 'bin';

        UPDATE comments SET target_module = 'bins'
        WHERE subject_type = 'target' AND target_module = 'waste' AND target_kind = 'bin';

        -- Every organization that had waste gets bins in the same state, so no
        -- tenant loses or gains access to its bins.
        INSERT INTO organization_modules (organization_id, module_key, released, enabled)
        SELECT organization_id, 'bins', released, enabled
        FROM organization_modules
        WHERE module_key = 'waste'
        ON CONFLICT DO NOTHING;
    ELSE
        CREATE TABLE bins (
            id                      UUID CONSTRAINT bins_pkey PRIMARY KEY,
            number                  TEXT NOT NULL,
            latitude                DOUBLE PRECISION NOT NULL,
            longitude               DOUBLE PRECISION NOT NULL,
            geometry                GEOMETRY(Point, 4326) NOT NULL,
            volume_liters           DOUBLE PRECISION NOT NULL
                CONSTRAINT bins_volume_liters_check CHECK (volume_liters > 0),
            depth_cm                INTEGER NOT NULL
                CONSTRAINT bins_depth_cm_check CHECK (depth_cm BETWEEN 1 AND 1000),
            organization_id         UUID NOT NULL
                CONSTRAINT bins_organization_id_fkey REFERENCES organizations (id) ON DELETE RESTRICT,
            provider                TEXT,
            additional_informations JSONB,
            updated_at              TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
        );

        CREATE UNIQUE INDEX bins_number_per_org ON bins (organization_id, number);
        CREATE INDEX bins_geometry ON bins USING GIST (geometry);
        CREATE INDEX bins_organization_id_idx ON bins (organization_id);

        CREATE TRIGGER update_bins_updated_at
        BEFORE UPDATE ON bins
        FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
    END IF;
END $$;
