-- Units stay a closed list in the core code; storing them as text lets a new
-- unit ship without a schema change.
ALTER TABLE sensor_abilities ALTER COLUMN unit TYPE text USING unit::text;
DROP TYPE sensor_ability_unit;
