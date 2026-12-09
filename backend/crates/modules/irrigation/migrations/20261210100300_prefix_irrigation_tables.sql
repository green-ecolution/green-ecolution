-- Module tables and types carry the module key. Index, constraint and trigger
-- names stay until the migration baseline recreates them.
ALTER TABLE tree_clusters RENAME TO irrigation_clusters;
ALTER TYPE watering_status RENAME TO irrigation_watering_status;
ALTER TYPE tree_soil_condition RENAME TO irrigation_soil_condition;
