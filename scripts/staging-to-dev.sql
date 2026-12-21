-- Adapts a freshly restored staging pg_dump to the local dev setup.
--
-- Runs on a dump that `migrate up` has brought to today's schema, directly
-- after backend/crates/server/seeds/01_organizations.sql and the irrigation
-- activation seed inside one transaction (see scripts/import-staging-dump.sh).
-- The dump brings the
-- staging organization tree and the staging Keycloak identities, neither of
-- which exists locally: every resource is re-pointed at the seeded TBZ org,
-- the staging org subtree is dropped, and the profiles/role assignments of the
-- imported dev realm users (.docker/infra/keycloak/green-ecolution-realm.json)
-- replace the staging ones.
--
-- Dev ids (kept in sync with backend/crates/server/seeds/01_organizations.sql):
--   root      01980000-0000-7000-8000-000000000001  (comes with the dump)
--   TBZ       01980000-0000-7000-8000-000000000002
--   Extern A  01980000-0000-7000-8000-000000000003
--   Extern B  01980000-0000-7000-8000-000000000004

SET search_path TO public;

-- 1. All imported resources move into the seeded TBZ org. The staging dump
--    splits them between its root and its own TBZ org; root is an ancestor of
--    TBZ, so ge.admin still sees everything while tbz.* users get a complete
--    data set instead of trees without sensors or vehicles.
UPDATE depots              SET organization_id = '01980000-0000-7000-8000-000000000002';
UPDATE sensors             SET organization_id = '01980000-0000-7000-8000-000000000002';
UPDATE irrigation_clusters SET organization_id = '01980000-0000-7000-8000-000000000002';
UPDATE trees               SET organization_id = '01980000-0000-7000-8000-000000000002';
UPDATE bins                SET organization_id = '01980000-0000-7000-8000-000000000002';
UPDATE vehicles            SET organization_id = '01980000-0000-7000-8000-000000000002';
UPDATE operation_plans     SET organization_id = '01980000-0000-7000-8000-000000000002';

-- 2. Drop the staging user layer. Those uuids are Keycloak ids from the
--    staging realm; locally they resolve to nothing and show up as ghost users.
UPDATE organizations SET contact_person_id = NULL;
DELETE FROM operation_plan_users;
DELETE FROM role_assignments;
DELETE FROM user_profiles;

-- 3. Drop every organization the dump brought that is not part of the dev
--    setup, plus its roles. Leaf-first, because organizations_parent_id_fkey
--    is ON DELETE RESTRICT and fires per row.
DELETE FROM roles
 WHERE organization_id IS NOT NULL
   AND organization_id NOT IN (
     '01980000-0000-7000-8000-000000000001',
     '01980000-0000-7000-8000-000000000002',
     '01980000-0000-7000-8000-000000000003',
     '01980000-0000-7000-8000-000000000004'
   );

DO $$
BEGIN
  LOOP
    DELETE FROM organizations o
     WHERE o.id NOT IN (
             '01980000-0000-7000-8000-000000000001',
             '01980000-0000-7000-8000-000000000002',
             '01980000-0000-7000-8000-000000000003',
             '01980000-0000-7000-8000-000000000004'
           )
       AND NOT EXISTS (SELECT 1 FROM organizations c WHERE c.parent_id = o.id);
    EXIT WHEN NOT FOUND;
  END LOOP;
END $$;

-- 4. Profiles and role assignments for the dev realm users. Mirrors
--    backend/crates/server/seeds/99_demo_data.sql; username = password.
INSERT INTO user_profiles (id, status, driving_licenses, organization_id) VALUES
  -- Root
  ('01980000-0000-7000-8001-000000000001'::uuid, 'available', ARRAY['B','C']::driving_license[],            '01980000-0000-7000-8000-000000000001'),
  -- TBZ
  ('01980000-0000-7000-8001-000000000011'::uuid, 'available', ARRAY['B','C']::driving_license[],            '01980000-0000-7000-8000-000000000002'),
  ('01980000-0000-7000-8001-000000000012'::uuid, 'available', ARRAY['B']::driving_license[],                '01980000-0000-7000-8000-000000000002'),
  ('01980000-0000-7000-8001-000000000013'::uuid, 'available', ARRAY['B']::driving_license[],                '01980000-0000-7000-8000-000000000002'),
  ('01980000-0000-7000-8001-000000000014'::uuid, 'available', ARRAY['B','BE','C','CE']::driving_license[],  '01980000-0000-7000-8000-000000000002'),
  ('01980000-0000-7000-8001-000000000015'::uuid, 'available', ARRAY['B']::driving_license[],                '01980000-0000-7000-8000-000000000002'),
  -- Extern A
  ('01980000-0000-7000-8001-000000000021'::uuid, 'available', ARRAY['B','C']::driving_license[],            '01980000-0000-7000-8000-000000000003'),
  ('01980000-0000-7000-8001-000000000022'::uuid, 'available', ARRAY['B']::driving_license[],                '01980000-0000-7000-8000-000000000003'),
  ('01980000-0000-7000-8001-000000000023'::uuid, 'available', ARRAY['B']::driving_license[],                '01980000-0000-7000-8000-000000000003'),
  ('01980000-0000-7000-8001-000000000024'::uuid, 'available', ARRAY['B','BE','C','CE']::driving_license[],  '01980000-0000-7000-8000-000000000003'),
  ('01980000-0000-7000-8001-000000000025'::uuid, 'available', ARRAY['B']::driving_license[],                '01980000-0000-7000-8000-000000000003'),
  -- Extern B
  ('01980000-0000-7000-8001-000000000031'::uuid, 'available', ARRAY['B','C']::driving_license[],            '01980000-0000-7000-8000-000000000004'),
  ('01980000-0000-7000-8001-000000000032'::uuid, 'available', ARRAY['B']::driving_license[],                '01980000-0000-7000-8000-000000000004'),
  ('01980000-0000-7000-8001-000000000033'::uuid, 'available', ARRAY['B']::driving_license[],                '01980000-0000-7000-8000-000000000004'),
  ('01980000-0000-7000-8001-000000000034'::uuid, 'available', ARRAY['B','BE','C','CE']::driving_license[],  '01980000-0000-7000-8000-000000000004'),
  ('01980000-0000-7000-8001-000000000035'::uuid, 'available', ARRAY['B']::driving_license[],                '01980000-0000-7000-8000-000000000004');

-- Each user gets its organization's copy of the role with the given name, as
-- in 99_demo_data.sql. A missing role aborts the import instead of dropping
-- the assignment.
INSERT INTO role_assignments (user_id, role_id)
SELECT a.user_id, r.id
FROM (VALUES
  ('01980000-0000-7000-8001-000000000001'::uuid, '01980000-0000-7000-8000-000000000001'::uuid, 'Administrator'),
  ('01980000-0000-7000-8001-000000000011'::uuid, '01980000-0000-7000-8000-000000000002'::uuid, 'Administrator'),
  ('01980000-0000-7000-8001-000000000012'::uuid, '01980000-0000-7000-8000-000000000002'::uuid, 'Baumpflege'),
  ('01980000-0000-7000-8001-000000000013'::uuid, '01980000-0000-7000-8000-000000000002'::uuid, 'Sensorik'),
  ('01980000-0000-7000-8001-000000000014'::uuid, '01980000-0000-7000-8000-000000000002'::uuid, 'Routenplanung'),
  ('01980000-0000-7000-8001-000000000015'::uuid, '01980000-0000-7000-8000-000000000002'::uuid, 'Beobachter'),
  ('01980000-0000-7000-8001-000000000021'::uuid, '01980000-0000-7000-8000-000000000003'::uuid, 'Administrator'),
  ('01980000-0000-7000-8001-000000000022'::uuid, '01980000-0000-7000-8000-000000000003'::uuid, 'Baumpflege'),
  ('01980000-0000-7000-8001-000000000023'::uuid, '01980000-0000-7000-8000-000000000003'::uuid, 'Sensorik'),
  ('01980000-0000-7000-8001-000000000024'::uuid, '01980000-0000-7000-8000-000000000003'::uuid, 'Routenplanung'),
  ('01980000-0000-7000-8001-000000000025'::uuid, '01980000-0000-7000-8000-000000000003'::uuid, 'Beobachter'),
  ('01980000-0000-7000-8001-000000000031'::uuid, '01980000-0000-7000-8000-000000000004'::uuid, 'Administrator'),
  ('01980000-0000-7000-8001-000000000032'::uuid, '01980000-0000-7000-8000-000000000004'::uuid, 'Baumpflege'),
  ('01980000-0000-7000-8001-000000000033'::uuid, '01980000-0000-7000-8000-000000000004'::uuid, 'Sensorik'),
  ('01980000-0000-7000-8001-000000000034'::uuid, '01980000-0000-7000-8000-000000000004'::uuid, 'Routenplanung'),
  ('01980000-0000-7000-8001-000000000035'::uuid, '01980000-0000-7000-8000-000000000004'::uuid, 'Beobachter')
) AS a(user_id, organization_id, role_name)
JOIN roles r ON r.organization_id = a.organization_id AND r.name = a.role_name;

DO $$
DECLARE
  assigned integer;
BEGIN
  SELECT count(*) INTO assigned FROM role_assignments;
  IF assigned <> 16 THEN
    RAISE EXCEPTION 'expected 16 role assignments, found %: a role of the dev organizations is missing', assigned;
  END IF;
END $$;

-- 5. tbz.routen owns every imported plan.
INSERT INTO operation_plan_users (user_id, plan_id)
SELECT '01980000-0000-7000-8001-000000000014'::uuid, id FROM operation_plans;

-- 6. Hand the first four plan-free clusters (by name) to the external sub-orgs
--    so cross-org denial is testable. Plan-bound clusters stay with TBZ,
--    otherwise a TBZ plan would reference clusters its owner cannot read.
WITH candidate AS (
  SELECT c.id, row_number() OVER (ORDER BY c.name, c.id) AS rn
    FROM irrigation_clusters c
   WHERE NOT c.archived
     AND NOT EXISTS (
       SELECT 1 FROM operation_plan_stops p WHERE p.stop_id = c.id
     )
), target AS (
  SELECT id,
         CASE WHEN rn <= 2 THEN '01980000-0000-7000-8000-000000000003'::uuid
              ELSE '01980000-0000-7000-8000-000000000004'::uuid
         END AS organization_id
    FROM candidate
   WHERE rn <= 4
)
UPDATE irrigation_clusters c
   SET organization_id = t.organization_id
  FROM target t
 WHERE c.id = t.id;

UPDATE trees t
   SET organization_id = c.organization_id
  FROM irrigation_tree_states ts
  JOIN irrigation_clusters c ON c.id = ts.cluster_id
 WHERE ts.tree_id = t.id
   AND c.organization_id IN (
     '01980000-0000-7000-8000-000000000003',
     '01980000-0000-7000-8000-000000000004'
   );

UPDATE sensors s
   SET organization_id = t.organization_id
  FROM sensor_attachments sa
  JOIN trees t ON t.id = sa.target_id
 WHERE sa.sensor_id = s.id
   AND sa.module_key = 'irrigation'
   AND sa.target_kind = 'tree'
   AND t.organization_id IN (
     '01980000-0000-7000-8000-000000000003',
     '01980000-0000-7000-8000-000000000004'
   );
