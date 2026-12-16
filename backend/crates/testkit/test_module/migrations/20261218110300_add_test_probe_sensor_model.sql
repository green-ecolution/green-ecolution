INSERT INTO sensor_models (id, name, description)
VALUES (uuidv7_from_timestamp(CURRENT_TIMESTAMP::timestamp), 'Test-Probe', 'Two-depth level probe of the test module');

INSERT INTO sensor_model_abilities (id, sensor_model_id, sensor_ability_id, depth_cm)
SELECT uuidv7_from_timestamp(CURRENT_TIMESTAMP::timestamp), m.id, a.id, d.depth
FROM sensor_models m
JOIN sensor_abilities a ON a.ability = 'test_level'
CROSS JOIN (VALUES (40), (80)) AS d(depth)
WHERE m.name = 'Test-Probe';
