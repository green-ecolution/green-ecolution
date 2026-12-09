-- Water tanks of the vehicles from 99_demo_data.sql.
INSERT INTO vehicle_capacities (vehicle_id, kind, amount) VALUES
  ('019e3fcb-2a51-7e7e-9392-c4e6dfb61845'::uuid, 'water', 500.0),
  ('019e3fcb-2a51-75fd-818b-913a7cd9cec1'::uuid, 'water', 800.0),
  ('019e3fcb-2a51-73cf-b612-cd0ccdac6f0d'::uuid, 'water', 300.0),
  ('019e3fcb-2a51-7b0b-9875-8c51aae80c31'::uuid, 'water', 5000.0),
  ('019e3fcb-2a51-728a-8d64-5f8b86cf81ad'::uuid, 'water', 10000.0),
  ('019e3fcb-2a52-7c3c-8ef9-faf356e13d59'::uuid, 'water', 1000.0),
  ('019e3fcb-2a52-705a-9000-ccd25776cfb9'::uuid, 'water', 2000.0),
  ('019e3fcb-2a52-773f-9ece-2cc22d45b937'::uuid, 'water', 4000.0),
  ('019e3fcb-2a52-78ca-aba1-775ddd5ca945'::uuid, 'water', 50000.0),
  ('019e3fcb-2a52-7572-b3cd-5b59be3d19aa'::uuid, 'water', 100.0),
  ('019e3fcb-2a52-7547-b44d-33e5c74e10cf'::uuid, 'water', 99999.0),
  ('019e3fcb-2a52-729c-9bb6-10669401291e'::uuid, 'water', 30000.0);


INSERT INTO irrigation_clusters (id, name, watering_status, moisture_level, region_id, address, description, soil_condition, latitude, longitude, geometry, organization_id) VALUES
  ('019e3fcb-2a53-7fbf-948d-36836e4f42d1'::uuid, 'Solitüde Strand', 'just_watered', 0.85, (SELECT id FROM regions WHERE name = 'Mürwik'), 'Solitüde Strand', 'Alle Bäume am Strand', 'Ss', 54.82128536520703, 9.488152515892045, ST_SetSRID(ST_MakePoint(9.488152515892045, 54.82128536520703), 4326), '01980000-0000-7000-8000-000000000002'),
  ('019e3fcb-2a53-7619-aa57-c9b2c9a4aa29'::uuid, 'Sankt-Jürgen-Platz', 'moderate', 0.5, (SELECT id FROM regions WHERE name = 'Mürwik'), 'Ulmenstraße', 'Bäume beim Sankt-Jürgen-Platz', 'Uu', 54.78805731048199, 9.44400186680097, ST_SetSRID(ST_MakePoint(9.44400186680097, 54.78805731048199), 4326), '01980000-0000-7000-8000-000000000002'),
  ('019e3fcb-2a53-7bc9-bc1c-a51e04ef632e'::uuid, 'Flensburger Stadion', 'unknown', 0.7, (SELECT id FROM regions WHERE name = 'Mürwik'), 'Flensburger Stadion', 'Alle Bäume in der Gegend des Stadions in Mürwik', 'Uu', 54.802163, 9.446398, ST_SetSRID(ST_MakePoint(9.446398, 54.802163), 4326), '01980000-0000-7000-8000-000000000002'),
  ('019e3fcb-2a53-7493-a7a1-b194faa409d7'::uuid, 'Campus Hochschule', 'bad', 0.1, (SELECT id FROM regions WHERE name = 'Sandberg'), 'Thomas-Finke Straße', 'Gruppe ist besonders anfällig', 'Uu', 54.77576059694547, 9.450720736264868, ST_SetSRID(ST_MakePoint(9.450720736264868, 54.77576059694547), 4326), '01980000-0000-7000-8000-000000000002'),
  ('019e3fcb-2a53-713d-8cae-4a52d3fd2967'::uuid, 'Mathildenstraße', 'bad', 0.4, (SELECT id FROM regions WHERE name = 'Friesischer Berg'), 'Mathildenstraße', 'Sehr enge Straße und dadurch schlecht zu bewässern.', 'Uu', 54.78219253876479, 9.423978982828825, ST_SetSRID(ST_MakePoint(9.423978982828825, 54.78219253876479), 4326), '01980000-0000-7000-8000-000000000002'),
  ('019e3fcb-2a53-7706-a04c-50d6c926c7f8'::uuid, 'Nordstadt', 'good', 0.8, (SELECT id FROM regions WHERE name = 'Nordstadt'), 'Apenrader Straße', 'Guter Baumbestand mit großen Kronen.', 'Ss', 54.807162, 9.423138, ST_SetSRID(ST_MakePoint(9.423138, 54.807162), 4326), '01980000-0000-7000-8000-000000000002'),
  ('019e3fcb-2a53-7963-8228-705689f884b9'::uuid, 'TSB Neustadt', 'just_watered', 0.9, (SELECT id FROM regions WHERE name = 'Nordstadt'), 'Ecknerstraße', 'Kleiner Baumbestand.', 'Ss', 54.797162, 9.419620, ST_SetSRID(ST_MakePoint(9.419620, 54.797162), 4326), '01980000-0000-7000-8000-000000000002'),
  ('019e3fcb-2a53-7be5-9a56-e2260bb1c9fb'::uuid, 'Seniorenanlage Valentinerhof', 'bad', 0.15, (SELECT id FROM regions WHERE name = 'Nordstadt'), 'Auf dem Geländer der Seniorenanlage', 'Sehr viel versiegelter Boden.', 'Ss', 54.76994251235151, 9.441111747447234, ST_SetSRID(ST_MakePoint(9.441111747447234, 54.76994251235151), 4326), '01980000-0000-7000-8000-000000000002'),
  ('019e3fcb-2a53-7fc1-bc32-9c8885df5027'::uuid, 'Lautrupsbach', 'moderate', 0.45, (SELECT id FROM regions WHERE name = 'Nordstadt'), 'An der Nordstraße', 'Sehr viel versiegelter Boden.', 'Ss', 54.79265065021804, 9.454269041383837, ST_SetSRID(ST_MakePoint(9.454269041383837, 54.76671656688957), 4326), '01980000-0000-7000-8000-000000000002');


-- All seeded sensors use the GES-1000 model. sensor-4 belongs to Extern A,
-- sensor-5 and sensor-7 to Extern B (matching the clusters/trees moved below);
-- the rest stay with TBZ.
INSERT INTO sensors (id, activated_at, type, model_id, organization_id)
SELECT v.id, CURRENT_TIMESTAMP, v.type::sensor_type, (SELECT id FROM sensor_models WHERE name = 'GES-1000'), v.org_id::uuid
FROM (VALUES
    ('sensor-1', 'lorawan', '01980000-0000-7000-8000-000000000002'),
    ('sensor-2', 'lorawan', '01980000-0000-7000-8000-000000000002'),
    ('sensor-3', 'lorawan', '01980000-0000-7000-8000-000000000002'),
    ('sensor-4', 'lorawan', '01980000-0000-7000-8000-000000000003'),
    ('sensor-5', 'lorawan', '01980000-0000-7000-8000-000000000004'),
    ('sensor-6', 'lorawan', '01980000-0000-7000-8000-000000000002'),
    ('sensor-7', 'lorawan', '01980000-0000-7000-8000-000000000004'),
    ('sensor-8', 'lorawan', '01980000-0000-7000-8000-000000000002')
) AS v(id, type, org_id);

INSERT INTO sensor_lorawan (id, serial_number, dev_eui, app_eui, app_key)
VALUES
    ('sensor-1', 'GES-2024-0001', '0004A30B00AA0001', '0004A30B00AA0000', '2B7E151628AED2A6ABF7158809CF4F3C'),
    ('sensor-2', 'GES-2024-0002', '0004A30B00AA0002', '0004A30B00AA0000', 'A0B1C2D3E4F506172839405162738495'),
    ('sensor-3', 'GES-2024-0003', '0004A30B00AA0003', '0004A30B00AA0000', 'F1E2D3C4B5A697887766554433221100'),
    ('sensor-4', 'GES-2024-0004', '0004A30B00AA0004', '0004A30B00AA0000', '0123456789ABCDEFFEDCBA9876543210'),
    ('sensor-5', 'GES-2024-0005', '0004A30B00AA0005', '0004A30B00AA0000', 'CAFEBABEDEADBEEF0BADF00DBAADC0DE'),
    ('sensor-6', 'GES-2024-0006', '0004A30B00AA0006', '0004A30B00AA0000', '1A2B3C4D5E6F70819203040506070809'),
    ('sensor-7', 'GES-2024-0007', '0004A30B00AA0007', '0004A30B00AA0000', '9F8E7D6C5B4A39281706050403020100'),
    ('sensor-8', 'GES-2024-0008', '0004A30B00AA0008', '0004A30B00AA0000', '00112233445566778899AABBCCDDEEFF');

-- Cluster and status of the demo trees from 98_trees_demo.sql.
INSERT INTO irrigation_tree_states (tree_id, cluster_id, watering_status, last_watered) VALUES
  ('019e3fcb-2a60-7001-8000-000000000001'::uuid, '019e3fcb-2a53-7fbf-948d-36836e4f42d1'::uuid, 'good', NULL),
  ('019e3fcb-2a60-7002-8000-000000000002'::uuid, '019e3fcb-2a53-7fbf-948d-36836e4f42d1'::uuid, 'good', NULL),
  ('019e3fcb-2a60-7003-8000-000000000003'::uuid, '019e3fcb-2a53-7fbf-948d-36836e4f42d1'::uuid, 'unknown', NULL),
  ('019e3fcb-2a60-7004-8000-000000000004'::uuid, '019e3fcb-2a53-7fbf-948d-36836e4f42d1'::uuid, 'unknown', NULL),
  ('019e3fcb-2a60-7005-8000-000000000005'::uuid, '019e3fcb-2a53-7fbf-948d-36836e4f42d1'::uuid, 'unknown', NULL),
  ('019e3fcb-2a60-7006-8000-000000000006'::uuid, '019e3fcb-2a53-7fbf-948d-36836e4f42d1'::uuid, 'unknown', NULL),
  ('019e3fcb-2a60-7007-8000-000000000007'::uuid, '019e3fcb-2a53-7fbf-948d-36836e4f42d1'::uuid, 'unknown', NULL),
  ('019e3fcb-2a60-7008-8000-000000000008'::uuid, '019e3fcb-2a53-7fbf-948d-36836e4f42d1'::uuid, 'unknown', NULL),
  ('019e3fcb-2a60-7009-8000-000000000009'::uuid, '019e3fcb-2a53-7619-aa57-c9b2c9a4aa29'::uuid, 'moderate', NULL),
  ('019e3fcb-2a60-700a-8000-00000000000a'::uuid, '019e3fcb-2a53-7619-aa57-c9b2c9a4aa29'::uuid, 'unknown', NULL),
  ('019e3fcb-2a60-700b-8000-00000000000b'::uuid, '019e3fcb-2a53-7619-aa57-c9b2c9a4aa29'::uuid, 'unknown', NULL),
  ('019e3fcb-2a60-700c-8000-00000000000c'::uuid, '019e3fcb-2a53-7619-aa57-c9b2c9a4aa29'::uuid, 'unknown', NULL),
  ('019e3fcb-2a60-700d-8000-00000000000d'::uuid, '019e3fcb-2a53-7619-aa57-c9b2c9a4aa29'::uuid, 'unknown', NULL),
  ('019e3fcb-2a60-700e-8000-00000000000e'::uuid, '019e3fcb-2a53-7619-aa57-c9b2c9a4aa29'::uuid, 'unknown', NULL),
  ('019e3fcb-2a60-700f-8000-00000000000f'::uuid, '019e3fcb-2a53-7bc9-bc1c-a51e04ef632e'::uuid, 'unknown', NULL),
  ('019e3fcb-2a60-7010-8000-000000000010'::uuid, '019e3fcb-2a53-7bc9-bc1c-a51e04ef632e'::uuid, 'unknown', NULL),
  ('019e3fcb-2a60-7011-8000-000000000011'::uuid, '019e3fcb-2a53-7bc9-bc1c-a51e04ef632e'::uuid, 'unknown', NULL),
  ('019e3fcb-2a60-7012-8000-000000000012'::uuid, '019e3fcb-2a53-7bc9-bc1c-a51e04ef632e'::uuid, 'unknown', NULL),
  ('019e3fcb-2a60-7013-8000-000000000013'::uuid, '019e3fcb-2a53-7bc9-bc1c-a51e04ef632e'::uuid, 'unknown', NULL),
  ('019e3fcb-2a60-7014-8000-000000000014'::uuid, '019e3fcb-2a53-7493-a7a1-b194faa409d7'::uuid, 'bad', NULL),
  ('019e3fcb-2a60-7015-8000-000000000015'::uuid, '019e3fcb-2a53-7493-a7a1-b194faa409d7'::uuid, 'unknown', NULL),
  ('019e3fcb-2a60-7016-8000-000000000016'::uuid, '019e3fcb-2a53-7493-a7a1-b194faa409d7'::uuid, 'unknown', NULL),
  ('019e3fcb-2a60-7017-8000-000000000017'::uuid, '019e3fcb-2a53-7493-a7a1-b194faa409d7'::uuid, 'unknown', NULL),
  ('019e3fcb-2a60-7018-8000-000000000018'::uuid, '019e3fcb-2a53-7493-a7a1-b194faa409d7'::uuid, 'unknown', NULL),
  ('019e3fcb-2a60-7019-8000-000000000019'::uuid, '019e3fcb-2a53-7493-a7a1-b194faa409d7'::uuid, 'unknown', NULL),
  ('019e3fcb-2a60-701a-8000-00000000001a'::uuid, '019e3fcb-2a53-713d-8cae-4a52d3fd2967'::uuid, 'bad', NULL),
  ('019e3fcb-2a60-701b-8000-00000000001b'::uuid, '019e3fcb-2a53-713d-8cae-4a52d3fd2967'::uuid, 'unknown', NULL),
  ('019e3fcb-2a60-701c-8000-00000000001c'::uuid, '019e3fcb-2a53-713d-8cae-4a52d3fd2967'::uuid, 'unknown', NULL),
  ('019e3fcb-2a60-701d-8000-00000000001d'::uuid, '019e3fcb-2a53-713d-8cae-4a52d3fd2967'::uuid, 'unknown', NULL),
  ('019e3fcb-2a60-701e-8000-00000000001e'::uuid, '019e3fcb-2a53-713d-8cae-4a52d3fd2967'::uuid, 'unknown', NULL),
  ('019e3fcb-2a60-701f-8000-00000000001f'::uuid, '019e3fcb-2a53-7706-a04c-50d6c926c7f8'::uuid, 'unknown', NULL),
  ('019e3fcb-2a60-7020-8000-000000000020'::uuid, '019e3fcb-2a53-7706-a04c-50d6c926c7f8'::uuid, 'unknown', NULL),
  ('019e3fcb-2a60-7021-8000-000000000021'::uuid, '019e3fcb-2a53-7706-a04c-50d6c926c7f8'::uuid, 'unknown', NULL),
  ('019e3fcb-2a60-7022-8000-000000000022'::uuid, '019e3fcb-2a53-7706-a04c-50d6c926c7f8'::uuid, 'unknown', NULL),
  ('019e3fcb-2a60-7023-8000-000000000023'::uuid, '019e3fcb-2a53-7963-8228-705689f884b9'::uuid, 'good', NULL),
  ('019e3fcb-2a60-7024-8000-000000000024'::uuid, '019e3fcb-2a53-7963-8228-705689f884b9'::uuid, 'unknown', NULL),
  ('019e3fcb-2a60-7025-8000-000000000025'::uuid, '019e3fcb-2a53-7963-8228-705689f884b9'::uuid, 'unknown', NULL),
  ('019e3fcb-2a60-7026-8000-000000000026'::uuid, '019e3fcb-2a53-7be5-9a56-e2260bb1c9fb'::uuid, 'bad', NULL),
  ('019e3fcb-2a60-7027-8000-000000000027'::uuid, '019e3fcb-2a53-7be5-9a56-e2260bb1c9fb'::uuid, 'unknown', NULL),
  ('019e3fcb-2a60-7028-8000-000000000028'::uuid, '019e3fcb-2a53-7be5-9a56-e2260bb1c9fb'::uuid, 'unknown', NULL),
  ('019e3fcb-2a60-7029-8000-000000000029'::uuid, '019e3fcb-2a53-7be5-9a56-e2260bb1c9fb'::uuid, 'unknown', NULL),
  ('019e3fcb-2a60-702a-8000-00000000002a'::uuid, '019e3fcb-2a53-7be5-9a56-e2260bb1c9fb'::uuid, 'unknown', NULL),
  ('019e3fcb-2a60-702b-8000-00000000002b'::uuid, '019e3fcb-2a53-7fc1-bc32-9c8885df5027'::uuid, 'moderate', NULL),
  ('019e3fcb-2a60-702c-8000-00000000002c'::uuid, '019e3fcb-2a53-7fc1-bc32-9c8885df5027'::uuid, 'unknown', NULL),
  ('019e3fcb-2a60-702d-8000-00000000002d'::uuid, '019e3fcb-2a53-7fc1-bc32-9c8885df5027'::uuid, 'unknown', NULL),
  ('019e3fcb-2a60-702e-8000-00000000002e'::uuid, '019e3fcb-2a53-7fc1-bc32-9c8885df5027'::uuid, 'unknown', NULL);

-- Tree ids are generated above, so the sensors find their tree by position.
INSERT INTO sensor_attachments (sensor_id, module_key, target_kind, target_id)
SELECT s.sensor_id, 'trees', 'tree', t.id
FROM (VALUES
  ('sensor-1', 54.82124518093376, 9.485702120628517),
  ('sensor-2', 54.8215076622281, 9.487153277881877),
  ('sensor-3', 54.78780993841013, 9.444052105200551),
  ('sensor-4', 54.775679885633636, 9.451171073968197),
  ('sensor-5', 54.782630, 9.423792),
  ('sensor-6', 54.796916, 9.421332),
  ('sensor-7', 54.7697451282801, 9.439562555553788),
  ('sensor-8', 54.792472, 9.452773)
) AS s (sensor_id, latitude, longitude)
JOIN trees t ON t.latitude = s.latitude AND t.longitude = s.longitude;


INSERT INTO sensor_data (id, sensor_id, data) VALUES
  (uuidv7_from_timestamp(now()::timestamp), 'sensor-1', '{
        "device": "sensor-1",
        "temperature": 2.0,
        "humidity": 0.5,
        "battery": 3.943,
        "watermarks": [
            {"resistance": 1022, "centibar": 10, "depth": 30},
            {"resistance": 1110, "centibar": 11, "depth": 60},
            {"resistance": 944, "centibar": 8, "depth": 90}
        ]
    }'),
  (uuidv7_from_timestamp(now()::timestamp), 'sensor-1', '{
        "device": "sensor-1",
        "temperature": 2.0,
        "humidity": 0.5,
        "battery": 2.1,
        "watermarks": [
            {"resistance": 800, "centibar": 8, "depth": 30},
            {"resistance": 1000, "centibar": 7, "depth": 60},
            {"resistance": 400, "centibar": 2, "depth": 90}
        ]
    }'),
  (uuidv7_from_timestamp(now()::timestamp), 'sensor-2', '{
        "device": "sensor-2",
        "temperature": 2.0,
        "humidity": 0.5,
        "battery": 3.943,
        "watermarks": [
            {"resistance": 1020, "centibar": 90, "depth": 30},
            {"resistance": 1000, "centibar": 80, "depth": 60},
            {"resistance": 900, "centibar": 20, "depth": 90}
        ]
    }'),
  (uuidv7_from_timestamp(now()::timestamp), 'sensor-2', '{
        "device": "sensor-2",
        "temperature": 21.0,
        "humidity": 10.0,
        "battery": 3.0,
        "watermarks": [
            {"resistance": 1400, "centibar": 80, "depth": 30},
            {"resistance": 400, "centibar": 40, "depth": 60},
            {"resistance": 200, "centibar": 10, "depth": 90}
        ]
    }'),
  (uuidv7_from_timestamp(now()::timestamp), 'sensor-2', '{
        "device": "sensor-2",
        "temperature": 23.0,
        "humidity": 0.5,
        "battery": 2.5,
        "watermarks": [
            {"resistance": 300, "centibar": 20, "depth": 30},
            {"resistance": 500, "centibar": 40, "depth": 60},
            {"resistance": 600, "centibar": 50, "depth": 90}
        ]
    }'),
  (uuidv7_from_timestamp(now()::timestamp), 'sensor-2', '{
        "device": "sensor-2",
        "temperature": 10.0,
        "humidity": 4.0,
        "battery": 2.1,
        "watermarks": [
            {"resistance": 1200, "centibar": 12, "depth": 30},
            {"resistance": 1100, "centibar": 11, "depth": 60},
            {"resistance": 1000, "centibar": 10, "depth": 90}
        ]
    }'),
  (uuidv7_from_timestamp(now()::timestamp), 'sensor-3', '{
        "device": "sensor-3",
        "temperature": 4.0,
        "humidity": 1,
        "battery": 3.4,
        "watermarks": [
            {"resistance": 800, "centibar": 80, "depth": 30},
            {"resistance": 1000, "centibar": 10, "depth": 60},
            {"resistance": 1200, "centibar": 12, "depth": 90}
        ]
    }'),
  (uuidv7_from_timestamp(now()::timestamp), 'sensor-3', '{
        "device": "sensor-3",
        "temperature": 4.0,
        "humidity": 1,
        "battery": 3.4,
        "watermarks": [
            {"resistance": 200, "centibar": 20, "depth": 30},
            {"resistance": 100, "centibar": 10, "depth": 60},
            {"resistance": 230, "centibar": 20, "depth": 90}
        ]
    }'),
  (uuidv7_from_timestamp(now()::timestamp), 'sensor-4', '{
        "device": "sensor-4",
        "temperature": 2.0,
        "humidity": 0.5,
        "battery": 3.0,
        "watermarks": [
            {"resistance": 2000, "centibar": 80, "depth": 30},
            {"resistance": 2200, "centibar": 85, "depth": 60},
            {"resistance": 2500, "centibar": 90, "depth": 90}
        ]
    }'),
  (uuidv7_from_timestamp(now()::timestamp), 'sensor-4', '{
        "device": "sensor-4",
        "temperature": 2.0,
        "humidity": 10.0,
        "battery": 3.1,
        "watermarks": [
            {"resistance": 2100, "centibar": 10, "depth": 30},
            {"resistance": 2400, "centibar": 20, "depth": 60},
            {"resistance": 2600, "centibar": 30, "depth": 90}
        ]
    }'),
  (uuidv7_from_timestamp(now()::timestamp), 'sensor-4', '{
        "device": "sensor-4",
        "temperature": 3.0,
        "humidity": 2.0,
        "battery": 2.8,
        "watermarks": [
            {"resistance": 300, "centibar": 30, "depth": 30},
            {"resistance": 200, "centibar": 20, "depth": 60},
            {"resistance": 100, "centibar": 10, "depth": 90}
        ]
    }'),
  (uuidv7_from_timestamp(now()::timestamp), 'sensor-5', '{
        "device": "sensor-5",
        "temperature": 2.23,
        "humidity": 1.5,
        "battery": 3.33,
        "watermarks": [
            {"resistance": 2230, "centibar": 80, "depth": 30},
            {"resistance": 2240, "centibar": 85, "depth": 60},
            {"resistance": 2500, "centibar": 90, "depth": 90}
        ]
    }'),
  (uuidv7_from_timestamp(now()::timestamp), 'sensor-5', '{
        "device": "sensor-5",
        "temperature": 2.23,
        "humidity": 1.5,
        "battery": 3.1,
        "watermarks": [
            {"resistance": 3030, "centibar": 70, "depth": 30},
            {"resistance": 2020, "centibar": 60, "depth": 60},
            {"resistance": 1010, "centibar": 50, "depth": 90}
        ]
    }'),
  (uuidv7_from_timestamp(now()::timestamp), 'sensor-7', '{
        "device": "sensor-8",
        "temperature": 2.23,
        "humidity": 1.5,
        "battery": 3.33,
        "watermarks": [
            {"resistance": 2230, "centibar": 80, "depth": 30},
            {"resistance": 2240, "centibar": 85, "depth": 60},
            {"resistance": 2500, "centibar": 90, "depth": 90}
        ]
    }'),
  (uuidv7_from_timestamp(now()::timestamp), 'sensor-7', '{
        "device": "sensor-8",
        "temperature": 10.2,
        "humidity": 1.5,
        "battery": 2.0,
        "watermarks": [
            {"resistance": 1230, "centibar": 50, "depth": 30},
            {"resistance": 1240, "centibar": 55, "depth": 60},
            {"resistance": 1500, "centibar": 60, "depth": 90}
        ]
    }'),
  (uuidv7_from_timestamp(now()::timestamp), 'sensor-8', '{
        "device": "sensor-9",
        "temperature": 2.0,
        "humidity": 0.5,
        "battery": 3.7,
        "watermarks": [
            {"resistance": 850, "centibar": 20, "depth": 30},
            {"resistance": 600, "centibar": 30, "depth": 60},
            {"resistance": 100, "centibar": 5, "depth": 90}
        ]
    }'),
  (uuidv7_from_timestamp(now()::timestamp), 'sensor-8', '{
        "device": "sensor-9",
        "temperature": 2.0,
        "humidity": 10.0,
        "battery": 3.0,
        "watermarks": [
            {"resistance": 800, "centibar": 50, "depth": 30},
            {"resistance": 900, "centibar": 52, "depth": 60},
            {"resistance": 1000, "centibar": 55, "depth": 90}
        ]
    }');

-- sensor-6 demonstrates the data-quality section: its probes are unplugged,
-- so the Dragino gateway reports the 6553.5 sentinel on every uplink. The
-- readings above carry no normalized values and therefore never count as
-- implausible; these do. 25 uplinks at 40/80 cm fill the 50-issue cap.
WITH stamps AS (
    SELECT now()::timestamp - (n * interval '20 minutes') AS at
    FROM generate_series(0, 24) AS n
),
readings AS (
    INSERT INTO sensor_data (id, sensor_id, updated_at, data)
    SELECT uuidv7_from_timestamp(at), 'sensor-6', at, jsonb_build_object(
        'battery', 3.6,
        'temperature', 12.4,
        'soil_moisture', jsonb_build_array(
            jsonb_build_object('depth_cm', 40, 'moisture_percent', 6553.5),
            jsonb_build_object('depth_cm', 80, 'moisture_percent', 6553.5)
        )
    )
    FROM stamps
    RETURNING id
)
INSERT INTO sensor_data_ability_values
    (sensor_data_id, sensor_model_ability_id, value, plausible, quality_reason)
SELECT r.id, sma.id,
       CASE a.ability WHEN 'soil_moisture' THEN 6553.5 WHEN 'temperature' THEN 12.4 ELSE 3.6 END,
       a.ability <> 'soil_moisture',
       CASE WHEN a.ability = 'soil_moisture' THEN 'out_of_range' END
FROM readings r
CROSS JOIN sensor_model_abilities sma
JOIN sensor_abilities a ON a.id = sma.sensor_ability_id
WHERE sma.sensor_model_id = (SELECT id FROM sensor_models WHERE name = 'GES-1000');


INSERT INTO operation_plans (id, module_key, date, description, status, distance, total_demand, cancellation_note, organization_id) VALUES
  ('019e3fcb-2a5c-70b8-b5c4-fb729bd9c877'::uuid, 'irrigation', '2025-09-22', 'New watering plan for the west side of the city', 'planned', 63.0, 720.0, '', '01980000-0000-7000-8000-000000000002'),
  ('019e3fcb-2a5d-7e82-afe5-626abd96274d'::uuid, 'irrigation', '2025-08-03', 'New watering plan for the east side of the city', 'active', 63.0, 600.0, '', '01980000-0000-7000-8000-000000000002'),
  ('019e3fcb-2a5d-7c0d-bbd9-7b3d84f5c5f3'::uuid, 'irrigation', '2025-06-12', 'Very important watering plan due to no rainfall', 'finished', 63.0, 1320.0, '', '01980000-0000-7000-8000-000000000002'),
  ('019e3fcb-2a5d-7e3b-a202-44acf2ffcb71'::uuid, 'irrigation', '2025-06-10', 'New watering plan for the south side of the city', 'not_completed', 63.0, 600.0, '', '01980000-0000-7000-8000-000000000002'),
  ('019e3fcb-2a5d-7e0d-840e-fe831360cfdb'::uuid, 'irrigation', '2025-06-04', 'Canceled due to flood', 'canceled', 63.0, 600.0, 'The watering plan was cancelled due to various reasons.', '01980000-0000-7000-8000-000000000002');


INSERT INTO operation_plan_vehicles (vehicle_id, plan_id, role) VALUES
  ('019e3fcb-2a51-7e7e-9392-c4e6dfb61845'::uuid, '019e3fcb-2a5c-70b8-b5c4-fb729bd9c877'::uuid, 'transporter'),
  ('019e3fcb-2a52-7c3c-8ef9-faf356e13d59'::uuid, '019e3fcb-2a5c-70b8-b5c4-fb729bd9c877'::uuid, 'trailer'),
  ('019e3fcb-2a51-75fd-818b-913a7cd9cec1'::uuid, '019e3fcb-2a5d-7e82-afe5-626abd96274d'::uuid, 'transporter'),
  ('019e3fcb-2a51-75fd-818b-913a7cd9cec1'::uuid, '019e3fcb-2a5d-7c0d-bbd9-7b3d84f5c5f3'::uuid, 'transporter'),
  ('019e3fcb-2a51-75fd-818b-913a7cd9cec1'::uuid, '019e3fcb-2a5d-7e3b-a202-44acf2ffcb71'::uuid, 'transporter'),
  ('019e3fcb-2a51-75fd-818b-913a7cd9cec1'::uuid, '019e3fcb-2a5d-7e0d-840e-fe831360cfdb'::uuid, 'transporter');

-- tbz.routen owns the TBZ watering plans.
INSERT INTO operation_plan_users (user_id, plan_id) VALUES
  ('01980000-0000-7000-8001-000000000014', '019e3fcb-2a5c-70b8-b5c4-fb729bd9c877'::uuid),
  ('01980000-0000-7000-8001-000000000014', '019e3fcb-2a5d-7e82-afe5-626abd96274d'::uuid),
  ('01980000-0000-7000-8001-000000000014', '019e3fcb-2a5d-7c0d-bbd9-7b3d84f5c5f3'::uuid),
  ('01980000-0000-7000-8001-000000000014', '019e3fcb-2a5d-7e3b-a202-44acf2ffcb71'::uuid),
  ('01980000-0000-7000-8001-000000000014', '019e3fcb-2a5d-7e0d-840e-fe831360cfdb'::uuid);


INSERT INTO operation_plan_stops (stop_id, plan_id, completed, amount) VALUES
  ('019e3fcb-2a53-7fbf-948d-36836e4f42d1'::uuid, '019e3fcb-2a5c-70b8-b5c4-fb729bd9c877'::uuid, FALSE, NULL),
  ('019e3fcb-2a53-7619-aa57-c9b2c9a4aa29'::uuid, '019e3fcb-2a5c-70b8-b5c4-fb729bd9c877'::uuid, FALSE, NULL),
  ('019e3fcb-2a53-7bc9-bc1c-a51e04ef632e'::uuid, '019e3fcb-2a5d-7e82-afe5-626abd96274d'::uuid, FALSE, NULL),
  ('019e3fcb-2a53-7fbf-948d-36836e4f42d1'::uuid, '019e3fcb-2a5d-7c0d-bbd9-7b3d84f5c5f3'::uuid, TRUE, 100.0),
  ('019e3fcb-2a53-7619-aa57-c9b2c9a4aa29'::uuid, '019e3fcb-2a5d-7c0d-bbd9-7b3d84f5c5f3'::uuid, TRUE, 720.0),
  ('019e3fcb-2a53-7bc9-bc1c-a51e04ef632e'::uuid, '019e3fcb-2a5d-7c0d-bbd9-7b3d84f5c5f3'::uuid, TRUE, 40.0),
  ('019e3fcb-2a53-7bc9-bc1c-a51e04ef632e'::uuid, '019e3fcb-2a5d-7e3b-a202-44acf2ffcb71'::uuid, FALSE, NULL),
  ('019e3fcb-2a53-7bc9-bc1c-a51e04ef632e'::uuid, '019e3fcb-2a5d-7e0d-840e-fe831360cfdb'::uuid, FALSE, NULL);


-- Safety net: rebuild geometry from lat/lng columns in case a future row is added
-- with the wrong ST_MakePoint argument order (PostGIS expects lng, lat).
UPDATE irrigation_clusters
   SET geometry = ST_SetSRID(ST_MakePoint(longitude, latitude), 4326)
 WHERE longitude IS NOT NULL AND latitude IS NOT NULL;



-- Move a few plan-free demo clusters to the external sub-orgs their trees
-- belong to (98_trees_demo.sql), so resource scoping is demonstrable. The matching sensors are
-- already assigned to these orgs in the sensors INSERT above.
--   Extern A (…0003): Campus Hochschule (sensor-4)
--   Extern B (…0004): Mathildenstraße (sensor-5), Seniorenanlage (sensor-7)
UPDATE irrigation_clusters SET organization_id = '01980000-0000-7000-8000-000000000003'
 WHERE id = '019e3fcb-2a53-7493-a7a1-b194faa409d7';
UPDATE irrigation_clusters SET organization_id = '01980000-0000-7000-8000-000000000004'
 WHERE id IN ('019e3fcb-2a53-713d-8cae-4a52d3fd2967', '019e3fcb-2a53-7be5-9a56-e2260bb1c9fb');


-- Prepared sensors (GES-1000) to exercise the activate flow during demos.

INSERT INTO sensors (id, type, model_id, organization_id)
SELECT v.id, v.type::sensor_type, (SELECT id FROM sensor_models WHERE name = 'GES-1000'), '01980000-0000-7000-8000-000000000002'
FROM (VALUES
    ('sensor-prepared-1', 'lorawan'),
    ('sensor-prepared-2', 'lorawan')
) AS v(id, type);

INSERT INTO sensor_lorawan (id, serial_number, dev_eui, app_eui, app_key)
VALUES
    ('sensor-prepared-1', 'GES-2026-0001', '0004A30B00AB0001', '0004A30B00AB0000', 'AAB1C2D3E4F506172839405162738401'),
    ('sensor-prepared-2', 'GES-2026-0002', '0004A30B00AB0002', '0004A30B00AB0000', 'BBC2D3E4F50617283940516273840102');


-- Cluster outlines are maintained by the application whenever trees change;
-- rows written here bypass it, so derive them once from the final positions.
-- Same shape as TreeClusterWriter::refresh_boundary (10 m margin).
UPDATE irrigation_clusters tc
   SET boundary = (
       SELECT ST_Buffer(ST_ConvexHull(ST_Collect(t.geometry))::geography, 10)::geometry
         FROM irrigation_tree_states s
         JOIN trees t ON t.id = s.tree_id
        WHERE s.cluster_id = tc.id
          AND t.geometry IS NOT NULL
   );
