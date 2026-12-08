-- Bins become the inventory module `bins`: the table, the object references
-- the core keeps for them and the release state move over from `waste`. The
-- fill columns stay until waste takes them into its own table.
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

-- Every organization that had waste gets bins in the same state, so no tenant
-- loses or gains access to its bins.
INSERT INTO organization_modules (organization_id, module_key, released, enabled)
SELECT organization_id, 'bins', released, enabled
FROM organization_modules
WHERE module_key = 'waste'
ON CONFLICT DO NOTHING;
