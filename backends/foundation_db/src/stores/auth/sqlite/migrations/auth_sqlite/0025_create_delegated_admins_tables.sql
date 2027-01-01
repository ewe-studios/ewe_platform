-- Migration: 032_create_delegated_admins_tables
-- Create the delegated_admins, delegated_admin_tenants, and tenant_apps tables.

CREATE TABLE IF NOT EXISTS delegated_admins (
    user_id TEXT PRIMARY KEY,
    scope_kind TEXT NOT NULL CHECK (scope_kind IN ('tenants', 'all_tenants')),
    granted_by TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS delegated_admin_tenants (
    user_id TEXT NOT NULL REFERENCES delegated_admins(user_id) ON DELETE CASCADE,
    tenant_id TEXT NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    PRIMARY KEY (user_id, tenant_id)
);

CREATE INDEX IF NOT EXISTS idx_delegated_admin_tenants_tenant
    ON delegated_admin_tenants(tenant_id);

CREATE TABLE IF NOT EXISTS tenant_apps (
    id TEXT PRIMARY KEY,
    tenant_id TEXT NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    redirect_uris TEXT NOT NULL DEFAULT '[]',
    is_instance_admin INTEGER NOT NULL DEFAULT 0 CHECK (is_instance_admin IN (0, 1)),
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_tenant_apps_tenant
    ON tenant_apps(tenant_id);
