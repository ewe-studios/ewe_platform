//! Cloudflare Workers `wasm32` bindings for [`crate::d1_sessions`].

use std::sync::Arc;

use async_trait::async_trait;
use foundation_compact::SendWrapper;
use foundation_db::wasm::bindgen::{D1Database, D1DatabaseSession};
use js_sys::{Array, Object, Reflect};
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;

use crate::d1_sessions::{D1BatchResult, D1SessionError, D1SessionFactory, D1SessionHandle};

/// Cloudflare Workers [`D1SessionFactory`] backed by `foundation_db`'s [`D1Database`].
#[derive(Clone)]
pub struct CfD1Binding {
    db: Arc<D1Database>,
}

impl CfD1Binding {
    /// Wrap a Cloudflare [`D1Database`] binding.
    #[must_use]
    pub fn new(db: Arc<D1Database>) -> Self {
        Self { db }
    }
}

impl D1SessionFactory for CfD1Binding {
    fn with_session(&self, constraint_or_bookmark: &str) -> Arc<dyn D1SessionHandle> {
        let session = Arc::new(self.db.with_session(Some(constraint_or_bookmark)));
        Arc::new(CfD1Session {
            opened_with: constraint_or_bookmark.to_string(),
            session,
        })
    }
}

/// Cloudflare Workers [`D1SessionHandle`] backed by [`D1DatabaseSession`].
pub struct CfD1Session {
    opened_with: String,
    session: Arc<D1DatabaseSession>,
}

#[async_trait]
impl D1SessionHandle for CfD1Session {
    fn opened_with(&self) -> &str {
        &self.opened_with
    }

    fn get_bookmark(&self) -> Option<String> {
        self.session.get_bookmark()
    }

    async fn batch(&self, statements: &[String]) -> Result<D1BatchResult, D1SessionError> {
        let session = Arc::clone(&self.session);
        let owned: Vec<String> = statements.to_vec();
        SendWrapper::new(async move {
            let batch = Array::new();
            for sql in &owned {
                let prepared = session.prepare(sql);
                batch.push(&prepared.into());
            }
            let result = JsFuture::from(session.batch(batch))
                .await
                .map_err(|err| D1SessionError::BatchFailed(format!("{err:?}")))?;

            if let Some(results) = result.dyn_ref::<Array>() {
                for index in 0..results.length() {
                    let item = results.get(index);
                    if let Some(obj) = item.dyn_ref::<Object>() {
                        if let Ok(success) = Reflect::get(obj, &"success".into()) {
                            if success.as_bool() == Some(false) {
                                return Err(D1SessionError::BatchFailed(
                                    "D1 session batch statement failed".to_string(),
                                ));
                            }
                        }
                    }
                }
            }

            Ok(D1BatchResult {
                statements_run: owned.len(),
                bookmark: session.get_bookmark(),
            })
        })
        .await
    }
}
