//! Unit tests for `split_sql_statements` comment stripping and statement splitting.
//!
//! Written in ASD-STE100 Simplified Technical English (STE).

use foundation_db::{split_sql_statements, MIGRATIONS};

const PROMOTE_COLUMNS_SQL: &str = include_str!(
    "../src/stores/documents/sqlite/migrations/documents_sqlite/0002_promote_document_columns.sql"
);
const USER_PROVIDER_LINKS_SQL: &str = include_str!(
    "../src/stores/auth/sqlite/migrations/auth_sqlite/0019_create_user_provider_links.sql"
);

fn assert_no_empty_or_comment_chunks(statements: &[String]) {
    for stmt in statements {
        let trimmed = stmt.trim();
        assert!(!trimmed.is_empty(), "statement must not be empty");
        assert!(
            !trimmed.starts_with("--"),
            "statement must not start with a line comment: {trimmed}"
        );
        assert!(
            !trimmed.starts_with("/*"),
            "statement must not start with a block comment: {trimmed}"
        );
    }
}

#[test]
fn splits_promote_document_columns_migration_without_comment_chunks() {
    let statements = split_sql_statements(PROMOTE_COLUMNS_SQL);
    assert_no_empty_or_comment_chunks(&statements);
    assert_eq!(statements.len(), 4);
    assert_eq!(statements[0], "ALTER TABLE documents ADD COLUMN title TEXT");
    assert_eq!(
        statements[1],
        "ALTER TABLE documents ADD COLUMN summary TEXT"
    );
    assert_eq!(
        statements[2],
        "ALTER TABLE documents ADD COLUMN record_type TEXT"
    );
    assert!(statements[3].starts_with("CREATE INDEX IF NOT EXISTS idx_documents_collection_type"));
}

#[test]
fn splits_user_provider_links_migration_without_comment_chunks() {
    let statements = split_sql_statements(USER_PROVIDER_LINKS_SQL);
    assert_no_empty_or_comment_chunks(&statements);
    assert_eq!(statements.len(), 4);
    assert!(statements[0].starts_with("CREATE TABLE IF NOT EXISTS user_provider_links"));
    assert!(
        !statements[0].contains("--"),
        "inline line comments must be stripped from statements"
    );
    assert!(statements[1].starts_with("CREATE INDEX IF NOT EXISTS idx_user_provider_links_user"));
    assert!(statements[2]
        .starts_with("CREATE UNIQUE INDEX IF NOT EXISTS idx_user_provider_links_provider_subject"));
    assert!(statements[3].starts_with("CREATE INDEX IF NOT EXISTS idx_user_provider_links_email"));
}

#[test]
fn strips_line_and_block_comments_and_skips_empty_statements() {
    let sql = "\
        -- leading; comment; with semicolons\n\
        ;;; \n\
        /* block; comment; */ \n\
        SELECT 1; -- trailing; inline comment\n\
        -- middle; comment\n\
        SELECT 2;\n\
        -- final comment; without newline";
    let statements = split_sql_statements(sql);
    assert_no_empty_or_comment_chunks(&statements);
    assert_eq!(statements, vec!["SELECT 1", "SELECT 2"]);
}

#[test]
fn preserves_semicolons_and_comment_markers_inside_string_literals() {
    let sql = "\
        INSERT INTO notes (body) VALUES ('hello -- not a comment; keep ''both''; ok');\n\
        SELECT '/* not a block; comment */' AS text; -- real; comment";
    let statements = split_sql_statements(sql);
    assert_no_empty_or_comment_chunks(&statements);
    assert_eq!(
        statements,
        vec![
            "INSERT INTO notes (body) VALUES ('hello -- not a comment; keep ''both''; ok')",
            "SELECT '/* not a block; comment */' AS text",
        ]
    );
}

#[test]
fn all_core_migrations_split_into_non_empty_statements() {
    for migration in MIGRATIONS {
        let statements = split_sql_statements(migration.sql);
        assert!(
            !statements.is_empty(),
            "migration {} produced no statements",
            migration.id
        );
        assert_no_empty_or_comment_chunks(&statements);
    }
}
