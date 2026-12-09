//! The one Durable Object (DO) named `index` that holds the Worker-wide list.
//!
//! The keys are `sbx:<id>` with the JSON `SandboxInfo`. It serves three
//! internal paths: `PUT /index/<id>`, `DELETE /index/<id>` and the `List` remote
//! procedure call (RPC) path. The truth is each sandbox DO's own record; this
//! DO is a view.

use std::str::FromStr;

use foundation_compact::SendWrapper;

use crate::shared::cloudflare::SandboxIndex;
use crate::shared::control::SandboxInfo;
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::ids::{SandboxId, SlaveName};
use crate::shared::limits::SandboxLimits;
use crate::shared::rpc::messages::ListResponse;
use crate::shared::BoxFuture;

use super::{connect_error_response, read_bounded_body, INDEX_BINDING, INDEX_PREFIX, LIST_PATH};

const RECORD_PREFIX: &str = "sbx:";

/// One worker error of the index call as a sandbox error.
fn index_error(error: &worker::Error) -> foundation_errstacks::ErrorTrace<SandboxError> {
    SandboxError::Io {
        op: "index".to_string(),
        message: error.to_string(),
    }
    .into()
}

/// The sandbox index behavior that a Durable Object exports.
pub struct SandboxIndexObject {
    state: worker::State,
    limits: SandboxLimits,
}

impl SandboxIndexObject {
    /// Use the Durable Object state and the exporting Worker's limits.
    #[must_use]
    pub fn new(state: worker::State, limits: SandboxLimits) -> Self {
        Self { state, limits }
    }

    /// Handle a request to the index.
    ///
    /// # Errors
    /// Returns an error when the Worker cannot read or write the record or response.
    pub async fn fetch(&self, mut request: worker::Request) -> worker::Result<worker::Response> {
        let path = request.path();
        let limit = self.limits.max_message_bytes;
        if let Some(tail) = path.strip_prefix(INDEX_PREFIX) {
            let id = match SandboxId::from_str(tail) {
                Ok(id) => id,
                Err(error) => return self.error_response(&request, error),
            };
            return match request.method() {
                worker::Method::Put => {
                    let body = match read_bounded_body(&mut request, limit).await {
                        Ok(body) => body,
                        Err(error) => {
                            return self.error_response(&request, error.current_context().clone())
                        }
                    };
                    let info = match serde_json::from_slice::<SandboxInfo>(&body) {
                        Ok(info) => info,
                        Err(error) => {
                            return self.error_response(
                                &request,
                                SandboxError::InvalidSpec {
                                    field: "sandbox_info".to_string(),
                                    reason: error.to_string(),
                                },
                            )
                        }
                    };
                    if info.id != id.as_str() {
                        return self.error_response(
                            &request,
                            SandboxError::InvalidSpec {
                                field: "sandbox_info.id".to_string(),
                                reason: "the record identifier differs from the index path"
                                    .to_string(),
                            },
                        );
                    }
                    let name = match info.name() {
                        Ok(name) => name,
                        Err(error) => {
                            return self.error_response(&request, error.current_context().clone());
                        }
                    };
                    let key = format!("{RECORD_PREFIX}{id}");
                    if let Some(name) = name {
                        if !self.put_named(key, info, name.clone()).await? {
                            return self.error_response(
                                &request,
                                SandboxError::NameConflict { name: name.into() },
                            );
                        }
                    } else {
                        self.state.storage().put(&key, &info).await?;
                    }
                    worker::Response::empty()
                }
                worker::Method::Delete => {
                    self.state
                        .storage()
                        .delete(&format!("{RECORD_PREFIX}{id}"))
                        .await?;
                    worker::Response::empty()
                }
                _ => self.error_response(
                    &request,
                    SandboxError::NotFound {
                        what: "method".to_string(),
                    },
                ),
            };
        }
        if path == LIST_PATH {
            let response = self.list().await?;
            return worker::Response::from_json(&response);
        }
        self.error_response(
            &request,
            SandboxError::NotFound {
                what: "method".to_string(),
            },
        )
    }

    /// Keep other index requests out while local storage claims the name.
    async fn put_named(
        &self,
        key: String,
        info: SandboxInfo,
        name: SlaveName,
    ) -> worker::Result<bool> {
        let storage = self.state.storage();
        self.state
            .block_concurrency_while(async move {
                let rows = storage
                    .list_with_options(worker::ListOptions::new().prefix(RECORD_PREFIX))
                    .await?;
                for existing in records(&rows)? {
                    let existing_name =
                        existing.name().map_err(super::worker_error_from_sandbox)?;
                    if existing.id != info.id && existing_name.as_ref() == Some(&name) {
                        return Ok(false);
                    }
                }
                storage.put(&key, info).await?;
                Ok(true)
            })
            .await
    }

    fn error_response(
        &self,
        request: &worker::Request,
        error: SandboxError,
    ) -> worker::Result<worker::Response> {
        connect_error_response(request, &[], error, self.limits.max_error_message)
    }

    /// Every entry under the `sbx:` prefix.
    async fn list(&self) -> worker::Result<ListResponse> {
        let storage = self.state.storage();
        let map = storage
            .list_with_options(worker::ListOptions::new().prefix(RECORD_PREFIX))
            .await?;
        Ok(ListResponse {
            sandboxes: records(&map)?,
        })
    }
}

fn records(map: &worker::js_sys::Map) -> worker::Result<Vec<SandboxInfo>> {
    // Read the Map values. Object values cannot read a Map (issue #1125).
    let values = map.values();
    let mut records = Vec::new();
    loop {
        let next = values
            .next()
            .map_err(|error| worker::Error::from(format!("the index list failed: {error:?}")))?;
        if next.done() {
            return Ok(records);
        }
        records.push(
            serde_wasm_bindgen::from_value(next.value())
                .map_err(|error| worker::Error::from(error.to_string()))?,
        );
    }
}

/// [`SandboxIndex`] over the index Durable Object.
///
/// The `CloudflareHost` of one sandbox DO calls it when the record changes.
pub struct WorkerSandboxIndex(SendWrapper<worker::Env>);

impl WorkerSandboxIndex {
    /// An index over the Worker environment.
    #[must_use]
    pub fn new(env: worker::Env) -> Self {
        Self(SendWrapper::new(env))
    }

    /// Sends one internal request to the index DO.
    fn send(
        &self,
        method: worker::Method,
        path: String,
        body: Option<Vec<u8>>,
        name: Option<SlaveName>,
    ) -> BoxFuture<'_, SandboxResult<()>> {
        Box::pin(SendWrapper::new(async move {
            let namespace = self
                .0
                .durable_object(INDEX_BINDING)
                .map_err(|error| index_error(&error))?;
            let stub = namespace
                .get_by_name("index")
                .map_err(|error| index_error(&error))?;
            let init = worker::RequestInit::new();
            let mut init = init;
            init.with_method(method);
            if let Some(body) = body {
                let array = worker::js_sys::Uint8Array::from(body.as_slice());
                init.with_body(Some(worker::wasm_bindgen::JsValue::from(array)));
            }
            let url = format!("https://index.rpc{path}");
            let request =
                worker::Request::new_with_init(&url, &init).map_err(|error| index_error(&error))?;
            let response = stub
                .fetch_with_request(request)
                .await
                .map_err(|error| index_error(&error))?;
            let status = response.status_code();
            if (200..300).contains(&status) {
                Ok(())
            } else if let (409, Some(name)) = (status, name) {
                Err(SandboxError::NameConflict { name: name.into() }.into())
            } else {
                Err(SandboxError::Io {
                    op: "index".to_string(),
                    message: format!("the index answered status {status}"),
                }
                .into())
            }
        }))
    }
}

impl SandboxIndex for WorkerSandboxIndex {
    fn put(&self, info: SandboxInfo) -> BoxFuture<'_, SandboxResult<()>> {
        let name = match info.name() {
            Ok(name) => name,
            Err(error) => return Box::pin(std::future::ready(Err(error))),
        };
        let body = match serde_json::to_vec(&info) {
            Ok(body) => body,
            Err(error) => {
                return Box::pin(async move {
                    Err(SandboxError::Io {
                        op: "index".to_string(),
                        message: error.to_string(),
                    }
                    .into())
                })
            }
        };
        let path = format!("{INDEX_PREFIX}{}", info.id);
        self.send(worker::Method::Put, path, Some(body), name)
    }

    fn remove(&self, id: &SandboxId) -> BoxFuture<'_, SandboxResult<()>> {
        self.send(
            worker::Method::Delete,
            format!("{INDEX_PREFIX}{id}"),
            None,
            None,
        )
    }
}
