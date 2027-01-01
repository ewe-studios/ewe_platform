//! External system stubs for D1 session acceptance tests.

use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use foundation_cloudflare_ext::d1_sessions::{
    D1BatchResult, D1SessionError, D1SessionFactory, D1SessionHandle,
};

#[derive(Default)]
struct D1StubState {
    committed_statements: Vec<String>,
    opened_constraints: Vec<String>,
    next_bookmark_seq: u64,
}

/// In-memory stub for a Cloudflare D1 database binding.
#[derive(Clone, Default)]
pub struct D1BindingStub {
    state: Arc<Mutex<D1StubState>>,
}

impl D1BindingStub {
    /// Create a fresh in-memory D1 binding stub.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Return all constraints or bookmarks passed to `with_session`.
    #[must_use]
    pub fn opened_constraints(&self) -> Vec<String> {
        self.state
            .lock()
            .expect("d1 stub lock")
            .opened_constraints
            .clone()
    }

    /// Return all SQL statements committed across atomic batches.
    #[must_use]
    pub fn committed_statements(&self) -> Vec<String> {
        self.state
            .lock()
            .expect("d1 stub lock")
            .committed_statements
            .clone()
    }
}

impl D1SessionFactory for D1BindingStub {
    fn with_session(&self, constraint_or_bookmark: &str) -> Arc<dyn D1SessionHandle> {
        let mut guard = self.state.lock().expect("d1 stub lock");
        guard
            .opened_constraints
            .push(constraint_or_bookmark.to_string());
        let initial_bookmark = if constraint_or_bookmark.starts_with("bm-") {
            Some(constraint_or_bookmark.to_string())
        } else {
            None
        };
        Arc::new(D1SessionStub {
            state: Arc::clone(&self.state),
            opened_with: constraint_or_bookmark.to_string(),
            bookmark: Mutex::new(initial_bookmark),
        })
    }
}

/// In-memory stub for an open Cloudflare D1 session.
pub struct D1SessionStub {
    state: Arc<Mutex<D1StubState>>,
    opened_with: String,
    bookmark: Mutex<Option<String>>,
}

#[async_trait]
impl D1SessionHandle for D1SessionStub {
    fn opened_with(&self) -> &str {
        &self.opened_with
    }

    fn get_bookmark(&self) -> Option<String> {
        self.bookmark.lock().expect("bookmark lock").clone()
    }

    async fn batch(&self, statements: &[String]) -> Result<D1BatchResult, D1SessionError> {
        // Validate every statement before mutating state to preserve atomicity.
        for sql in statements {
            if sql.trim().is_empty() || sql.to_ascii_uppercase().contains("FAIL") {
                return Err(D1SessionError::BatchFailed(format!(
                    "statement failed: {sql}"
                )));
            }
        }

        let mut guard = self.state.lock().expect("d1 stub lock");
        guard.committed_statements.extend(statements.iter().cloned());
        guard.next_bookmark_seq += 1;
        let next_bookmark = format!("bm-{}", guard.next_bookmark_seq);
        drop(guard);

        *self.bookmark.lock().expect("bookmark lock") = Some(next_bookmark.clone());
        Ok(D1BatchResult {
            statements_run: statements.len(),
            bookmark: Some(next_bookmark),
        })
    }
}
