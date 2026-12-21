CREATE EXTENSION IF NOT EXISTS postgis;
CREATE EXTENSION IF NOT EXISTS pgcrypto;
CREATE EXTENSION IF NOT EXISTS pg_trgm;

CREATE OR REPLACE FUNCTION update_updated_at_column()
RETURNS trigger
LANGUAGE plpgsql
AS $$
BEGIN
    NEW.updated_at = NOW();
    RETURN NEW;
END;
$$;

CREATE OR REPLACE FUNCTION uuidv7_from_timestamp(ts timestamp)
RETURNS uuid
LANGUAGE plpgsql
AS $$
DECLARE
    unix_ts_ms bigint;
    bytes      bytea;
BEGIN
    unix_ts_ms := (extract(epoch from ts) * 1000)::bigint;
    bytes      := gen_random_bytes(16);

    bytes := set_byte(bytes, 0, ((unix_ts_ms >> 40) & 255)::int);
    bytes := set_byte(bytes, 1, ((unix_ts_ms >> 32) & 255)::int);
    bytes := set_byte(bytes, 2, ((unix_ts_ms >> 24) & 255)::int);
    bytes := set_byte(bytes, 3, ((unix_ts_ms >> 16) & 255)::int);
    bytes := set_byte(bytes, 4, ((unix_ts_ms >>  8) & 255)::int);
    bytes := set_byte(bytes, 5, ( unix_ts_ms        & 255)::int);

    -- Version 7 in the high nibble of byte 6.
    bytes := set_byte(bytes, 6, (get_byte(bytes, 6) & 15)  | 112);
    -- Variant 10 in the top two bits of byte 8.
    bytes := set_byte(bytes, 8, (get_byte(bytes, 8) & 63)  | 128);

    RETURN encode(bytes, 'hex')::uuid;
END;
$$;

-- NULL for an id that is no UUID v7.
CREATE OR REPLACE FUNCTION uuidv7_timestamp(u uuid)
RETURNS timestamp
LANGUAGE plpgsql
IMMUTABLE
AS $$
DECLARE
    bytes      bytea;
    unix_ts_ms bigint;
BEGIN
    bytes := decode(replace(u::text, '-', ''), 'hex');
    IF (get_byte(bytes, 6) >> 4) <> 7 THEN
        RETURN NULL;
    END IF;

    unix_ts_ms :=
        (get_byte(bytes, 0)::bigint << 40) |
        (get_byte(bytes, 1)::bigint << 32) |
        (get_byte(bytes, 2)::bigint << 24) |
        (get_byte(bytes, 3)::bigint << 16) |
        (get_byte(bytes, 4)::bigint <<  8) |
         get_byte(bytes, 5)::bigint;

    RETURN to_timestamp(unix_ts_ms / 1000.0) AT TIME ZONE 'UTC';
END;
$$;

CREATE TYPE driving_license AS ENUM ('B', 'BE', 'C', 'CE');
CREATE TYPE operation_plan_status AS ENUM ('planned', 'active', 'canceled', 'finished', 'not_completed');
CREATE TYPE sensor_type AS ENUM ('lorawan');
CREATE TYPE user_status AS ENUM ('available', 'absent');
CREATE TYPE vehicle_availability AS ENUM ('available', 'not_available');
CREATE TYPE vehicle_type AS ENUM ('transporter', 'trailer');

CREATE TABLE organizations (
    id                UUID PRIMARY KEY,
    parent_id         UUID REFERENCES organizations (id) ON DELETE RESTRICT,
    name              TEXT NOT NULL,
    street            TEXT,
    postal_code       TEXT,
    city              TEXT,
    contact_person_id UUID,
    updated_at        TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    UNIQUE (parent_id, name),
    CONSTRAINT organizations_address_complete
        CHECK (num_nulls(street, postal_code, city) IN (0, 3))
);

-- The unique constraint lets NULL parents repeat; this one keeps a single root.
CREATE UNIQUE INDEX organizations_single_root ON organizations ((TRUE)) WHERE parent_id IS NULL;
CREATE INDEX organizations_contact_person_id_idx ON organizations (contact_person_id);

CREATE TRIGGER update_organizations_updated_at
BEFORE UPDATE ON organizations
FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

CREATE TABLE user_profiles (
    id               UUID PRIMARY KEY,
    organization_id  UUID NOT NULL REFERENCES organizations (id) ON DELETE RESTRICT,
    employee_id      TEXT,
    phone_number     TEXT,
    avatar_url       TEXT,
    status           user_status NOT NULL DEFAULT 'available',
    driving_licenses driving_license[] NOT NULL DEFAULT '{}',
    plan_selectable  BOOLEAN NOT NULL DEFAULT TRUE,
    created_at       TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at       TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TRIGGER update_user_profiles_updated_at
BEFORE UPDATE ON user_profiles
FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

ALTER TABLE organizations
    ADD CONSTRAINT organizations_contact_person_id_fkey
    FOREIGN KEY (contact_person_id) REFERENCES user_profiles (id) ON DELETE SET NULL;

-- NULL means the organization inherits the value.
CREATE TABLE organization_settings (
    organization_id           UUID PRIMARY KEY REFERENCES organizations (id) ON DELETE CASCADE,
    sensor_offline_after_secs BIGINT,
    defect_streak             INTEGER,
    map_center_lat            DOUBLE PRECISION,
    map_center_lng            DOUBLE PRECISION,
    map_bbox_sw_lat           DOUBLE PRECISION,
    map_bbox_sw_lng           DOUBLE PRECISION,
    map_bbox_ne_lat           DOUBLE PRECISION,
    map_bbox_ne_lng           DOUBLE PRECISION,
    map_min_zoom              SMALLINT,
    map_max_zoom              SMALLINT,
    updated_at                TIMESTAMPTZ NOT NULL DEFAULT now(),
    -- A map may stay without limits; with them it has a box, a zoom range and a centre.
    CONSTRAINT organization_settings_map_centre_and_optional_bounds CHECK (
        num_nonnulls(map_center_lat, map_center_lng) IN (0, 2)
        AND num_nonnulls(map_bbox_sw_lat, map_bbox_sw_lng, map_bbox_ne_lat,
                         map_bbox_ne_lng, map_min_zoom, map_max_zoom) IN (0, 6)
        AND (map_bbox_sw_lat IS NULL OR map_center_lat IS NOT NULL)
        AND (map_min_zoom IS NULL OR map_min_zoom BETWEEN 0 AND 24)
        AND (map_max_zoom IS NULL OR map_max_zoom BETWEEN 0 AND 24)
        AND (map_min_zoom IS NULL OR map_min_zoom <= map_max_zoom)
    )
);

CREATE TRIGGER update_organization_settings_updated_at
BEFORE UPDATE ON organization_settings
FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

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

CREATE TABLE organization_settings_history (
    id              UUID PRIMARY KEY,
    organization_id UUID NOT NULL REFERENCES organizations (id) ON DELETE CASCADE,
    module_key      TEXT,
    setting_key     TEXT NOT NULL,
    previous_value  JSONB,
    new_value       JSONB,
    changed_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    -- A deleted account must not take the record of its changes with it.
    changed_by      UUID REFERENCES user_profiles (id) ON DELETE SET NULL
);

COMMENT ON COLUMN organization_settings_history.module_key IS 'NULL for the core settings; keys repeat across modules.';
COMMENT ON COLUMN organization_settings_history.previous_value IS 'NULL means the value was inherited before.';
COMMENT ON COLUMN organization_settings_history.new_value IS 'NULL means the value went back to being inherited.';

CREATE INDEX organization_settings_history_latest_idx
    ON organization_settings_history (organization_id, module_key, setting_key, changed_at DESC, id DESC);

-- Only the root and the tenants hold rows; a tenant without one has the module locked.
CREATE TABLE organization_modules (
    organization_id UUID NOT NULL REFERENCES organizations (id) ON DELETE CASCADE,
    module_key      TEXT NOT NULL CHECK (module_key ~ '^[a-z][a-z0-9_]{0,31}$'),
    released        BOOLEAN NOT NULL,
    enabled         BOOLEAN NOT NULL,
    PRIMARY KEY (organization_id, module_key)
);

-- Without an organization a role is a template.
CREATE TABLE roles (
    id              UUID PRIMARY KEY,
    organization_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    template_key    TEXT,
    name            TEXT NOT NULL,
    description     TEXT,
    permissions     TEXT[] NOT NULL,
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    UNIQUE NULLS NOT DISTINCT (organization_id, name)
);

COMMENT ON COLUMN roles.template_key IS 'Delivered template this role comes from, kept when its permissions change; NULL once renamed or described anew, or if hand-made.';

CREATE TRIGGER update_roles_updated_at
BEFORE UPDATE ON roles
FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

CREATE TABLE role_assignments (
    user_id UUID NOT NULL REFERENCES user_profiles (id) ON DELETE CASCADE,
    role_id UUID NOT NULL REFERENCES roles (id) ON DELETE CASCADE,
    PRIMARY KEY (user_id, role_id)
);

CREATE TABLE regions (
    id         UUID PRIMARY KEY,
    name       VARCHAR(255) NOT NULL,
    geometry   GEOMETRY(MultiPolygon, 4326),
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX idx_regions_geometry ON regions USING GIST (geometry);

CREATE TRIGGER update_region_updated_at
BEFORE UPDATE ON regions
FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

CREATE TABLE vehicles (
    id                      UUID PRIMARY KEY,
    organization_id         UUID NOT NULL REFERENCES organizations (id) ON DELETE RESTRICT,
    number_plate            TEXT NOT NULL CONSTRAINT unique_number_plate UNIQUE,
    model                   TEXT NOT NULL,
    description             TEXT NOT NULL,
    type                    vehicle_type NOT NULL DEFAULT 'transporter',
    availability            vehicle_availability NOT NULL DEFAULT 'available',
    driving_license         driving_license NOT NULL DEFAULT 'B',
    width                   DOUBLE PRECISION NOT NULL DEFAULT 0,
    height                  DOUBLE PRECISION NOT NULL DEFAULT 0,
    length                  DOUBLE PRECISION NOT NULL DEFAULT 0,
    weight                  DOUBLE PRECISION NOT NULL DEFAULT 0,
    provider                TEXT,
    additional_informations JSONB,
    archived_at             TIMESTAMP,
    updated_at              TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX vehicles_organization_id_idx ON vehicles (organization_id);
CREATE INDEX idx_vehicles_type ON vehicles (type);
CREATE INDEX idx_vehicles_provider ON vehicles (provider);
CREATE INDEX idx_vehicles_archived_at ON vehicles (archived_at);

CREATE TRIGGER update_vehicles_updated_at
BEFORE UPDATE ON vehicles
FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

CREATE TABLE vehicle_capacities (
    vehicle_id UUID NOT NULL REFERENCES vehicles (id) ON DELETE CASCADE,
    kind       TEXT NOT NULL,
    amount     DOUBLE PRECISION NOT NULL CHECK (amount >= 0),
    PRIMARY KEY (vehicle_id, kind)
);

CREATE TABLE depots (
    id              UUID CONSTRAINT depots_new_pkey PRIMARY KEY,
    organization_id UUID NOT NULL REFERENCES organizations (id) ON DELETE RESTRICT,
    name            TEXT NOT NULL,
    is_default      BOOLEAN NOT NULL DEFAULT FALSE,
    latitude        DOUBLE PRECISION NOT NULL,
    longitude       DOUBLE PRECISION NOT NULL,
    geometry        GEOMETRY(Point, 4326) NOT NULL,
    replenishes     TEXT[] NOT NULL DEFAULT '{}',
    updated_at      TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX depots_organization_id_idx ON depots (organization_id);
-- One default depot per organization, any number of others.
CREATE UNIQUE INDEX depots_single_default_per_org ON depots (organization_id) WHERE is_default;

CREATE TRIGGER update_depots_updated_at
BEFORE UPDATE ON depots
FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

CREATE TABLE sensor_abilities (
    id      UUID PRIMARY KEY,
    ability TEXT NOT NULL UNIQUE,
    unit    TEXT NOT NULL
);

CREATE TABLE sensor_models (
    id          UUID PRIMARY KEY,
    name        TEXT NOT NULL UNIQUE,
    description TEXT,
    updated_at  TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TRIGGER update_sensor_models_updated_at
BEFORE UPDATE ON sensor_models
FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

-- depth_cm is 0 for what a device measures as a whole, such as its battery.
CREATE TABLE sensor_model_abilities (
    id                UUID PRIMARY KEY,
    sensor_model_id   UUID NOT NULL REFERENCES sensor_models (id) ON DELETE CASCADE,
    sensor_ability_id UUID NOT NULL REFERENCES sensor_abilities (id),
    depth_cm          INTEGER NOT NULL,
    CONSTRAINT sensor_model_abilities_unique UNIQUE (sensor_model_id, sensor_ability_id, depth_cm)
);

CREATE TABLE sensors (
    id                      VARCHAR PRIMARY KEY,
    organization_id         UUID NOT NULL REFERENCES organizations (id) ON DELETE RESTRICT,
    model_id                UUID NOT NULL REFERENCES sensor_models (id),
    type                    sensor_type NOT NULL,
    activated_at            TIMESTAMP,
    provider                TEXT,
    additional_informations JSONB,
    created_at              TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at              TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX sensors_organization_id_idx ON sensors (organization_id);
CREATE INDEX idx_sensors_provider ON sensors (provider);

CREATE TRIGGER update_sensors_updated_at
BEFORE UPDATE ON sensors
FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

CREATE TABLE sensor_lorawan (
    id            TEXT PRIMARY KEY REFERENCES sensors (id) ON DELETE CASCADE,
    serial_number TEXT NOT NULL,
    dev_eui       VARCHAR(16) NOT NULL,
    app_eui       VARCHAR(16) NOT NULL,
    app_key       VARCHAR(32) NOT NULL,
    at_pin        TEXT,
    ota_pin       TEXT,
    config        JSONB
);

-- The target lies in a module's table, which the core cannot reference.
CREATE TABLE sensor_attachments (
    sensor_id   VARCHAR PRIMARY KEY REFERENCES sensors (id) ON DELETE CASCADE,
    module_key  TEXT NOT NULL CHECK (module_key ~ '^[a-z][a-z0-9_]{0,31}$'),
    target_kind TEXT NOT NULL CHECK (target_kind ~ '^[a-z][a-z0-9_]{0,31}$'),
    target_id   UUID NOT NULL,
    CONSTRAINT sensor_attachments_target_unique UNIQUE (module_key, target_kind, target_id)
);

CREATE TABLE sensor_data (
    id         UUID PRIMARY KEY,
    sensor_id  VARCHAR NOT NULL REFERENCES sensors (id) ON DELETE CASCADE,
    data       JSONB NOT NULL,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- Latest reading per sensor; ids are UUID v7 and sort by time.
CREATE INDEX idx_sensor_data_sensor_id_desc ON sensor_data (sensor_id, id DESC);
CREATE INDEX idx_sensor_data_sensor_updated ON sensor_data (sensor_id, updated_at);

CREATE TRIGGER update_sensor_data_updated_at
BEFORE UPDATE ON sensor_data
FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

CREATE TABLE sensor_data_ability_values (
    sensor_data_id          UUID NOT NULL REFERENCES sensor_data (id) ON DELETE CASCADE,
    sensor_model_ability_id UUID NOT NULL REFERENCES sensor_model_abilities (id),
    value                   NUMERIC NOT NULL,
    plausible               BOOLEAN NOT NULL DEFAULT TRUE,
    quality_reason          TEXT,
    PRIMARY KEY (sensor_data_id, sensor_model_ability_id)
);

-- The data-quality aggregates only ever look for flagged rows.
CREATE INDEX idx_sdav_implausible ON sensor_data_ability_values (sensor_data_id) WHERE NOT plausible;

-- The timestamp is a watermark: readings flagged after it raise the warning again.
CREATE TABLE sensor_quality_acknowledgements (
    sensor_id       VARCHAR PRIMARY KEY REFERENCES sensors (id) ON DELETE CASCADE,
    acknowledged_at TIMESTAMP NOT NULL,
    acknowledged_by UUID NOT NULL,
    note            TEXT
);

CREATE TABLE operation_plans (
    id                        UUID PRIMARY KEY,
    organization_id           UUID NOT NULL REFERENCES organizations (id) ON DELETE RESTRICT,
    module_key                TEXT NOT NULL CHECK (module_key ~ '^[a-z][a-z0-9_]{0,31}$'),
    date                      DATE NOT NULL,
    status                    operation_plan_status NOT NULL DEFAULT 'planned',
    description               TEXT NOT NULL,
    cancellation_note         TEXT NOT NULL DEFAULT '',
    total_demand              DOUBLE PRECISION,
    -- FALSE: only the trailer carries the load, the transporter drives empty.
    transporter_capacity_used BOOLEAN NOT NULL DEFAULT TRUE,
    start_point_name          TEXT,
    route_geometry            GEOMETRY(LineString, 4326),
    distance                  DOUBLE PRECISION,
    duration                  DOUBLE PRECISION NOT NULL DEFAULT 0,
    refill_count              INTEGER NOT NULL DEFAULT 0,
    provider                  TEXT,
    additional_informations   JSONB,
    updated_at                TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX operation_plans_organization_id_idx ON operation_plans (organization_id);
CREATE INDEX operation_plans_module_key_idx ON operation_plans (module_key);
CREATE INDEX idx_operation_plans_date ON operation_plans (date DESC);
CREATE INDEX idx_operation_plans_provider ON operation_plans (provider);

CREATE TRIGGER update_operation_plans_updated_at
BEFORE UPDATE ON operation_plans
FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

CREATE TABLE operation_plan_users (
    user_id UUID NOT NULL,
    plan_id UUID NOT NULL REFERENCES operation_plans (id) ON DELETE CASCADE,
    PRIMARY KEY (user_id, plan_id)
);

CREATE INDEX idx_operation_plan_users_plan_id ON operation_plan_users (plan_id);

CREATE TABLE operation_plan_vehicles (
    vehicle_id UUID NOT NULL REFERENCES vehicles (id) ON DELETE CASCADE,
    plan_id    UUID NOT NULL REFERENCES operation_plans (id) ON DELETE CASCADE,
    role       vehicle_type NOT NULL,
    PRIMARY KEY (vehicle_id, plan_id),
    CONSTRAINT operation_plan_vehicles_plan_role_unique UNIQUE (plan_id, role)
);

-- Stops point into module tables the core cannot reference; modules remove
-- them through the plan service instead of a cascade.
CREATE TABLE operation_plan_stops (
    stop_id   UUID NOT NULL,
    plan_id   UUID NOT NULL REFERENCES operation_plans (id) ON DELETE CASCADE,
    completed BOOLEAN NOT NULL DEFAULT FALSE,
    amount    DOUBLE PRECISION,
    PRIMARY KEY (stop_id, plan_id)
);

CREATE INDEX idx_operation_plan_stops_plan_id ON operation_plan_stops (plan_id);

-- The driving order of a plan's route. Depots and stations are copied, not
-- referenced: changing a depot must not rewrite the history of existing plans.
CREATE TABLE operation_plan_itinerary (
    plan_id   UUID NOT NULL REFERENCES operation_plans (id) ON DELETE CASCADE,
    position  INTEGER NOT NULL,
    kind      TEXT NOT NULL CHECK (kind IN ('depot', 'stop', 'station')),
    stop_id   UUID,
    name      TEXT,
    latitude  DOUBLE PRECISION,
    longitude DOUBLE PRECISION,
    geometry  GEOMETRY(Point, 4326),
    PRIMARY KEY (plan_id, position),
    CONSTRAINT operation_plan_itinerary_stop_fkey
        FOREIGN KEY (stop_id, plan_id) REFERENCES operation_plan_stops (stop_id, plan_id) ON DELETE CASCADE,
    CONSTRAINT operation_plan_itinerary_shape_check CHECK (
        (kind = 'stop' AND stop_id IS NOT NULL
            AND name IS NULL AND latitude IS NULL AND longitude IS NULL AND geometry IS NULL)
        OR (kind <> 'stop' AND stop_id IS NULL
            AND name IS NOT NULL AND latitude IS NOT NULL AND longitude IS NOT NULL AND geometry IS NOT NULL)
    )
);

-- The subject is polymorphic, so no foreign key cascades: whoever deletes the
-- subject removes its comments.
CREATE TABLE comments (
    id            UUID PRIMARY KEY,
    subject_type  TEXT NOT NULL,
    target_module TEXT,
    target_kind   TEXT,
    subject_id    UUID NOT NULL,
    author_id     UUID NOT NULL,
    body          TEXT NOT NULL,
    edited_at     TIMESTAMP,
    CONSTRAINT comments_subject_shape CHECK (
        (subject_type = 'plan' AND target_module IS NULL AND target_kind IS NULL)
        OR (subject_type = 'target' AND target_module IS NOT NULL AND target_kind IS NOT NULL)
    )
);

CREATE INDEX comments_subject_idx
    ON comments (subject_type, target_module, target_kind, subject_id, id DESC);

CREATE TABLE plugins (
    id                   UUID PRIMARY KEY,
    organization_id      UUID NOT NULL REFERENCES organizations (id) ON DELETE RESTRICT,
    slug                 TEXT NOT NULL UNIQUE,
    name                 TEXT NOT NULL,
    description          TEXT,
    frontend_mode        TEXT NOT NULL DEFAULT 'none' CHECK (frontend_mode IN ('none', 'external', 'proxied')),
    frontend_target      TEXT,
    permissions          TEXT[] NOT NULL DEFAULT '{}',
    required_permissions TEXT[] NOT NULL DEFAULT '{}',
    device_capabilities  TEXT[] NOT NULL DEFAULT '{}',
    enabled              BOOLEAN NOT NULL DEFAULT FALSE,
    key_hash             TEXT,
    last_seen_at         TIMESTAMPTZ,
    updated_at           TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT plugins_frontend_target_present
        CHECK ((frontend_mode = 'none') = (frontend_target IS NULL)),
    CONSTRAINT plugins_device_capabilities_known
        CHECK (device_capabilities <@ ARRAY['camera', 'bluetooth'])
);

CREATE TRIGGER update_plugins_updated_at
BEFORE UPDATE ON plugins
FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

-- Of tickets and sessions only the SHA-256 is stored. Expired rows go whenever
-- the plugin gets a new one, so no cleanup job is needed.
CREATE TABLE plugin_view_tickets (
    token_hash        TEXT PRIMARY KEY,
    plugin_id         UUID NOT NULL REFERENCES plugins (id) ON DELETE CASCADE,
    user_id           UUID NOT NULL,
    user_display_name TEXT NOT NULL,
    expires_at        TIMESTAMPTZ NOT NULL,
    redeemed_at       TIMESTAMPTZ
);

CREATE INDEX plugin_view_tickets_plugin_expiry ON plugin_view_tickets (plugin_id, expires_at);

CREATE TABLE plugin_proxy_sessions (
    token_hash        TEXT PRIMARY KEY,
    plugin_id         UUID NOT NULL REFERENCES plugins (id) ON DELETE CASCADE,
    user_id           UUID NOT NULL,
    user_display_name TEXT NOT NULL,
    expires_at        TIMESTAMPTZ NOT NULL,
    created_at        TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX plugin_proxy_sessions_plugin_expires ON plugin_proxy_sessions (plugin_id, expires_at);

INSERT INTO organizations (id, parent_id, name)
VALUES ('01980000-0000-7000-8000-000000000001', NULL, 'Green Ecolution');

INSERT INTO sensor_abilities (id, ability, unit) VALUES
    (uuidv7_from_timestamp(CURRENT_TIMESTAMP::timestamp), 'temperature', 'celsius'),
    (uuidv7_from_timestamp(CURRENT_TIMESTAMP::timestamp), 'humidity',    'percent'),
    (uuidv7_from_timestamp(CURRENT_TIMESTAMP::timestamp), 'battery',     'volt');
