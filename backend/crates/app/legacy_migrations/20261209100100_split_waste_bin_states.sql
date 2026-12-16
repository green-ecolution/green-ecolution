-- Fill level and emptying of a bin are waste's, the bin itself belongs to the
-- inventory `bins`. A bin without any of the three values gets no row.
CREATE TABLE waste_bin_states (
    bin_id           UUID PRIMARY KEY REFERENCES bins (id) ON DELETE CASCADE,
    fill_fraction    DOUBLE PRECISION CHECK (fill_fraction BETWEEN 0 AND 1),
    fill_measured_at TIMESTAMPTZ,
    last_emptied_at  TIMESTAMPTZ,
    CHECK ((fill_fraction IS NULL) = (fill_measured_at IS NULL))
);

INSERT INTO waste_bin_states (bin_id, fill_fraction, fill_measured_at, last_emptied_at)
SELECT id, fill_fraction, fill_measured_at, last_emptied_at
FROM bins
WHERE fill_fraction IS NOT NULL OR fill_measured_at IS NOT NULL OR last_emptied_at IS NOT NULL;

ALTER TABLE bins
    DROP CONSTRAINT waste_bins_check,
    DROP CONSTRAINT waste_bins_fill_fraction_check,
    DROP COLUMN fill_fraction,
    DROP COLUMN fill_measured_at,
    DROP COLUMN last_emptied_at;
