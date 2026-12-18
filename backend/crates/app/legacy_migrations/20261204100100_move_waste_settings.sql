-- The one write into a core table: the module's own values move into the
-- store the core keeps for module settings, under the module's key.
INSERT INTO module_settings (organization_id, module_key, key, value, updated_at)
SELECT organization_id, 'waste', 'full_threshold', to_jsonb(full_threshold_percent::bigint), updated_at
FROM waste_settings
WHERE full_threshold_percent IS NOT NULL;

UPDATE organization_settings_history
SET module_key = 'waste'
WHERE setting_key = 'full_threshold';

DROP TABLE waste_settings;
