-- Migration: 030_add_oauth_client_allowed_audiences
-- Add the allowed_audiences column to the oauth_clients table.

ALTER TABLE oauth_clients ADD COLUMN allowed_audiences TEXT NOT NULL DEFAULT '[]';
