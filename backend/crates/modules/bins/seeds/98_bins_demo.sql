-- Demo data for the bins inventory: bins around Flensburg for TBZ and one
-- sub-organization. Fill level, sensors and tours come with 99_waste_demo.sql.

-- Released for TBZ and switched on there; its sub-organizations follow.
INSERT INTO organization_modules (organization_id, module_key, released, enabled) VALUES
  ('01980000-0000-7000-8000-000000000002', 'bins', TRUE, TRUE)
ON CONFLICT (organization_id, module_key) DO UPDATE SET released = TRUE, enabled = TRUE;

-- depth_cm is the distance from the sensor to the bottom of an empty bin.
INSERT INTO bins (id, number, latitude, longitude, geometry, volume_liters, depth_cm, organization_id, additional_informations) VALUES
  ('019e3fcb-2a5f-7001-8000-000000000001'::uuid, 'B-001', 54.79330, 9.43325, ST_SetSRID(ST_MakePoint(9.43325, 54.79330), 4326), 1100.0, 120, '01980000-0000-7000-8000-000000000002', '{"location": "Schiffbrücke, Museumshafen"}'),
  ('019e3fcb-2a5f-7001-8000-000000000002'::uuid, 'B-002', 54.78189, 9.43374, ST_SetSRID(ST_MakePoint(9.43374, 54.78189), 4326),  240.0, 100, '01980000-0000-7000-8000-000000000002', '{"location": "Südermarkt"}'),
  ('019e3fcb-2a5f-7001-8000-000000000003'::uuid, 'B-003', 54.79395, 9.43151, ST_SetSRID(ST_MakePoint(9.43151, 54.79395), 4326),  240.0, 100, '01980000-0000-7000-8000-000000000002', '{"location": "Nordertor"}'),
  ('019e3fcb-2a5f-7001-8000-000000000004'::uuid, 'B-004', 54.78512, 9.43810, ST_SetSRID(ST_MakePoint(9.43810, 54.78512), 4326), 1100.0, 120, '01980000-0000-7000-8000-000000000002', '{"location": "ZOB, Bussteig A"}'),
  ('019e3fcb-2a5f-7001-8000-000000000005'::uuid, 'B-005', 54.77280, 9.42930, ST_SetSRID(ST_MakePoint(9.42930, 54.77280), 4326),  240.0, 100, '01980000-0000-7000-8000-000000000002', '{"location": "Volkspark, Haupteingang"}'),
  ('019e3fcb-2a5f-7001-8000-000000000006'::uuid, 'B-006', 54.78329, 9.42911, ST_SetSRID(ST_MakePoint(9.42911, 54.78329), 4326), 1100.0, 120, '01980000-0000-7000-8000-000000000002', '{"location": "Museumsberg"}'),
  ('019e3fcb-2a5f-7001-8000-000000000007'::uuid, 'B-007', 54.81752, 9.48300, ST_SetSRID(ST_MakePoint(9.48300, 54.81752), 4326),  240.0, 100, '01980000-0000-7000-8000-000000000002', '{"location": "Strandbad Solitüde"}'),
  ('019e3fcb-2a5f-7001-8000-000000000008'::uuid, 'B-008', 54.77568, 9.45120, ST_SetSRID(ST_MakePoint(9.45120, 54.77568), 4326),  240.0, 100, '01980000-0000-7000-8000-000000000003', '{"location": "Campus Hochschule, Mensa"}');
