use std::sync::Mutex;

use foundation_ai_agentrpc::core::registry::worker_index::migrate_index;
use foundation_ai_agentrpc::AgentRpcError;
use foundation_core::durable::streams::sql::{
    SqlExecutor, SqlFuture, SqlRow, SqlStatement, SqlValue,
};
use foundation_core::valtron::valtron_test;

#[derive(Default)]
struct IndexDb {
    columns: Vec<SqlRow>,
    queries: Mutex<Vec<SqlStatement>>,
    batches: Mutex<Vec<Vec<SqlStatement>>>,
}

impl SqlExecutor for IndexDb {
    fn execute(&self, _: SqlStatement) -> SqlFuture<'_, u64> {
        panic!("the migration must perform writes in an atomic batch")
    }

    fn query(&self, statement: SqlStatement) -> SqlFuture<'_, Vec<SqlRow>> {
        Box::pin(async move {
            let columns = statement.sql.contains("pragma_table_info");
            self.queries.lock().expect("query record").push(statement);
            if columns {
                return Ok(self.columns.clone());
            }
            Ok(vec![SqlRow::new(vec![SqlValue::Integer(1)])])
        })
    }

    fn transaction(&self, statements: Vec<SqlStatement>) -> SqlFuture<'_, Vec<u64>> {
        Box::pin(async move {
            let counts = vec![1; statements.len()];
            self.batches.lock().expect("batch record").push(statements);
            Ok(counts)
        })
    }
}

fn column(name: &str) -> SqlRow {
    SqlRow::new(vec![SqlValue::Text(name.into())])
}

#[valtron_test]
async fn a_bad_column_name_stops_before_schema_selection() {
    for valid_name in ["scope", "object_key", "object_name"] {
        for invalid in [
            SqlRow::new(Vec::new()),
            SqlRow::new(vec![SqlValue::Null]),
            SqlRow::new(vec![SqlValue::Integer(3)]),
        ] {
            let db = IndexDb {
                columns: vec![column(valid_name), invalid],
                ..Default::default()
            };

            let error = migrate_index(&db)
                .await
                .expect_err("bad metadata prevents migration");
            assert!(matches!(
                error.current_context(),
                AgentRpcError::Storage(message) if message.contains("read index column name")
            ));
            assert_eq!(db.queries.lock().expect("query record").len(), 1);
            assert!(db.batches.lock().expect("batch record").is_empty());
        }
    }
}

#[valtron_test]
async fn supported_index_layouts_keep_their_original_object_addresses() {
    for (layout, copy) in [
        (vec![], None),
        (
            vec!["scope", "name"],
            Some("SELECT scope || '/' || name, name,"),
        ),
        (
            vec!["object_key", "scope", "name"],
            Some("SELECT object_key, object_key,"),
        ),
    ] {
        let db = IndexDb {
            columns: layout.into_iter().map(column).collect(),
            ..Default::default()
        };

        migrate_index(&db).await.expect("supported schema");
        let batches = db.batches.lock().expect("batch record");
        let [batch] = batches.as_slice() else {
            panic!("the index is updated in one batch");
        };
        assert!(batch[1].sql.contains("agent_rpc_index_migrations"));
        if let Some(copy) = copy {
            assert_eq!(batch.len(), 6);
            assert!(batch[3].sql.contains(copy));
        } else {
            assert_eq!(batch.len(), 3);
            assert!(batch[2]
                .sql
                .starts_with("CREATE TABLE agent_rpc_instances "));
        }
    }
}

#[valtron_test]
async fn the_migrated_index_checks_its_version_without_a_write() {
    let db = IndexDb {
        columns: vec![
            column("object_key"),
            column("object_name"),
            column("claim_token"),
        ],
        ..Default::default()
    };

    migrate_index(&db).await.expect("current schema");
    let queries = db.queries.lock().expect("query record");
    assert_eq!(queries.len(), 3);
    assert!(queries[1].sql.contains("agent_rpc_index_migrations"));
    assert!(db.batches.lock().expect("batch record").is_empty());
}

#[valtron_test]
async fn the_address_layout_gains_a_nullable_claim_token_in_one_batch() {
    let db = IndexDb {
        columns: vec![column("object_key"), column("object_name")],
        ..Default::default()
    };
    migrate_index(&db)
        .await
        .expect("address migration already applied");
    let batches = db.batches.lock().expect("batch record");
    let [batch] = batches.as_slice() else {
        panic!("the additive migration and its marker share one batch");
    };
    assert_eq!(batch.len(), 2);
    assert!(batch[0].sql.contains("ADD COLUMN claim_token TEXT"));
    assert!(batch[1].sql.contains("VALUES (2)"));
}
