CREATE TABLE IF NOT EXISTS saga_instances (
    saga_id          UUID PRIMARY KEY,
    saga_name        TEXT NOT NULL,
    status           TEXT NOT NULL CHECK (status IN ('running', 'completed', 'compensating', 'compensated', 'needs_intervention')),
    next_step_index  INTEGER NOT NULL DEFAULT 0,
    completed_steps  JSONB NOT NULL DEFAULT '[]',
    last_input       JSONB NOT NULL,
    created_at       TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at       TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS idx_saga_instances_status ON saga_instances (status);
