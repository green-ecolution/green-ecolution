DELETE FROM operation_plan_stops WHERE plan_id IN (SELECT id FROM operation_plans WHERE module_key = 'irrigation');
DELETE FROM operation_plan_users WHERE plan_id IN (SELECT id FROM operation_plans WHERE module_key = 'irrigation');
DELETE FROM operation_plan_vehicles WHERE plan_id IN (SELECT id FROM operation_plans WHERE module_key = 'irrigation');
DELETE FROM operation_plans WHERE module_key = 'irrigation';
DELETE FROM sensor_data WHERE sensor_id IN (
    'sensor-1', 'sensor-2', 'sensor-3', 'sensor-4',
    'sensor-5', 'sensor-6', 'sensor-7', 'sensor-8',
    'sensor-prepared-1', 'sensor-prepared-2'
);
DELETE FROM sensor_attachments WHERE module_key = 'trees' AND sensor_id IN (
    'sensor-1', 'sensor-2', 'sensor-3', 'sensor-4',
    'sensor-5', 'sensor-6', 'sensor-7', 'sensor-8'
);
DELETE FROM sensor_lorawan WHERE id IN (
    'sensor-1', 'sensor-2', 'sensor-3', 'sensor-4',
    'sensor-5', 'sensor-6', 'sensor-7', 'sensor-8',
    'sensor-prepared-1', 'sensor-prepared-2'
);
DELETE FROM sensors WHERE id IN (
    'sensor-1', 'sensor-2', 'sensor-3', 'sensor-4',
    'sensor-5', 'sensor-6', 'sensor-7', 'sensor-8',
    'sensor-prepared-1', 'sensor-prepared-2'
);
DELETE FROM irrigation_tree_states;
DELETE FROM irrigation_clusters;
DELETE FROM vehicle_capacities WHERE kind = 'water';
