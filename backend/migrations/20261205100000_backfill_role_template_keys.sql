-- Organizations created through the API copied the templates without their
-- key, so those copies count as hand-made: clients cannot translate their
-- names and template extensions skip them. Give the key back to every copy
-- that still matches a keyed template verbatim (same name, description and
-- permission set), the condition 20260831090500 used for older copies.
-- The sets are compared by mutual containment: sorting with ORDER BY follows
-- the database collation and is not a reliable equality test.
UPDATE roles r
SET template_key = t.template_key
FROM roles t
WHERE t.organization_id IS NULL
  AND t.template_key IS NOT NULL
  AND r.organization_id IS NOT NULL
  AND r.template_key IS NULL
  AND r.name = t.name
  AND r.description IS NOT DISTINCT FROM t.description
  AND r.permissions @> t.permissions
  AND r.permissions <@ t.permissions;
