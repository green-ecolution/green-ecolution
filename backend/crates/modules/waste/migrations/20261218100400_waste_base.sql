CREATE TABLE waste_bin_states (
    bin_id           UUID PRIMARY KEY REFERENCES bins (id) ON DELETE CASCADE,
    fill_fraction    DOUBLE PRECISION CHECK (fill_fraction BETWEEN 0 AND 1),
    fill_measured_at TIMESTAMPTZ,
    last_emptied_at  TIMESTAMPTZ,
    CHECK ((fill_fraction IS NULL) = (fill_measured_at IS NULL))
);

INSERT INTO sensor_abilities (id, ability, unit)
VALUES (uuidv7_from_timestamp(CURRENT_TIMESTAMP::timestamp), 'distance', 'centimeter');

INSERT INTO sensor_models (id, name, description)
VALUES (uuidv7_from_timestamp(CURRENT_TIMESTAMP::timestamp), 'GE Distance (simuliert)',
        'Simulated ultrasonic level sensor: distance from the lid to the fill surface in cm, plus battery voltage.');

INSERT INTO sensor_model_abilities (id, sensor_model_id, sensor_ability_id, depth_cm)
SELECT uuidv7_from_timestamp(CURRENT_TIMESTAMP::timestamp), m.id, a.id, 0
FROM sensor_models m
JOIN sensor_abilities a ON a.ability IN ('distance', 'battery')
WHERE m.name = 'GE Distance (simuliert)';
