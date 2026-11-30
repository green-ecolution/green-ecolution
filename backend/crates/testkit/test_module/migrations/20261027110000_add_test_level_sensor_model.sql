INSERT INTO sensor_abilities (id, ability, unit)
VALUES (uuidv7_from_timestamp(CURRENT_TIMESTAMP::timestamp), 'test_level', 'centimeter');

INSERT INTO sensor_models (id, name, description)
VALUES (uuidv7_from_timestamp(CURRENT_TIMESTAMP::timestamp), 'Test-Level', 'Level sensor of the test module');

INSERT INTO sensor_model_abilities (id, sensor_model_id, sensor_ability_id, depth_cm)
SELECT uuidv7_from_timestamp(CURRENT_TIMESTAMP::timestamp), m.id, a.id, 0
FROM sensor_models m
JOIN sensor_abilities a ON a.ability = 'test_level'
WHERE m.name = 'Test-Level';
