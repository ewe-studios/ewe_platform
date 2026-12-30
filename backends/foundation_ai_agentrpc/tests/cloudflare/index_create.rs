use std::collections::VecDeque;
use std::future::ready;
use std::sync::Mutex;

use foundation_ai_agentrpc::core::registry::worker_create::{CreateFailure, IndexClaim};
use foundation_ai_agentrpc::proto::v1::InstanceInfo;
use foundation_ai_agentrpc::AgentRpcError;
use foundation_core::durable::streams::sql::{
    SqlError, SqlExecutor, SqlFuture, SqlRow, SqlStatement, SqlValue,
};
use foundation_core::valtron::valtron_test;

const KEY: &str = "scope/agent";

struct IndexDb {
    replies: Mutex<VecDeque<Result<Vec<SqlRow>, SqlError>>>,
    queries: Mutex<Vec<SqlStatement>>,
}

impl IndexDb {
    fn new(replies: impl IntoIterator<Item = Result<Vec<SqlRow>, SqlError>>) -> Self {
        Self {
            replies: Mutex::new(replies.into_iter().collect()),
            queries: Mutex::default(),
        }
    }

    fn calls(&self) -> Vec<String> {
        self.queries
            .lock()
            .expect("query record")
            .iter()
            .map(|query| query.sql.clone())
            .collect()
    }
}

impl SqlExecutor for IndexDb {
    fn execute(&self, _: SqlStatement) -> SqlFuture<'_, u64> {
        panic!("claim statements must return the key")
    }

    fn query(&self, statement: SqlStatement) -> SqlFuture<'_, Vec<SqlRow>> {
        self.queries.lock().expect("query record").push(statement);
        Box::pin(ready(
            self.replies
                .lock()
                .expect("replies")
                .pop_front()
                .expect("expected query"),
        ))
    }

    fn transaction(&self, _: Vec<SqlStatement>) -> SqlFuture<'_, Vec<u64>> {
        panic!("reservation checks and writes run in one statement")
    }
}

fn claim() -> IndexClaim<'static> {
    IndexClaim {
        key: KEY,
        scope: "scope",
        name: "agent",
        model: "",
        created_ms: 100,
        token: "first-claim",
        max_instances: 3,
    }
}

fn row() -> Vec<SqlRow> {
    vec![SqlRow::new(vec![SqlValue::Text(KEY.into())])]
}

fn accepted() -> InstanceInfo {
    InstanceInfo {
        name: "agent".into(),
        model: "resolved".into(),
        created_unix_ms: 101,
        ..Default::default()
    }
}

#[valtron_test]
async fn client_construction_failure_leaves_no_reservation() {
    let db = IndexDb::new([]);
    let error = claim()
        .create(
            &db,
            || Err::<(), _>(AgentRpcError::Config("missing binding".into()).into()),
            |()| ready(Ok(accepted())),
        )
        .await
        .expect_err("client setup failed");
    assert!(matches!(error.current_context(), AgentRpcError::Config(_)));
    assert_eq!(db.calls(), [] as [String; 0]);
}

#[valtron_test]
async fn a_reservation_storage_failure_is_not_a_duplicate() {
    for replies in [
        vec![Err(SqlError::Conflict)],
        vec![Ok(Vec::new()), Err(SqlError::Conflict)],
        vec![Ok(vec![SqlRow::new(vec![SqlValue::Integer(0)])])],
        vec![Ok(Vec::new()), Ok(vec![SqlRow::new(vec![SqlValue::Null])])],
    ] {
        let db = IndexDb::new(replies);
        let error = claim()
            .create(
                &db,
                || Ok(()),
                |()| -> std::future::Ready<_> { panic!("a failed claim cannot dispatch") },
            )
            .await
            .expect_err("storage failed");
        assert!(matches!(error.current_context(), AgentRpcError::Storage(_)));
    }
}

#[valtron_test]
async fn a_zero_row_reservation_distinguishes_duplicate_from_limit() {
    for (existing, expected) in [
        (row(), AgentRpcError::InstanceExists("agent".into())),
        (Vec::new(), AgentRpcError::InstanceLimit(3)),
    ] {
        let db = IndexDb::new([Ok(Vec::new()), Ok(existing)]);
        let error = claim()
            .create(
                &db,
                || Ok(()),
                |()| -> std::future::Ready<_> { panic!("an absent reservation cannot dispatch") },
            )
            .await
            .expect_err("no row inserted");
        assert_eq!(error.current_context(), &expected);
        assert!(db.calls()[0].contains("WHERE (SELECT COUNT(*)"));
        assert!(db.calls()[0].contains("ON CONFLICT (object_key) DO NOTHING"));
    }
}

#[valtron_test]
async fn a_rejection_releases_the_name_and_allows_a_retry() {
    let db = IndexDb::new([Ok(row()), Ok(row()), Ok(row()), Ok(row())]);
    let error = claim()
        .create(
            &db,
            || Ok(()),
            |()| {
                ready(Err(CreateFailure::Rejected(
                    AgentRpcError::InvalidArgument("bad model".into()).into(),
                )))
            },
        )
        .await
        .expect_err("the instance rejected the request");
    assert!(matches!(
        error.current_context(),
        AgentRpcError::InvalidArgument(_)
    ));
    assert!(db.calls()[1].starts_with("DELETE"));

    let info = claim()
        .create(&db, || Ok(()), |()| ready(Ok(accepted())))
        .await
        .expect("the next attempt can claim the name");
    assert_eq!(info.model, "resolved");
    assert!(db.calls()[2].starts_with("INSERT"));
    assert!(db.calls()[3].starts_with("UPDATE"));
}

#[valtron_test]
async fn a_failed_rollback_reports_both_errors() {
    let db = IndexDb::new([Ok(row()), Err(SqlError::Conflict)]);
    let error = claim()
        .create(
            &db,
            || Ok(()),
            |()| {
                ready(Err(CreateFailure::Rejected(
                    AgentRpcError::InvalidArgument("bad model".into()).into(),
                )))
            },
        )
        .await
        .expect_err("cleanup failed");
    assert!(matches!(error.current_context(), AgentRpcError::Storage(_)));
    let report = format!("{error:?}");
    assert!(report.contains("release the instance name"));
    assert!(report.contains("bad model"));
}

#[valtron_test]
async fn an_ambiguous_reply_does_not_release_the_reservation() {
    let db = IndexDb::new([Ok(row()), Ok(Vec::new()), Ok(row())]);
    let error = claim()
        .create(
            &db,
            || Ok(()),
            |()| {
                ready(Err(CreateFailure::Unconfirmed(
                    AgentRpcError::Transport("response lost".into()).into(),
                )))
            },
        )
        .await
        .expect_err("the reply was lost");
    assert!(matches!(
        error.current_context(),
        AgentRpcError::Transport(_)
    ));
    assert_eq!(db.calls().len(), 1);

    let retry = IndexClaim {
        token: "retry-after-loss",
        ..claim()
    };
    let duplicate = retry
        .create(
            &db,
            || Ok(()),
            |()| -> std::future::Ready<_> {
                panic!("the same name cannot create another instance")
            },
        )
        .await
        .expect_err("the original attempt still owns the name");
    assert_eq!(
        duplicate.current_context(),
        &AgentRpcError::InstanceExists("agent".into())
    );
}

#[valtron_test]
async fn an_update_failure_does_not_remove_an_accepted_instance() {
    for reply in [Err(SqlError::Conflict), Ok(Vec::new())] {
        let db = IndexDb::new([Ok(row()), reply]);
        let error = claim()
            .create(&db, || Ok(()), |()| ready(Ok(accepted())))
            .await
            .expect_err("update failed");
        assert!(matches!(error.current_context(), AgentRpcError::Storage(_)));
        assert_eq!(db.calls().len(), 2);
        assert!(db.calls()[1].starts_with("UPDATE"));
    }
}

#[valtron_test]
async fn a_replaced_reservation_is_protected_even_at_the_same_time() {
    let db = IndexDb::new([Ok(row()), Ok(Vec::new()), Ok(row()), Ok(row())]);
    let first = claim();
    let error = first
        .create(
            &db,
            || Ok(()),
            |()| {
                ready(Err(CreateFailure::Rejected(
                    AgentRpcError::InvalidArgument("bad model".into()).into(),
                )))
            },
        )
        .await
        .expect_err("a different reservation must not be deleted");
    assert!(error
        .to_string()
        .contains("the rejected instance reservation is absent"));

    let replacement = IndexClaim {
        token: "replacement-claim",
        ..first
    };
    replacement
        .create(&db, || Ok(()), |()| ready(Ok(accepted())))
        .await
        .expect("the same clock value is safe for a different attempt");
    let queries = db.queries.lock().expect("query record");
    assert!(queries[1].sql.contains("claim_token = ?"));
    assert_eq!(
        queries[1].params.last(),
        Some(&SqlValue::Text("first-claim".into()))
    );
    assert!(queries[3].sql.contains("claim_token = ?"));
    assert_eq!(
        queries[3].params.last(),
        Some(&SqlValue::Text("replacement-claim".into()))
    );
}

#[valtron_test]
async fn accepted_metadata_outside_the_index_integer_range_is_rejected() {
    for info in [
        InstanceInfo {
            created_unix_ms: u64::MAX,
            ..accepted()
        },
        InstanceInfo {
            turns: u64::MAX,
            ..accepted()
        },
    ] {
        let db = IndexDb::new([Ok(row())]);
        let error = claim()
            .create(&db, || Ok(()), |()| ready(Ok(info)))
            .await
            .expect_err("metadata exceeds the index range");
        assert!(matches!(error.current_context(), AgentRpcError::Storage(_)));
        assert_eq!(db.calls().len(), 1);
    }
}
