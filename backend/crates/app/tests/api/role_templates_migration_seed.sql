INSERT INTO organizations (id, parent_id, name) VALUES
    ('01980000-0000-7000-8000-0000000000c0', '01980000-0000-7000-8000-000000000001', 'Keyed'),
    ('01980000-0000-7000-8000-0000000000c1', '01980000-0000-7000-8000-000000000001', 'Unkeyed'),
    ('01980000-0000-7000-8000-0000000000c2', '01980000-0000-7000-8000-000000000001', 'Edited');

-- Copies as the migrations make them: with the template key.
INSERT INTO roles (id, organization_id, name, description, permissions, template_key)
SELECT gen_random_uuid(), '01980000-0000-7000-8000-0000000000c0', name, description, permissions, template_key
FROM roles WHERE organization_id IS NULL AND template_key IS NOT NULL;

-- Copies as the former API made them: without the key.
INSERT INTO roles (id, organization_id, name, description, permissions, template_key)
SELECT gen_random_uuid(), '01980000-0000-7000-8000-0000000000c1', name, description, permissions, NULL
FROM roles WHERE organization_id IS NULL AND template_key IS NOT NULL;

-- Edited administrator keeps its key, edited observer lost it, plus a hand-made role.
INSERT INTO roles (id, organization_id, name, description, permissions, template_key)
SELECT gen_random_uuid(), '01980000-0000-7000-8000-0000000000c2', name, description,
       CASE template_key
           WHEN 'administrator' THEN array_remove(permissions, 'plugin:delete')
           WHEN 'observer' THEN permissions || ARRAY['sensor:update']
           ELSE permissions
       END,
       CASE template_key WHEN 'observer' THEN NULL ELSE template_key END
FROM roles WHERE organization_id IS NULL AND template_key IS NOT NULL;

INSERT INTO roles (id, organization_id, name, description, permissions, template_key) VALUES
    ('01980000-0000-7000-8000-000000000e01', '01980000-0000-7000-8000-0000000000c2',
     'Fahrdienst', 'Handgemacht', ARRAY['vehicle:read', 'region:read'], NULL);
