UPDATE depots SET replenishes = array_remove(replenishes, 'water')
WHERE organization_id = '01980000-0000-7000-8000-000000000002'
  AND name IN ('Betriebshof Schleswiger Straße', 'Klärwerk Kielseng');
