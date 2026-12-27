//! Unit tests for `SqlDialect` placeholder rewriting and `split_sql` dollar-quoted blocks.

use foundation_db::{split_sql, SqlDialect};

#[test]
fn sqlite_placeholder_returns_question_mark() {
    assert_eq!(SqlDialect::Sqlite.placeholder(1), "?");
    assert_eq!(SqlDialect::Sqlite.placeholder(12), "?");
}

#[test]
fn postgres_placeholder_returns_numbered_dollar() {
    assert_eq!(SqlDialect::Postgres.placeholder(1), "$1");
    assert_eq!(SqlDialect::Postgres.placeholder(12), "$12");
}

#[test]
fn sqlite_rewrite_leaves_sql_unchanged() {
    let sql = "SELECT * FROM items WHERE id = ? AND name = ? AND note = '?'";
    assert_eq!(SqlDialect::Sqlite.rewrite_placeholders(sql), sql);
}

#[test]
fn postgres_rewrite_replaces_unquoted_placeholders_in_order() {
    let sql = "INSERT INTO t (a, b, c) VALUES (?, ?, ?)";
    assert_eq!(
        SqlDialect::Postgres.rewrite_placeholders(sql),
        "INSERT INTO t (a, b, c) VALUES ($1, $2, $3)"
    );
}

#[test]
fn postgres_rewrite_ignores_single_and_double_quotes() {
    let sql = "SELECT 'what? ''really?''', \"col?\"\"?\" FROM t WHERE a = ? AND b = ?";
    assert_eq!(
        SqlDialect::Postgres.rewrite_placeholders(sql),
        "SELECT 'what? ''really?''', \"col?\"\"?\" FROM t WHERE a = $1 AND b = $2"
    );
}

#[test]
fn postgres_rewrite_ignores_line_and_block_comments() {
    let sql = "SELECT ? -- comment with ?\n/* block ? /* nested ? */ still ? */ , ?";
    assert_eq!(
        SqlDialect::Postgres.rewrite_placeholders(sql),
        "SELECT $1 -- comment with ?\n/* block ? /* nested ? */ still ? */ , $2"
    );
}

#[test]
fn postgres_rewrite_ignores_dollar_quoted_blocks() {
    let sql = "SELECT ?, $$literal ? inside$$, $tag$tagged ? inside$tag$, ?";
    assert_eq!(
        SqlDialect::Postgres.rewrite_placeholders(sql),
        "SELECT $1, $$literal ? inside$$, $tag$tagged ? inside$tag$, $2"
    );
}

#[test]
fn split_sql_keeps_semicolons_inside_dollar_quotes() {
    let sql = "CREATE FUNCTION f() RETURNS void AS $$ BEGIN PERFORM 1; PERFORM 2; END; $$ LANGUAGE plpgsql;\n\
               CREATE FUNCTION g() RETURNS void AS $fn$ BEGIN PERFORM 3; END; $fn$ LANGUAGE plpgsql;\n\
               SELECT 4;";
    let parts = split_sql(sql);
    assert_eq!(parts.len(), 3);
    assert_eq!(
        parts[0],
        "CREATE FUNCTION f() RETURNS void AS $$ BEGIN PERFORM 1; PERFORM 2; END; $$ LANGUAGE plpgsql"
    );
    assert_eq!(
        parts[1],
        "CREATE FUNCTION g() RETURNS void AS $fn$ BEGIN PERFORM 3; END; $fn$ LANGUAGE plpgsql"
    );
    assert_eq!(parts[2], "SELECT 4");
}
