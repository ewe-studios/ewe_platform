-- Create instance and per-tenant sign-in method and registration policy tables in PostgreSQL.

CREATE TABLE IF NOT EXISTS instance_sign_in_settings (
    singleton INTEGER PRIMARY KEY CHECK (singleton = 1),
    registration_mode TEXT NOT NULL DEFAULT 'invite_only' CHECK (registration_mode IN ('invite_only', 'open')),
    updated_by TEXT,
    updated_at BIGINT NOT NULL DEFAULT 0
);

INSERT INTO instance_sign_in_settings (singleton, registration_mode, updated_by, updated_at)
VALUES (1, 'invite_only', NULL, 0)
ON CONFLICT (singleton) DO NOTHING;

CREATE TABLE IF NOT EXISTS instance_sign_in_methods (
    method TEXT PRIMARY KEY CHECK (method IN (
        'password',
        'passkey',
        'email_magic_link',
        'email_otp',
        'google',
        'facebook',
        'x'
    )),
    enabled INTEGER NOT NULL DEFAULT 0 CHECK (enabled IN (0, 1)),
    updated_by TEXT,
    updated_at BIGINT NOT NULL DEFAULT 0,
    CHECK (method != 'passkey' OR enabled = 1)
);

INSERT INTO instance_sign_in_methods (method, enabled, updated_by, updated_at) VALUES
    ('passkey', 1, NULL, 0),
    ('password', 0, NULL, 0),
    ('email_magic_link', 0, NULL, 0),
    ('email_otp', 0, NULL, 0),
    ('google', 0, NULL, 0),
    ('facebook', 0, NULL, 0),
    ('x', 0, NULL, 0)
ON CONFLICT (method) DO NOTHING;

CREATE TABLE IF NOT EXISTS tenant_sign_in_settings (
    tenant_id TEXT PRIMARY KEY REFERENCES tenants(id) ON DELETE CASCADE,
    registration_mode TEXT NOT NULL DEFAULT 'invite_only' CHECK (registration_mode IN ('invite_only', 'open')),
    updated_by TEXT,
    updated_at BIGINT NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS tenant_sign_in_methods (
    tenant_id TEXT NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    method TEXT NOT NULL CHECK (method IN (
        'password',
        'passkey',
        'email_magic_link',
        'email_otp',
        'google',
        'facebook',
        'x'
    )),
    enabled INTEGER NOT NULL DEFAULT 0 CHECK (enabled IN (0, 1)),
    updated_by TEXT,
    updated_at BIGINT NOT NULL DEFAULT 0,
    PRIMARY KEY (tenant_id, method),
    CHECK (method != 'passkey' OR enabled = 1)
);
