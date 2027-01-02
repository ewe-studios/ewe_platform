-- Migration: 034_create_vault_and_two_panel_policy_tables
-- Create platform admin sign-in method policy table (Panel 1), encrypted write-only
-- vault secrets table, and per-tenant social provider metadata table.

CREATE TABLE IF NOT EXISTS platform_sign_in_methods (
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
    updated_at INTEGER NOT NULL DEFAULT 0,
    CHECK (method != 'passkey' OR enabled = 1)
);

-- Preserve existing instance settings on upgrade; fresh databases keep only passkey enabled.
INSERT OR IGNORE INTO platform_sign_in_methods (method, enabled, updated_by, updated_at)
SELECT method, enabled, updated_by, updated_at FROM instance_sign_in_methods;

INSERT OR IGNORE INTO platform_sign_in_methods (method, enabled, updated_by, updated_at) VALUES
    ('passkey', 1, NULL, 0),
    ('password', 0, NULL, 0),
    ('email_magic_link', 0, NULL, 0),
    ('email_otp', 0, NULL, 0),
    ('google', 0, NULL, 0),
    ('facebook', 0, NULL, 0),
    ('x', 0, NULL, 0);

CREATE TABLE IF NOT EXISTS vault_secrets (
    vault_scope TEXT NOT NULL CHECK (vault_scope = 'platform' OR vault_scope LIKE 'tenant:%'),
    secret_key TEXT NOT NULL,
    category TEXT NOT NULL DEFAULT 'general',
    sealed_blob_json TEXT NOT NULL,
    version INTEGER NOT NULL DEFAULT 1,
    status TEXT NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'rotated')),
    updated_by TEXT,
    created_at INTEGER NOT NULL DEFAULT 0,
    updated_at INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (vault_scope, secret_key)
);

CREATE INDEX IF NOT EXISTS idx_vault_secrets_scope
    ON vault_secrets(vault_scope);

CREATE TABLE IF NOT EXISTS tenant_upstream_providers (
    tenant_id TEXT NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    provider_id TEXT NOT NULL,
    name TEXT NOT NULL,
    provider_type TEXT NOT NULL DEFAULT 'oidc',
    client_id TEXT NOT NULL,
    authorization_url TEXT,
    token_url TEXT,
    userinfo_url TEXT,
    discovery_url TEXT,
    scopes TEXT NOT NULL DEFAULT '["openid","email","profile"]',
    is_active INTEGER NOT NULL DEFAULT 1 CHECK (is_active IN (0, 1)),
    mapping_config TEXT NOT NULL DEFAULT '{"email_field":"email","email_verified_field":"email_verified","name_field":"name","subject_field":"sub"}',
    created_at INTEGER NOT NULL DEFAULT 0,
    updated_at INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (tenant_id, provider_id)
);

CREATE INDEX IF NOT EXISTS idx_tenant_upstream_providers_tenant
    ON tenant_upstream_providers(tenant_id, is_active);
