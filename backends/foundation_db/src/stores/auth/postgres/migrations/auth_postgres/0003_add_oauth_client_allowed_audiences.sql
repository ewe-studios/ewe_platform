-- Add the allowed_audiences column to the oauth_clients table in PostgreSQL.

ALTER TABLE oauth_clients ADD COLUMN IF NOT EXISTS allowed_audiences TEXT NOT NULL DEFAULT '[]';
