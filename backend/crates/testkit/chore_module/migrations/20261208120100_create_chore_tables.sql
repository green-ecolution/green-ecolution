CREATE TABLE chore_crews (
    id UUID PRIMARY KEY,
    organization_id UUID NOT NULL REFERENCES organizations(id),
    item_count INT NOT NULL DEFAULT 0
);

CREATE TABLE chore_item_states (
    item_id UUID PRIMARY KEY REFERENCES stock_items(id) ON DELETE CASCADE,
    crew_id UUID REFERENCES chore_crews(id),
    status TEXT NOT NULL,
    due_at TIMESTAMPTZ
);

CREATE TABLE chore_settings (
    organization_id UUID PRIMARY KEY REFERENCES organizations(id),
    late_after_hours INT
);
