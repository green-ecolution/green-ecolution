-- Trees become the inventory module `trees`. The table already exists (the
-- core created it); the sensors the core keeps on trees and the release state
-- move over from `irrigation`. The watering columns stay until irrigation
-- takes them into its own table.
UPDATE sensor_attachments SET module_key = 'trees'
WHERE module_key = 'irrigation' AND target_kind = 'tree';

-- Every organization that had irrigation gets trees in the same state, so no
-- tenant loses or gains access to its trees.
INSERT INTO organization_modules (organization_id, module_key, released, enabled)
SELECT organization_id, 'trees', released, enabled
FROM organization_modules
WHERE module_key = 'irrigation'
ON CONFLICT DO NOTHING;
