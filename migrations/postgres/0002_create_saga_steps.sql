CREATE TABLE IF NOT EXISTS saga_steps (
    id               BIGSERIAL PRIMARY KEY,
    saga_id          UUID NOT NULL REFERENCES saga_instances (saga_id) ON DELETE CASCADE,
    step_index       INTEGER NOT NULL,
    step_name        TEXT NOT NULL,
    event_kind       TEXT NOT NULL CHECK (
        event_kind IN (
            'step_started',
            'step_succeeded',
            'step_failed',
            'compensation_started',
            'compensation_succeeded',
            'compensation_failed'
        )
    ),
    detail           TEXT,
    occurred_at      TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS idx_saga_steps_saga_id ON saga_steps (saga_id, occurred_at);
