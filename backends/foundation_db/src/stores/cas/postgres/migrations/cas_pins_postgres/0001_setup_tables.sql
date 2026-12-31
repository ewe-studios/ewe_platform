CREATE TABLE IF NOT EXISTS cas_pins (
    pin_id TEXT PRIMARY KEY NOT NULL CHECK (length(pin_id) > 0),
    manifest_digest TEXT NOT NULL,
    created_at_ms BIGINT NOT NULL,
    metadata JSONB NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_cas_pins_manifest_digest
    ON cas_pins(manifest_digest);
