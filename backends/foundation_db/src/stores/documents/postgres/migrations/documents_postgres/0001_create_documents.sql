-- Create the documents table for PostgreSQL with promoted columns and r2_key.

CREATE TABLE IF NOT EXISTS documents (
    id BIGSERIAL PRIMARY KEY,
    collection_key TEXT NOT NULL,
    doc_id TEXT NOT NULL,
    content TEXT NOT NULL,
    metadata TEXT NOT NULL DEFAULT '{}',
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    title TEXT,
    summary TEXT,
    record_type TEXT,
    r2_key TEXT
);

CREATE INDEX IF NOT EXISTS idx_documents_collection_key
    ON documents(collection_key);

CREATE INDEX IF NOT EXISTS idx_documents_collection_created
    ON documents(collection_key, created_at);

CREATE UNIQUE INDEX IF NOT EXISTS idx_documents_collection_doc_id
    ON documents(collection_key, doc_id);

CREATE INDEX IF NOT EXISTS idx_documents_collection_type
    ON documents(collection_key, record_type);
