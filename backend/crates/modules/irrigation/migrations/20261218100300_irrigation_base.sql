-- The KA5 soil texture classes, then the three pure sands.
CREATE TYPE irrigation_soil_condition AS ENUM (
    'Ss', 'Sl2', 'Sl3', 'Sl4', 'Slu', 'St2', 'St3', 'Su2', 'Su3', 'Su4',
    'Ls2', 'Ls3', 'Ls4', 'Lt2', 'Lt3', 'Lts', 'Lu',
    'Uu', 'Uls', 'Us', 'Ut2', 'Ut3', 'Ut4',
    'Tt', 'Tl', 'Tu2', 'Tu3', 'Tu4', 'Ts2', 'Ts3', 'Ts4',
    'fS', 'mS', 'gS',
    'unknown'
);
CREATE TYPE irrigation_watering_status AS ENUM ('good', 'moderate', 'bad', 'unknown', 'just_watered');

CREATE TABLE irrigation_clusters (
    id                      UUID PRIMARY KEY,
    organization_id         UUID NOT NULL REFERENCES organizations (id) ON DELETE RESTRICT,
    region_id               UUID REFERENCES regions (id),
    name                    TEXT NOT NULL,
    address                 TEXT NOT NULL,
    description             TEXT NOT NULL,
    moisture_level          DOUBLE PRECISION NOT NULL,
    soil_condition          irrigation_soil_condition NOT NULL DEFAULT 'unknown',
    watering_status         irrigation_watering_status NOT NULL DEFAULT 'unknown',
    last_watered            TIMESTAMP,
    archived                BOOLEAN NOT NULL DEFAULT FALSE,
    latitude                DOUBLE PRECISION,
    longitude               DOUBLE PRECISION,
    geometry                GEOMETRY(Point, 4326),
    -- Outline around the cluster's trees, stored because deriving it per map
    -- request is too slow; refreshed whenever the trees or their positions change.
    boundary                GEOMETRY(Polygon, 4326),
    provider                TEXT,
    additional_informations JSONB,
    updated_at              TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX irrigation_clusters_organization_id_idx ON irrigation_clusters (organization_id);
CREATE INDEX idx_irrigation_clusters_region_id ON irrigation_clusters (region_id) WHERE region_id IS NOT NULL;
CREATE INDEX idx_irrigation_clusters_watering_status ON irrigation_clusters (watering_status);
CREATE INDEX idx_irrigation_clusters_provider ON irrigation_clusters (provider);

CREATE TRIGGER update_irrigation_clusters_updated_at
BEFORE UPDATE ON irrigation_clusters
FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

-- A tree without a row is in no cluster and its status is unknown.
CREATE TABLE irrigation_tree_states (
    tree_id         UUID PRIMARY KEY REFERENCES trees (id) ON DELETE CASCADE,
    cluster_id      UUID REFERENCES irrigation_clusters (id) ON DELETE SET NULL,
    watering_status irrigation_watering_status NOT NULL DEFAULT 'unknown',
    last_watered    TIMESTAMP
);

CREATE INDEX idx_irrigation_tree_states_cluster_id ON irrigation_tree_states (cluster_id) WHERE cluster_id IS NOT NULL;
CREATE INDEX idx_irrigation_tree_states_watering_status ON irrigation_tree_states (watering_status);

INSERT INTO sensor_abilities (id, ability, unit) VALUES
    (uuidv7_from_timestamp(CURRENT_TIMESTAMP::timestamp), 'soil_tension',  'centibar'),
    (uuidv7_from_timestamp(CURRENT_TIMESTAMP::timestamp), 'soil_moisture', 'percent');

INSERT INTO sensor_models (id, name, description) VALUES
    (uuidv7_from_timestamp(CURRENT_TIMESTAMP::timestamp), 'EcoDrizzler',
     '3x Watermark (soil_tension @ 30/60/90 cm) + 1x SMT-100 (soil_moisture/temperature/humidity @ 15 cm). With on-board GPS.'),
    (uuidv7_from_timestamp(CURRENT_TIMESTAMP::timestamp), 'GES-1000',
     'Dragino RS485-LB gateway with 2x capacitive probes (soil_moisture/temperature @ 40/80 cm) + battery voltage. No GPS.');

INSERT INTO sensor_model_abilities (id, sensor_model_id, sensor_ability_id, depth_cm)
SELECT uuidv7_from_timestamp(CURRENT_TIMESTAMP::timestamp), m.id, a.id, v.depth_cm
FROM (VALUES
    ('EcoDrizzler', 'soil_tension',  30),
    ('EcoDrizzler', 'soil_tension',  60),
    ('EcoDrizzler', 'soil_tension',  90),
    ('EcoDrizzler', 'soil_moisture', 15),
    ('EcoDrizzler', 'temperature',   15),
    ('EcoDrizzler', 'humidity',      15),
    ('GES-1000',    'soil_moisture', 40),
    ('GES-1000',    'soil_moisture', 80),
    ('GES-1000',    'temperature',   40),
    ('GES-1000',    'temperature',   80),
    ('GES-1000',    'battery',        0)
) AS v (model, ability, depth_cm)
JOIN sensor_models m ON m.name = v.model
JOIN sensor_abilities a ON a.ability = v.ability;
