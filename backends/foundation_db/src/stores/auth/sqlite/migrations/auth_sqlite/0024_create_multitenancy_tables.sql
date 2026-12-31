-- Migration: 031_create_multitenancy_tables
-- Create the multitenancy and policy store tables.

CREATE TABLE IF NOT EXISTS super_admin (
    singleton INTEGER PRIMARY KEY CHECK (singleton = 1),
    main_user_id TEXT NOT NULL,
    email TEXT NOT NULL,
    established_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS tenants (
    id TEXT PRIMARY KEY,
    subdomain TEXT UNIQUE NOT NULL,
    name TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'suspended')),
    db_ref TEXT NOT NULL DEFAULT '',
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS tenant_user_links (
    main_user_id TEXT NOT NULL,
    tenant_id TEXT NOT NULL,
    local_account_id TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    PRIMARY KEY (main_user_id, tenant_id),
    UNIQUE (tenant_id, local_account_id)
);

CREATE TABLE IF NOT EXISTS tenant_owner (
    tenant_id TEXT PRIMARY KEY,
    account_id TEXT NOT NULL,
    appointed_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS tenant_memberships (
    tenant_id TEXT NOT NULL,
    account_id TEXT NOT NULL,
    email TEXT NOT NULL,
    role TEXT NOT NULL CHECK (role IN ('tenant_owner', 'administrator', 'ordinary_member')),
    state TEXT NOT NULL DEFAULT 'inactive' CHECK (state IN ('inactive', 'active')),
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    PRIMARY KEY (tenant_id, account_id)
);

CREATE INDEX IF NOT EXISTS idx_tenant_memberships_tenant_email
    ON tenant_memberships(tenant_id, email);

CREATE TABLE IF NOT EXISTS tenant_invitations (
    id TEXT PRIMARY KEY,
    tenant_id TEXT NOT NULL,
    recipient_email TEXT NOT NULL,
    target_role TEXT NOT NULL DEFAULT 'ordinary_member' CHECK (target_role IN ('administrator', 'ordinary_member')),
    state TEXT NOT NULL DEFAULT 'pending' CHECK (state IN ('pending', 'accepted')),
    proof_token_hash TEXT UNIQUE NOT NULL,
    invited_by TEXT NOT NULL,
    account_id TEXT,
    expires_at INTEGER NOT NULL,
    created_at INTEGER NOT NULL,
    accepted_at INTEGER
);

CREATE INDEX IF NOT EXISTS idx_tenant_invitations_tenant_email
    ON tenant_invitations(tenant_id, recipient_email);

CREATE TABLE IF NOT EXISTS cedar_policies (
    namespace TEXT PRIMARY KEY,
    policy_text TEXT NOT NULL,
    schema_text TEXT NOT NULL,
    entities_json TEXT,
    version TEXT NOT NULL DEFAULT '1'
);
