-- Both demo depots refill water tanks; they come from the core's 03_depots.sql.
UPDATE depots SET replenishes = array_append(replenishes, 'water')
WHERE organization_id = '01980000-0000-7000-8000-000000000002'
  AND name IN ('Betriebshof Schleswiger Straße', 'Klärwerk Kielseng');
