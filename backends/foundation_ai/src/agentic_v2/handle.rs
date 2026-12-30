//! Single central capability handle and zero-state scoped sub-handles.

use crate::agentic_v2::context::AgenticStreamStore;
use crate::agentic_v2::descriptor::ToolDescriptor;
use crate::agentic_v2::error::AgenticV2Error;
use foundation_auth::authorization::{AuthPrincipal, Authorizer};
use foundation_context::Ctx;
use foundation_core::durable::promises::shared::{
    ClientConfig, PromiseId, PromisePayload, PromiseTransport,
};
use std::sync::Arc;

/// Central capability boundary gating every external interaction by a conversation.
///
/// Carries caller principal, agent principal, session identity, and live
/// authorizer. Exposes zero raw filesystem, shell, or network handles.
#[derive(Clone)]
pub struct AgenticHandle {
    /// Triggering caller principal.
    pub caller_principal: AuthPrincipal,
    /// Acting agent principal.
    pub agent_principal: AuthPrincipal,
    /// Owning session identifier.
    pub session_id: String,
    /// Owning conversation identifier.
    pub conversation_id: String,
    /// Live authorizer checked right before every execution.
    pub authorizer: Arc<dyn Authorizer>,
    /// Durable promise transport used to execute all tool and child actions.
    pub promise_transport: Arc<dyn PromiseTransport>,
    /// Durable client configuration paired with `promise_transport`.
    pub client_config: ClientConfig,
    /// Durable stream store for turn output and approval requests.
    pub streams: Arc<dyn AgenticStreamStore>,
    /// Optional validated VFS and tool scope assigned to this conversation.
    pub vfs_scope: Option<String>,
    /// Exact validated tool descriptors granted to this conversation.
    pub granted_tools: Vec<ToolDescriptor>,
}

impl AgenticHandle {
    /// Authorizes and runs a durable action to completion within `deadline_ms`.
    ///
    /// Runs live authorization right before execution. Passing `approval_id`
    /// attaches a verified approval on resume without looping.
    ///
    /// # Errors
    ///
    /// Returns [`AgenticV2Error`] on authorization denial, scope violation,
    /// approval mismatch, deadline timeout, or action failure.
    pub async fn call_action(
        &self,
        _ctx: &Ctx,
        _action_name: &str,
        _input: PromisePayload,
        _approval_id: Option<&str>,
        _deadline_ms: u64,
    ) -> Result<PromisePayload, AgenticV2Error> {
        todo!("Story 17 Step 2")
    }

    /// Authorizes and schedules an attached durable child action, returning its promise identifier.
    ///
    /// # Errors
    ///
    /// Returns [`AgenticV2Error`] on authorization denial, scope violation, or scheduling error.
    pub async fn spawn_action(
        &self,
        _ctx: &Ctx,
        _action_name: &str,
        _input: PromisePayload,
        _deadline_ms: u64,
    ) -> Result<PromiseId, AgenticV2Error> {
        todo!("Story 17 Step 2")
    }

    /// Returns a thin zero-state scoped VFS sub-handle.
    #[must_use]
    pub const fn vfs(&self) -> ScopedVfsHandle<'_> {
        ScopedVfsHandle(self)
    }

    /// Returns a thin zero-state scoped document sub-handle.
    #[must_use]
    pub const fn documents(&self) -> ScopedDocumentHandle<'_> {
        ScopedDocumentHandle(self)
    }

    /// Returns a thin zero-state scoped memory sub-handle.
    #[must_use]
    pub const fn memory(&self) -> ScopedMemoryHandle<'_> {
        ScopedMemoryHandle(self)
    }

    /// Returns a thin zero-state scoped tools sub-handle.
    #[must_use]
    pub const fn tools(&self) -> ScopedToolsHandle<'_> {
        ScopedToolsHandle(self)
    }
}

/// Thin zero-state VFS facade delegating every call through [`AgenticHandle`].
pub struct ScopedVfsHandle<'a>(&'a AgenticHandle);

impl<'a> ScopedVfsHandle<'a> {
    /// Returns the underlying central capability handle.
    #[must_use]
    pub const fn handle(&self) -> &'a AgenticHandle {
        self.0
    }

    /// Reads a file within the conversation's assigned VFS scope as a durable action.
    pub async fn read(
        &self,
        _ctx: &Ctx,
        _scope: &str,
        _path: &str,
    ) -> Result<PromisePayload, AgenticV2Error> {
        todo!("Story 17 Step 2")
    }

    /// Writes a file within the conversation's assigned VFS scope as a durable action.
    pub async fn write(
        &self,
        _ctx: &Ctx,
        _scope: &str,
        _path: &str,
        _content: String,
    ) -> Result<PromisePayload, AgenticV2Error> {
        todo!("Story 17 Step 2")
    }

    /// Edits a file within the conversation's assigned VFS scope as a durable action.
    pub async fn edit(
        &self,
        _ctx: &Ctx,
        _scope: &str,
        _path: &str,
        _patch: PromisePayload,
    ) -> Result<PromisePayload, AgenticV2Error> {
        todo!("Story 17 Step 2")
    }
}

/// Thin zero-state document facade delegating every call through [`AgenticHandle`].
pub struct ScopedDocumentHandle<'a>(&'a AgenticHandle);

impl<'a> ScopedDocumentHandle<'a> {
    /// Returns the underlying central capability handle.
    #[must_use]
    pub const fn handle(&self) -> &'a AgenticHandle {
        self.0
    }

    /// Reads a scoped document reference through the capability handle.
    pub async fn read(
        &self,
        _ctx: &Ctx,
        _document_id: &str,
    ) -> Result<PromisePayload, AgenticV2Error> {
        todo!("Story 17 Step 2")
    }
}

/// Thin zero-state memory facade delegating every call through [`AgenticHandle`].
pub struct ScopedMemoryHandle<'a>(&'a AgenticHandle);

impl<'a> ScopedMemoryHandle<'a> {
    /// Returns the underlying central capability handle.
    #[must_use]
    pub const fn handle(&self) -> &'a AgenticHandle {
        self.0
    }

    /// Reads or updates conversation memory through the durable memory action.
    pub async fn query(
        &self,
        _ctx: &Ctx,
        _query: PromisePayload,
    ) -> Result<PromisePayload, AgenticV2Error> {
        todo!("Story 17 Step 2")
    }
}

/// Thin zero-state tool invocation facade delegating every call through [`AgenticHandle`].
pub struct ScopedToolsHandle<'a>(&'a AgenticHandle);

impl<'a> ScopedToolsHandle<'a> {
    /// Returns the underlying central capability handle.
    #[must_use]
    pub const fn handle(&self) -> &'a AgenticHandle {
        self.0
    }

    /// Returns the exact validated tool descriptors granted to this conversation.
    #[must_use]
    pub fn granted(&self) -> &'a [ToolDescriptor] {
        &self.0.granted_tools
    }

    /// Invokes a granted durable tool by canonical `action_name`.
    pub async fn invoke(
        &self,
        _ctx: &Ctx,
        _action_name: &str,
        _input: PromisePayload,
        _approval_id: Option<&str>,
        _deadline_ms: u64,
    ) -> Result<PromisePayload, AgenticV2Error> {
        todo!("Story 17 Step 2")
    }
}
