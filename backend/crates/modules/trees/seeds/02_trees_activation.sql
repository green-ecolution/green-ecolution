-- A new tenant has no module released; the demo tenant gets trees.
INSERT INTO organization_modules (organization_id, module_key, released, enabled) VALUES
  ('01980000-0000-7000-8000-000000000002', 'trees', TRUE, TRUE)
ON CONFLICT (organization_id, module_key) DO NOTHING;
