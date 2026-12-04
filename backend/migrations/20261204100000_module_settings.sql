-- Settings a module declares. No row means the organization inherits.
CREATE TABLE module_settings (
    organization_id UUID NOT NULL REFERENCES organizations (id) ON DELETE CASCADE,
    module_key      TEXT NOT NULL,
    key             TEXT NOT NULL,
    value           JSONB NOT NULL,
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (organization_id, module_key, key)
);

CREATE TRIGGER update_module_settings_updated_at
BEFORE UPDATE ON module_settings
FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

ALTER TABLE organization_settings_history ADD COLUMN module_key TEXT;

COMMENT ON COLUMN organization_settings_history.module_key IS
  'NULL for the core settings; keys repeat across modules.';

DROP INDEX organization_settings_history_latest_idx;
CREATE INDEX organization_settings_history_latest_idx
    ON organization_settings_history (organization_id, module_key, setting_key, changed_at DESC, id DESC);

-- irrigation_settings lives in the core history, so its move does too.
INSERT INTO module_settings (organization_id, module_key, key, value, updated_at)
SELECT organization_id, 'irrigation', 'water_demand', to_jsonb(water_demand_liters), updated_at
FROM irrigation_settings
WHERE water_demand_liters IS NOT NULL;

INSERT INTO module_settings (organization_id, module_key, key, value, updated_at)
SELECT organization_id, 'irrigation', 'just_watered_ttl_secs', to_jsonb(just_watered_ttl_secs), updated_at
FROM irrigation_settings
WHERE just_watered_ttl_secs IS NOT NULL;

UPDATE organization_settings_history
SET module_key = 'irrigation'
WHERE setting_key = 'water_demand';

UPDATE organization_settings_history
SET module_key = 'irrigation', setting_key = 'just_watered_ttl_secs'
WHERE setting_key = 'just_watered_ttl';

DROP TABLE irrigation_settings;
