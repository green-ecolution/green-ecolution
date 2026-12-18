-- Dev setup: TBZ organization under the seeded root organization, plus two
-- external sub-organizations (Extern A, Extern B) under TBZ to exercise
-- resource scoping across the org hierarchy.
-- User memberships and role assignments live in 99_demo_data.sql next to the
-- user_profiles rows they reference.

INSERT INTO organizations (id, parent_id, name) VALUES
  ('01980000-0000-7000-8000-000000000002', '01980000-0000-7000-8000-000000000001', 'TBZ'),
  ('01980000-0000-7000-8000-000000000003', '01980000-0000-7000-8000-000000000002', 'Extern A'),
  ('01980000-0000-7000-8000-000000000004', '01980000-0000-7000-8000-000000000002', 'Extern B');

-- Raw INSERT bypasses OrganizationService, so the template copies the service
-- would create must be seeded too (an org must never exist without its
-- default roles). The templates themselves come from the startup reconcile,
-- which the migrate binary runs before the seeds.
INSERT INTO roles (id, organization_id, name, description, permissions, template_key)
SELECT uuidv7_from_timestamp((now() AT TIME ZONE 'UTC')), o.id, t.name, t.description, t.permissions, t.template_key
FROM roles t
CROSS JOIN organizations o
WHERE t.organization_id IS NULL
  AND o.id IN (
    '01980000-0000-7000-8000-000000000002',
    '01980000-0000-7000-8000-000000000003',
    '01980000-0000-7000-8000-000000000004'
  );
