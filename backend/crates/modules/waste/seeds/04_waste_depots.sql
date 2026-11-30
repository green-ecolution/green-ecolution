-- The sewage plant from the core's 03_depots.sql takes collected waste as well.
UPDATE depots SET replenishes = array_append(replenishes, 'cargo_volume')
WHERE organization_id = '01980000-0000-7000-8000-000000000002'
  AND name = 'Klärwerk Kielseng';
