DELETE FROM sensor_attachments WHERE module_key = 'bins';
DELETE FROM bins;
DELETE FROM organization_modules WHERE module_key = 'bins' AND organization_id = '01980000-0000-7000-8000-000000000002';
