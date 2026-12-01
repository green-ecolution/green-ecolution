UPDATE depots SET replenishes = array_remove(replenishes, 'cargo_volume')
WHERE organization_id = '01980000-0000-7000-8000-000000000002'
  AND name = 'Klärwerk Kielseng';
