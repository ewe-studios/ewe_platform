//! Shared test infrastructure for `agentic_v2` acceptance specifications.

use foundation_ai::agentic_v2::{
    AgenticContext, AgenticKvStore, AgenticStreamStore, ConversationKind, ConversationSpec,
    MemoryCompactionConfig, ToolActionRegistry, ToolDescriptor, TurnDeadlinesConfig, VfsReadAction,
    VfsWriteAction,
};
use foundation_ai::types::{ModelId, ProviderRouter};
use foundation_auth::authorization::{
    ActionKind, AuthDecision, AuthPrincipal, AuthRequest, Authorizer, AuthzFuture, PrincipalKind,
};
use foundation_compact::crypto::{
    ActorPublicKey, RequestSignature, SignatureVerifier, SigningError,
};
use foundation_context::{Clock, Ctx};
use foundation_core::durable::promises::shared::{
    ClientConfig, LocalStoreTransport, MemoryPromiseStore, PromiseConfig, PromiseDocument,
    PromisePayload, PromiseTransport,
};
use foundation_core::durable::streams::shared::{
    AppendOutcome, AppendRequest, CreateOutcome, CreateSpec, ReadPage, ReadRequest, StoreError,
    StreamHead, StreamName,
};
use foundation_core::valtron::SimulatedClock;
use foundation_db::MemoryStorage;
use std::collections::BTreeMap;
use std::sync::{Arc, PoisonError, RwLock};
use std::time::Duration;

struct AcceptAllVerifier;

impl SignatureVerifier for AcceptAllVerifier {
    fn verify(
        &self,
        _public_key: &ActorPublicKey,
        _message: &[u8],
        _signature: &RequestSignature,
    ) -> Result<(), SigningError> {
        Ok(())
    }
}

/// Configurable live authorizer used by the `agentic_v2` acceptance driver.
#[derive(Default)]
pub struct ConfigurableAuthorizer {
    overrides: RwLock<BTreeMap<String, AuthDecision>>,
}

impl ConfigurableAuthorizer {
    /// Creates an authorizer that defaults to `Allow`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the live decision returned for `action_name`.
    pub fn set_decision(&self, action_name: &str, decision: AuthDecision) {
        let mut guard = self
            .overrides
            .write()
            .unwrap_or_else(PoisonError::into_inner);
        guard.insert(action_name.to_owned(), decision);
    }
}

impl Authorizer for ConfigurableAuthorizer {
    fn authorize<'a>(&'a self, request: &'a AuthRequest) -> AuthzFuture<'a> {
        let decision = {
            let guard = self
                .overrides
                .read()
                .unwrap_or_else(PoisonError::into_inner);
            guard
                .get(&request.action_name)
                .cloned()
                .unwrap_or(AuthDecision::Allow)
        };
        Box::pin(async move {
            if matches!(decision, AuthDecision::RequireApproval { .. })
                && request.approval_id.is_some()
            {
                return AuthDecision::Allow;
            }
            decision
        })
    }
}

/// Minimal in-memory durable stream store stub for Step 1 acceptance harness wiring.
#[derive(Default)]
pub struct InMemoryAgenticStreamStore;

impl InMemoryAgenticStreamStore {
    /// Creates an empty in-memory stream store stub.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl AgenticStreamStore for InMemoryAgenticStreamStore {
    fn create(
        &self,
        _name: StreamName,
        _spec: CreateSpec,
    ) -> foundation_ai::agentic_v2::context::StreamStoreFuture<'_, CreateOutcome> {
        Box::pin(async move { Err(StoreError::NotFound) })
    }

    fn head<'a>(
        &'a self,
        _name: &'a StreamName,
    ) -> foundation_ai::agentic_v2::context::StreamStoreFuture<'a, StreamHead> {
        Box::pin(async move { Err(StoreError::NotFound) })
    }

    fn append<'a>(
        &'a self,
        _name: &'a StreamName,
        _req: AppendRequest,
    ) -> foundation_ai::agentic_v2::context::StreamStoreFuture<'a, AppendOutcome> {
        Box::pin(async move { Err(StoreError::NotFound) })
    }

    fn read<'a>(
        &'a self,
        _name: &'a StreamName,
        _req: ReadRequest,
    ) -> foundation_ai::agentic_v2::context::StreamStoreFuture<'a, ReadPage> {
        Box::pin(async move { Err(StoreError::NotFound) })
    }
}

/// Shared host harness bundling `Ctx`, `AgenticContext`, and test handles.
pub struct TestHostEnv {
    pub ctx: Ctx,
    pub clock: Arc<SimulatedClock>,
    pub authorizer: Arc<ConfigurableAuthorizer>,
}

impl TestHostEnv {
    /// Builds a fresh deterministic host environment with injected `AgenticContext`.
    #[must_use]
    pub fn new() -> Self {
        let clock = Arc::new(SimulatedClock::new(Duration::from_secs(1_700_000_000)));
        let base_ctx = Ctx::with_seed(Arc::clone(&clock) as Arc<dyn Clock>, 42);
        let promise_store = Arc::new(MemoryPromiseStore::new(
            &base_ctx,
            Arc::new(AcceptAllVerifier),
            PromiseConfig::default(),
        ));
        let promise_transport: Arc<dyn PromiseTransport> =
            Arc::new(LocalStoreTransport::new(promise_store));
        let client_config = ClientConfig::default();
        let streams: Arc<dyn AgenticStreamStore> = Arc::new(InMemoryAgenticStreamStore::new());
        let router = Arc::new(ProviderRouter::builder().build());
        let kv: Arc<dyn AgenticKvStore> = Arc::new(MemoryStorage::new());
        let authorizer = Arc::new(ConfigurableAuthorizer::new());
        let tools = Arc::new(ToolActionRegistry::new());

        let agentic_ctx = AgenticContext {
            promise_transport,
            client_config,
            streams,
            router,
            kv,
            authorizer: Arc::clone(&authorizer) as Arc<dyn Authorizer>,
            tools: Arc::clone(&tools),
            vfs_factory: None,
        };

        base_ctx.store(agentic_ctx);
        Self {
            ctx: base_ctx,
            clock,
            authorizer,
        }
    }

    /// Builds a second host `Ctx` sharing the same durable stores to simulate cross-host resurrection.
    #[must_use]
    pub fn clone_as_second_host(&self) -> Ctx {
        let agentic_ctx = AgenticContext::from_ctx(&self.ctx)
            .expect("AgenticContext registered")
            .as_ref()
            .clone();
        let host_b = Ctx::with_seed(Arc::clone(&self.clock) as Arc<dyn Clock>, 99);
        host_b.store(agentic_ctx);
        host_b
    }
}

impl Default for TestHostEnv {
    fn default() -> Self {
        Self::new()
    }
}

/// Builds a `Human` test principal for `subject`.
#[must_use]
pub fn human(subject: &str) -> AuthPrincipal {
    AuthPrincipal::new(PrincipalKind::Human, subject)
}

/// Builds an empty JSON [`PromisePayload`].
#[must_use]
pub fn empty_json_payload() -> PromisePayload {
    PromisePayload::Json {
        value: serde_json::json!({}),
        metadata: BTreeMap::new(),
    }
}

/// Builds default `ToolDescriptor`s for VFS read and write.
#[must_use]
pub fn default_vfs_tool_descriptors(scope: Option<&str>) -> Vec<ToolDescriptor> {
    let mut read_desc = ToolDescriptor::from_action(&VfsReadAction::new());
    read_desc.scope = scope.map(str::to_owned);
    let mut write_desc = ToolDescriptor::from_action(&VfsWriteAction::new());
    write_desc.scope = scope.map(str::to_owned);
    vec![read_desc, write_desc]
}

/// Builds a valid [`ConversationSpec`] for acceptance tests.
#[must_use]
pub fn sample_conversation_spec(
    session_id: &str,
    conversation_id: &str,
    scope: Option<&str>,
    tools: Vec<ToolDescriptor>,
) -> ConversationSpec {
    ConversationSpec {
        conversation_id: Some(conversation_id.to_owned()),
        session_id: session_id.to_owned(),
        kind: ConversationKind::Main,
        parent_conversation_id: None,
        model: ModelId::from("mock-model"),
        memory_model: None,
        system_prompt_doc: PromiseDocument::None,
        granted_tools: tools,
        vfs_scope: scope.map(str::to_owned),
        deadlines: TurnDeadlinesConfig::default(),
        compaction: MemoryCompactionConfig::default(),
        rolling_window_limit: 10,
    }
}

/// Builds an `AuthDecision::RequireApproval` fixture decision.
#[must_use]
pub fn require_approval(target_scope: &str, expires_at_ms: u64) -> AuthDecision {
    AuthDecision::RequireApproval {
        target_scope: target_scope.to_owned(),
        reason: String::from("human approval required"),
        expires_at_ms,
    }
}

/// Helper to build a `CapabilityRule` for escalation scenarios.
#[must_use]
pub fn write_capability_rule(
    action_pattern: &str,
) -> foundation_auth::authorization::CapabilityRule {
    foundation_auth::authorization::CapabilityRule::new(
        action_pattern,
        vec![ActionKind::Write],
        AuthDecision::Allow,
    )
}
