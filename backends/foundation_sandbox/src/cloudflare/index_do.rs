//! The one Durable Object (DO) named `index` that holds the Worker-wide list.
//!
//! The keys are `sbx:<id>` with the JSON `SandboxInfo`. It serves three
//! internal paths: `PUT /index/<id>`, `DELETE /index/<id>` and the `List` remote
//! procedure call (RPC) path. The truth is each sandbox DO's own record; this
//! DO is a view.

use std::str::FromStr;

use foundation_compact::SendWrapper;
use foundation_connectrpc::{CancelSignal, ConnectResult, Request, Response, RpcCtx};
use foundation_context::Ctx;
use std::sync::Arc;

use super::http::{simple_request, worker_response};
use crate::host_client::{HostIdentity, HOST_IDENTITY_BINDING};
use crate::shared::cloudflare::control::dispatch_streaming;
use crate::shared::cloudflare::workload::{preflight, resolve_workload_name};
use crate::shared::guest_deploy::{WorkloadKind, WorkloadPreflight, WorkloadRequirements};
use crate::shared::rpc::{register_sandbox_service, SandboxService};

use crate::shared::cloudflare::SandboxIndex;
use crate::shared::control::SandboxInfo;
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::ids::{SandboxId, SlaveName};
use crate::shared::limits::SandboxLimits;
use crate::shared::rpc::messages::ListResponse;
use crate::shared::BoxFuture;

use super::{connect_error_response, read_bounded_body, INDEX_BINDING, INDEX_PREFIX, LIST_PATH};

pub(super) mod history;
mod worker_cleanup;

const RECORD_PREFIX: &str = "sbx:";
const WORKLOAD_PREFLIGHT_PATH: &str = "/ewe.sandbox.control.v1.SandboxService/WorkloadPreflight";

/// Compare the selected generation before replacing its index entry.
#[derive(serde::Serialize, serde::Deserialize)]
struct PromoteWorkload {
    expected: Option<SandboxId>,
    candidate: SandboxInfo,
}

struct WorkloadPreflightService {
    env: SendWrapper<worker::Env>,
    records: ListResponse,
    runtime: Option<crate::shared::guest_deploy::CloudflareProgramRuntime>,
    limits: SandboxLimits,
}

impl SandboxService for WorkloadPreflightService {
    async fn workload_preflight(
        &self,
        _ctx: RpcCtx,
        request: Request<WorkloadRequirements>,
    ) -> ConnectResult<Response<WorkloadPreflight>> {
        let requirements = request.into_message();
        let answer = SendWrapper::new(async {
            let WorkloadKind::Worker { .. } = &requirements.kind else {
                return preflight(
                    &requirements,
                    &self.records.sandboxes,
                    self.runtime.as_ref(),
                );
            };
            super::personal_host_binding(&self.env)
                .map_err(|_| SandboxError::HostNotConfigured)?
                .ok_or(SandboxError::HostNotConfigured)?;
            resolve_workload_name(&requirements, &self.records.sandboxes, None)
        })
        .await;
        answer.map(Response::new).map_err(|error| {
            error
                .current_context()
                .to_connect(self.limits.max_error_message)
                .into()
        })
    }
}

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
    ctx: Ctx,
    writes: Arc<futures::lock::Mutex<()>>,
    env: worker::Env,
}

impl SandboxIndexObject {
    /// Use the Durable Object state and the exporting Worker's limits.
    #[must_use]
    pub fn new(state: worker::State, limits: SandboxLimits, ctx: Ctx, env: worker::Env) -> Self {
        Self {
            state,
            limits,
            ctx,
            env,
            writes: Arc::new(futures::lock::Mutex::new(())),
        }
    }

    /// Handle a request to the index.
    ///
    /// # Errors
    /// Returns an error when the Worker cannot read or write the record or response.
    pub async fn fetch(&self, mut request: worker::Request) -> worker::Result<worker::Response> {
        super::verified_worker_binding(&self.env)?;
        let path = request.path();
        let limit = self.limits.max_message_bytes;
        if let Some(tail) = path.strip_prefix(worker_cleanup::MUTATION_PATH) {
            let id = match tail.parse() {
                Ok(id) => id,
                Err(error) => return self.error_response(&request, error),
            };
            return self.mutate_worker_publication(request, id).await;
        }
        if path == history::ACTION_PATH {
            return self.dispatch_task_action(request).await;
        }
        if path == history::MUTATION_PATH {
            return self.mutate_history(request).await;
        }
        if history::is_history_path(&path) {
            return self.history_rpc(request).await;
        }
        if matches!(
            path.as_str(),
            worker_cleanup::CLAIM_PATH | worker_cleanup::ACK_PATH
        ) {
            return self.worker_cleanup_rpc(request).await;
        }
        if let Some(tail) = path.strip_prefix(super::CLASS_ROUTE_PREFIX) {
            let id = match SandboxId::from_str(tail) {
                Ok(id) => id,
                Err(error) => return self.error_response(&request, error),
            };
            let key = format!("alternate:{id}");
            let storage = self.state.storage();
            let keyed = format!("accepted-class:{id}");
            let status = match request.method() {
                worker::Method::Get => {
                    let accepted = storage.get::<bool>(&keyed).await?;
                    if accepted.unwrap_or(storage.get::<bool>(&key).await?.unwrap_or(false)) {
                        204
                    } else {
                        404
                    }
                }
                worker::Method::Put => {
                    let _write = self.writes.lock().await;
                    if let Some(value) = request.headers().get("ewe-create-class")? {
                        let alternate = match value.as_str() {
                            "SANDBOX" => false,
                            "SANDBOX_ALTERNATE" => true,
                            _ => return Ok(worker::Response::empty()?.with_status(400)),
                        };
                        let status = if let Some(saved) = storage.get::<bool>(&keyed).await? {
                            if saved == alternate {
                                204
                            } else {
                                409
                            }
                        } else if storage.get::<bool>(&key).await?.is_some()
                            || storage
                                .get::<SandboxInfo>(&format!("{RECORD_PREFIX}{id}"))
                                .await?
                                .is_some()
                        {
                            409
                        } else {
                            storage.put(&keyed, alternate).await?;
                            204
                        };
                        return Ok(worker::Response::empty()?.with_status(status));
                    }
                    if storage.get::<bool>(&keyed).await?.is_some()
                        || storage.get::<bool>(&key).await?.is_some()
                        || storage
                            .get::<SandboxInfo>(&format!("{RECORD_PREFIX}{id}"))
                            .await?
                            .is_some()
                    {
                        409
                    } else {
                        storage.put(&key, true).await?;
                        204
                    }
                }
                _ => 405,
            };
            return Ok(worker::Response::empty()?.with_status(status));
        }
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
                            return self.error_response(&request, error.current_context().clone());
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
                            );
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
                        let _write = self.writes.lock().await;
                        self.state.storage().put(&key, &info).await?;
                    }
                    worker::Response::empty()
                }
                worker::Method::Post => self.select_candidate(request, id).await,
                worker::Method::Delete => {
                    let _write = self.writes.lock().await;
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
        if path == WORKLOAD_PREFLIGHT_PATH {
            return self.workload_preflight(request).await;
        }
        if path == LIST_PATH {
            use crate::shared::control::history::RemoteOutcome;

            if let Err(error) = self.list_history(&request, RemoteOutcome::Begin).await {
                return self.error_response(&request, error.current_context().clone());
            }
            let mut response = self.list().await?;
            if super::sandbox_do::personal_access(&self.env)
                && !request
                    .headers()
                    .has(crate::shared::cloudflare::workload::WORKLOAD_OWNER_HEADER)?
            {
                response.sandboxes.retain(|sandbox| {
                    !sandbox.labels.contains_key(
                        crate::shared::cloudflare::accepted_create::ACCEPTED_CREATE_LABEL,
                    )
                });
            }
            let count = response.sandboxes.len() as u64;
            let outcome =
                RemoteOutcome::Verified(Some(crate::shared::task_history::TaskEvidence::Listed {
                    count,
                }));
            if let Err(error) = self.list_history(&request, outcome).await {
                return self.error_response(&request, error.current_context().clone());
            }
            return worker::Response::from_json(&response);
        }
        self.error_response(
            &request,
            SandboxError::NotFound {
                what: "method".to_string(),
            },
        )
    }

    async fn select_candidate(
        &self,
        mut request: worker::Request,
        id: SandboxId,
    ) -> worker::Result<worker::Response> {
        let body = match read_bounded_body(&mut request, self.limits.max_message_bytes).await {
            Ok(body) => body,
            Err(error) => {
                return self.error_response(&request, error.current_context().clone());
            }
        };
        let change: PromoteWorkload = match serde_json::from_slice(&body) {
            Ok(change) => change,
            Err(error) => {
                return self.error_response(
                    &request,
                    SandboxError::InvalidSpec {
                        field: "workload_selection".into(),
                        reason: error.to_string(),
                    },
                );
            }
        };
        let name = change
            .candidate
            .name()
            .map_err(super::worker_error_from_sandbox)?;
        let Some(name) = name.filter(|_| change.candidate.id == id.as_str()) else {
            return self.error_response(
                &request,
                SandboxError::InvalidSpec {
                    field: "workload_selection".into(),
                    reason: "the ready candidate must have a name and match the path".into(),
                },
            );
        };
        if !self.promote(change, name.clone()).await? {
            return self.error_response(&request, SandboxError::NameConflict { name: name.into() });
        }
        worker::Response::empty()
    }

    async fn workload_preflight(
        &self,
        mut request: worker::Request,
    ) -> worker::Result<worker::Response> {
        let body = match read_bounded_body(&mut request, self.limits.max_message_bytes).await {
            Ok(body) => body,
            Err(error) => {
                return self.error_response(&request, error.current_context().clone());
            }
        };
        let mut router = foundation_connectrpc::Router::new();
        register_sandbox_service(
            &mut router,
            Arc::new(WorkloadPreflightService {
                env: SendWrapper::new(self.env.clone()),
                records: self.list().await?,
                runtime: super::program_runtime(&self.env)?,
                limits: self.limits.clone(),
            }),
        );
        let response = dispatch_streaming(
            self.ctx.clone(),
            &router.into_handler(),
            simple_request(&request, &body)?,
            1,
            None,
            CancelSignal::default(),
        )
        .await;
        worker_response(response)
    }

    /// Keep other index requests out while local storage claims the name.
    async fn put_named(
        &self,
        key: String,
        info: SandboxInfo,
        name: SlaveName,
    ) -> worker::Result<bool> {
        let _write = self.writes.lock().await;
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

    async fn promote(&self, change: PromoteWorkload, name: SlaveName) -> worker::Result<bool> {
        use crate::shared::spec::{HOST_SLAVE_NAME_LABEL, SANDBOX_NAME_LABEL};
        let _write = self.writes.lock().await;
        let storage = self.state.storage();
        self.state
            .block_concurrency_while(async move {
                let rows = storage
                    .list_with_options(worker::ListOptions::new().prefix(RECORD_PREFIX))
                    .await?;
                if change.candidate.driver == crate::shared::ids::DriverId::CloudflareWorker
                    && !worker_cleanup::reservation(&storage, &name, &change.candidate.id)
                        .await?
                        .is_some_and(|saved| saved.can_select(&change.candidate))
                {
                    return Ok(false);
                }
                let mut retired = None;
                let mut update = std::collections::BTreeMap::new();
                for mut existing in records(&rows)? {
                    let existing_name =
                        existing.name().map_err(super::worker_error_from_sandbox)?;
                    if existing_name.as_ref() != Some(&name) {
                        continue;
                    }
                    if existing.id == change.candidate.id {
                        return Ok(true);
                    }
                    if change.expected.as_ref().map(SandboxId::as_str) != Some(existing.id.as_str())
                    {
                        return Ok(false);
                    }
                    if let Some(mut saved) =
                        worker_cleanup::reservation(&storage, &name, &existing.id).await?
                    {
                        saved.retire();
                        retired = Some((worker_cleanup::key(&name, &existing.id), saved));
                    }
                    existing.labels.remove(SANDBOX_NAME_LABEL);
                    existing.labels.remove(HOST_SLAVE_NAME_LABEL);
                    update.insert(format!("{RECORD_PREFIX}{}", existing.id), existing);
                    break;
                }
                if change.expected.is_some() && update.is_empty() {
                    return Ok(false);
                }
                update.insert(
                    format!("{RECORD_PREFIX}{}", change.candidate.id),
                    change.candidate,
                );
                // The batch API takes an object with enumerable storage keys.
                // The default serializer represents a Rust map as a JS Map.
                let values = worker::js_sys::Object::new();
                for (key, info) in update {
                    let value = serde_wasm_bindgen::to_value(&info)?;
                    worker::js_sys::Reflect::set(&values, &key.into(), &value)
                        .map_err(|error| worker::Error::from(format!("{error:?}")))?;
                }
                if let Some((key, reservation)) = retired {
                    let value = serde_wasm_bindgen::to_value(&reservation)?;
                    worker::js_sys::Reflect::set(&values, &key.into(), &value)
                        .map_err(|error| worker::Error::from(format!("{error:?}")))?;
                }
                storage.put_multiple_raw(values).await?;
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

    pub(super) async fn selected_workload(
        &self,
        name: &SlaveName,
    ) -> SandboxResult<Option<SandboxInfo>> {
        let namespace = self
            .0
            .durable_object(INDEX_BINDING)
            .map_err(|error| index_error(&error))?;
        let stub = namespace
            .get_by_name("index")
            .map_err(|error| index_error(&error))?;
        let mut response = stub
            .fetch_with_str(&format!("https://index.rpc{LIST_PATH}"))
            .await
            .map_err(|error| index_error(&error))?;
        if response.status_code() != 200 {
            return Err(SandboxError::Io {
                op: "read workload selection".into(),
                message: format!(
                    "the project index answered status {}",
                    response.status_code()
                ),
            }
            .into());
        }
        let records: ListResponse = response.json().await.map_err(|error| index_error(&error))?;
        for record in records.sandboxes {
            if record.name()?.as_ref() == Some(name) {
                return Ok(Some(record));
            }
        }
        Ok(None)
    }

    /// Atomically select the ready candidate in this Worker's index.
    pub(super) async fn select_workload(
        &self,
        candidate: SandboxInfo,
        expected: Option<SandboxId>,
    ) -> SandboxResult<()> {
        let name = candidate.name()?;
        let path = format!("{INDEX_PREFIX}{}", candidate.id);
        let bytes = serde_json::to_vec(&PromoteWorkload {
            expected,
            candidate,
        })
        .map_err(|error| SandboxError::Io {
            op: "encode workload selection".into(),
            message: error.to_string(),
        })?;
        self.send(worker::Method::Post, path, Some(bytes), name)
            .await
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
        if info
            .labels
            .contains_key(crate::shared::cloudflare::workload::WORKLOAD_CANDIDATE_LABEL)
        {
            return Box::pin(std::future::ready(Ok(())));
        }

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
                });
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
