INSERT INTO vehicles (id, number_plate, description, type, availability, driving_license, model, width, height, length, weight, organization_id) VALUES
  ('019e3fcb-2a51-7e7e-9392-c4e6dfb61845'::uuid, 'FL-GE-101', 'Kleintransporter für Stadtgebiete', 'transporter', 'available', 'B', 'VW Transporter T6.1', 1.90, 1.99, 5.30, 2.0, '01980000-0000-7000-8000-000000000002'),
  ('019e3fcb-2a51-75fd-818b-913a7cd9cec1'::uuid, 'FL-GE-201', 'Transporter für mittlere Einsätze', 'transporter', 'available', 'B', 'Ford Transit Custom', 2.06, 2.52, 5.53, 2.3, '01980000-0000-7000-8000-000000000002'),
  ('019e3fcb-2a51-73cf-b612-cd0ccdac6f0d'::uuid, 'FL-GE-301', 'Pritschenwagen für Anhängerbetrieb', 'transporter', 'available', 'BE', 'MAN TGE 3.180 Pritsche', 2.04, 2.35, 5.99, 3.5, '01980000-0000-7000-8000-000000000002'),
  ('019e3fcb-2a51-7b0b-9875-8c51aae80c31'::uuid, 'FL-GE-401', 'Mittlerer Tankwagen', 'transporter', 'available', 'C', 'Mercedes Atego 1218', 2.30, 3.20, 7.50, 12.0, '01980000-0000-7000-8000-000000000002'),
  ('019e3fcb-2a51-728a-8d64-5f8b86cf81ad'::uuid, 'FL-GE-501', 'Großer Tankwagen für Außenbereiche', 'transporter', 'available', 'CE', 'MAN TGS 18.320', 2.55, 3.50, 9.50, 18.0, '01980000-0000-7000-8000-000000000002'),
  ('019e3fcb-2a52-7c3c-8ef9-faf356e13d59'::uuid, 'FL-GE-A01', 'Kleiner Wassertankanhänger für Stadtgebiete', 'trailer', 'available', 'B', 'Humbaur HA 132513', 1.32, 1.50, 2.50, 0.75, '01980000-0000-7000-8000-000000000002'),
  ('019e3fcb-2a52-705a-9000-ccd25776cfb9'::uuid, 'FL-GE-A02', 'Mittlerer Wassertankanhänger', 'trailer', 'available', 'BE', 'Unsinn WEB 30', 1.80, 1.80, 4.00, 1.2, '01980000-0000-7000-8000-000000000002'),
  ('019e3fcb-2a52-773f-9ece-2cc22d45b937'::uuid, 'FL-GE-A03', 'Großer Wassertankanhänger für Außeneinsätze', 'trailer', 'available', 'BE', 'Humbaur HTK 3500', 2.10, 2.00, 5.50, 2.5, '01980000-0000-7000-8000-000000000002'),
  ('019e3fcb-2a52-78ca-aba1-775ddd5ca945'::uuid, 'FL-TEST-01', '[TEST] Unrealistisch: Viel zu groß und schwer für Routing-Tests', 'transporter', 'available', 'CE', 'Test Mega Truck', 3.50, 5.00, 25.0, 80.0, '01980000-0000-7000-8000-000000000002'),
  ('019e3fcb-2a52-7572-b3cd-5b59be3d19aa'::uuid, 'FL-TEST-02', '[TEST] Unrealistisch: Viel zu klein für Edge-Case-Tests', 'transporter', 'available', 'B', 'Test Mini Van', 1.20, 1.00, 2.0, 0.3, '01980000-0000-7000-8000-000000000002'),
  ('019e3fcb-2a52-7547-b44d-33e5c74e10cf'::uuid, 'FL-TEST-03', '[TEST] Unrealistisch: Extreme Werte für Grenzwert-Tests', 'transporter', 'not_available', 'CE', 'Test Heavy Loader', 4.00, 6.00, 30.0, 150.0, '01980000-0000-7000-8000-000000000002'),
  ('019e3fcb-2a52-729c-9bb6-10669401291e'::uuid, 'FL-TEST-A01', '[TEST] Unrealistisch: Riesiger Testanhänger', 'trailer', 'available', 'CE', 'Test Giant Trailer', 3.00, 4.00, 15.0, 25.0, '01980000-0000-7000-8000-000000000002');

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

-- Profile data for the Keycloak demo users. Ids match the user ids in the
-- imported realm (green-ecolution-realm.json). One user per role per org:
-- root (ge.admin), TBZ, Extern A and Extern B. Username = password.
-- tbz.beobachter (read-only role, no route-planning duties) is marked not
-- selectable so the plan-selectable filter has a visible effect.
INSERT INTO user_profiles (id, status, driving_licenses, organization_id, plan_selectable) VALUES
  -- Root
  ('01980000-0000-7000-8001-000000000001'::uuid, 'available', ARRAY['B','C']::driving_license[],           '01980000-0000-7000-8000-000000000001', true),
  -- TBZ
  ('01980000-0000-7000-8001-000000000011'::uuid, 'available', ARRAY['B','C']::driving_license[],           '01980000-0000-7000-8000-000000000002', true),
  ('01980000-0000-7000-8001-000000000012'::uuid, 'available', ARRAY['B']::driving_license[],               '01980000-0000-7000-8000-000000000002', true),
  ('01980000-0000-7000-8001-000000000013'::uuid, 'available', ARRAY['B']::driving_license[],               '01980000-0000-7000-8000-000000000002', true),
  ('01980000-0000-7000-8001-000000000014'::uuid, 'available', ARRAY['B','BE','C','CE']::driving_license[],  '01980000-0000-7000-8000-000000000002', true),
  ('01980000-0000-7000-8001-000000000015'::uuid, 'available', ARRAY['B']::driving_license[],               '01980000-0000-7000-8000-000000000002', false),
  -- Extern A
  ('01980000-0000-7000-8001-000000000021'::uuid, 'available', ARRAY['B','C']::driving_license[],           '01980000-0000-7000-8000-000000000003', true),
  ('01980000-0000-7000-8001-000000000022'::uuid, 'available', ARRAY['B']::driving_license[],               '01980000-0000-7000-8000-000000000003', true),
  ('01980000-0000-7000-8001-000000000023'::uuid, 'available', ARRAY['B']::driving_license[],               '01980000-0000-7000-8000-000000000003', true),
  ('01980000-0000-7000-8001-000000000024'::uuid, 'available', ARRAY['B','BE','C','CE']::driving_license[],  '01980000-0000-7000-8000-000000000003', true),
  ('01980000-0000-7000-8001-000000000025'::uuid, 'available', ARRAY['B']::driving_license[],               '01980000-0000-7000-8000-000000000003', true),
  -- Extern B
  ('01980000-0000-7000-8001-000000000031'::uuid, 'available', ARRAY['B','C']::driving_license[],           '01980000-0000-7000-8000-000000000004', true),
  ('01980000-0000-7000-8001-000000000032'::uuid, 'available', ARRAY['B']::driving_license[],               '01980000-0000-7000-8000-000000000004', true),
  ('01980000-0000-7000-8001-000000000033'::uuid, 'available', ARRAY['B']::driving_license[],               '01980000-0000-7000-8000-000000000004', true),
  ('01980000-0000-7000-8001-000000000034'::uuid, 'available', ARRAY['B','BE','C','CE']::driving_license[],  '01980000-0000-7000-8000-000000000004', true),
  ('01980000-0000-7000-8001-000000000035'::uuid, 'available', ARRAY['B']::driving_license[],               '01980000-0000-7000-8000-000000000004', true);

-- Each user is assigned its org's copy of the matching role template:
-- Administrator/Baumpflege/Sensorik/Routenplanung/Beobachter.
-- Root copies b*, TBZ copies c*, Extern A copies d*, Extern B copies e*.
INSERT INTO role_assignments (user_id, role_id) VALUES
  ('01980000-0000-7000-8001-000000000001'::uuid, '01980000-0000-7000-8000-0000000000b1'::uuid),
  ('01980000-0000-7000-8001-000000000011'::uuid, '01980000-0000-7000-8000-0000000000c1'::uuid),
  ('01980000-0000-7000-8001-000000000012'::uuid, '01980000-0000-7000-8000-0000000000c2'::uuid),
  ('01980000-0000-7000-8001-000000000013'::uuid, '01980000-0000-7000-8000-0000000000c3'::uuid),
  ('01980000-0000-7000-8001-000000000014'::uuid, '01980000-0000-7000-8000-0000000000c4'::uuid),
  ('01980000-0000-7000-8001-000000000015'::uuid, '01980000-0000-7000-8000-0000000000c5'::uuid),
  ('01980000-0000-7000-8001-000000000021'::uuid, '01980000-0000-7000-8000-0000000000d1'::uuid),
  ('01980000-0000-7000-8001-000000000022'::uuid, '01980000-0000-7000-8000-0000000000d2'::uuid),
  ('01980000-0000-7000-8001-000000000023'::uuid, '01980000-0000-7000-8000-0000000000d3'::uuid),
  ('01980000-0000-7000-8001-000000000024'::uuid, '01980000-0000-7000-8000-0000000000d4'::uuid),
  ('01980000-0000-7000-8001-000000000025'::uuid, '01980000-0000-7000-8000-0000000000d5'::uuid),
  ('01980000-0000-7000-8001-000000000031'::uuid, '01980000-0000-7000-8000-0000000000e1'::uuid),
  ('01980000-0000-7000-8001-000000000032'::uuid, '01980000-0000-7000-8000-0000000000e2'::uuid),
  ('01980000-0000-7000-8001-000000000033'::uuid, '01980000-0000-7000-8000-0000000000e3'::uuid),
  ('01980000-0000-7000-8001-000000000034'::uuid, '01980000-0000-7000-8000-0000000000e4'::uuid),
  ('01980000-0000-7000-8001-000000000035'::uuid, '01980000-0000-7000-8000-0000000000e5'::uuid);


-- The login-free demo (auth.enabled = false) serves every request as the
-- anonymous user Toni Tester, whose id is the nil UUID. Without these two rows
-- that user belongs to no organization, and every "your organization" default
-- in the UI falls back to the alphabetically first one — which owns almost no
-- trees, so the cluster form looks empty. Licenses and selectability mirror the
-- static fallback in user_service::demo_user.
INSERT INTO user_profiles (id, status, driving_licenses, organization_id, plan_selectable) VALUES
  ('00000000-0000-0000-0000-000000000000'::uuid, 'available', ARRAY['B','BE','C','CE']::driving_license[], '01980000-0000-7000-8000-000000000002', true);

INSERT INTO role_assignments (user_id, role_id) VALUES
  ('00000000-0000-0000-0000-000000000000'::uuid, '01980000-0000-7000-8000-0000000000c1'::uuid);
