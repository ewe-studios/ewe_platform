//! Isolated Chrome `DevTools` Protocol (CDP) browser contexts and target guards.
//!
//! Each [`BrowserContext`] allocates a separate off-the-record Chromium storage
//! partition via `Target.createBrowserContext` and disposes it in `Drop`.
//! All browser-level permission and download helpers require a typed
//! [`BrowserContextId`] so commands never mutate global browser state.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use serde_json::{json, Value};

use crate::error::{BrowserError, Result};
use crate::jsonrpc::{RpcEngine, WireProtocol};

/// A typed Chrome `DevTools` Protocol (CDP) `browserContextId`.
///
/// Requiring this type at compile time prevents unscoped `Browser.*` commands
/// from mutating the default profile or leaking state across tests.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct BrowserContextId(String);

impl BrowserContextId {
    /// Wrap a raw CDP `browserContextId` string.
    #[must_use]
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    /// Return the underlying CDP `browserContextId` string.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// An RAII guard for one isolated CDP `BrowserContext`.
///
/// Calls `Target.disposeBrowserContext` on `Drop`. When a poison flag is
/// attached, disposal errors set the flag so a pool evicts the browser process.
pub struct BrowserContext<'e, P: WireProtocol = RpcEngine> {
    proto: &'e P,
    id: BrowserContextId,
    disposed: bool,
    poisoned: Option<Arc<AtomicBool>>,
}

impl<'e, P: WireProtocol> BrowserContext<'e, P> {
    /// Create a fresh isolated `BrowserContext` via `Target.createBrowserContext`.
    ///
    /// # Errors
    /// Returns a protocol error if Chromium fails to allocate the context.
    pub fn create(proto: &'e P) -> Result<Self> {
        Self::create_inner(proto, None)
    }

    /// Create a fresh isolated `BrowserContext` and mark `poisoned` if disposal fails.
    ///
    /// # Errors
    /// Returns a protocol error if Chromium fails to allocate the context.
    pub fn create_with_poison_flag(proto: &'e P, poisoned: Arc<AtomicBool>) -> Result<Self> {
        Self::create_inner(proto, Some(poisoned))
    }

    fn create_inner(proto: &'e P, poisoned: Option<Arc<AtomicBool>>) -> Result<Self> {
        let created = proto.call("Target.createBrowserContext", json!({}), None)?;
        let id = created
            .get("browserContextId")
            .and_then(Value::as_str)
            .ok_or_else(|| BrowserError::Protocol {
                code: 0,
                message: "Target.createBrowserContext returned no browserContextId".into(),
            })?;
        Ok(Self {
            proto,
            id: BrowserContextId::new(id),
            disposed: false,
            poisoned,
        })
    }

    /// Return the typed `browserContextId` for this isolated context.
    #[must_use]
    pub fn id(&self) -> &BrowserContextId {
        &self.id
    }

    /// Dispose this context explicitly and return any CDP error.
    ///
    /// # Errors
    /// Returns a protocol or connection error if disposal fails.
    pub fn dispose(mut self) -> Result<()> {
        self.disposed = true;
        let result = self.proto.call(
            "Target.disposeBrowserContext",
            json!({ "browserContextId": self.id.as_str() }),
            None,
        );
        if result.is_err() {
            if let Some(flag) = &self.poisoned {
                flag.store(true, Ordering::Release);
            }
        }
        result.map(|_| ())
    }
}

impl<P: WireProtocol> Drop for BrowserContext<'_, P> {
    fn drop(&mut self) {
        if self.disposed {
            return;
        }
        self.disposed = true;
        if let Err(error) = self.proto.call(
            "Target.disposeBrowserContext",
            json!({ "browserContextId": self.id.as_str() }),
            None,
        ) {
            tracing::warn!(%error, context = %self.id.as_str(), "Failed to dispose BrowserContext");
            if let Some(flag) = &self.poisoned {
                flag.store(true, Ordering::Release);
            }
        }
    }
}

/// An RAII guard that closes a CDP target via `Target.closeTarget` on `Drop`.
pub struct TargetGuard<'e, P: WireProtocol = RpcEngine> {
    proto: &'e P,
    target_id: String,
    closed: bool,
}

impl<'e, P: WireProtocol> TargetGuard<'e, P> {
    /// Wrap an existing CDP `targetId` for automatic close on drop.
    #[must_use]
    pub fn new(proto: &'e P, target_id: String) -> Self {
        Self {
            proto,
            target_id,
            closed: false,
        }
    }

    /// Return the guarded CDP `targetId`.
    #[must_use]
    pub fn target_id(&self) -> &str {
        &self.target_id
    }
}

impl<P: WireProtocol> Drop for TargetGuard<'_, P> {
    fn drop(&mut self) {
        if self.closed {
            return;
        }
        self.closed = true;
        if let Err(error) = self.proto.call(
            "Target.closeTarget",
            json!({ "targetId": self.target_id }),
            None,
        ) {
            tracing::debug!(%error, target = %self.target_id, "Failed to close CDP target on drop");
        }
    }
}

/// Grant permissions scoped strictly to `context_id`.
///
/// # Errors
/// Returns a protocol or transport error when Chromium rejects the command.
pub fn grant_permissions_in_context<P: WireProtocol>(
    proto: &P,
    context_id: &BrowserContextId,
    origin: Option<&str>,
    permissions: &[&str],
) -> Result<()> {
    let mut params = json!({
        "browserContextId": context_id.as_str(),
        "permissions": permissions,
    });
    if let Some(origin) = origin {
        params["origin"] = json!(origin);
    }
    proto.call("Browser.grantPermissions", params, None)?;
    Ok(())
}

/// Set one permission descriptor scoped strictly to `context_id`.
///
/// # Errors
/// Returns a protocol or transport error when Chromium rejects the command.
pub fn set_permission_in_context<P: WireProtocol>(
    proto: &P,
    context_id: &BrowserContextId,
    origin: Option<&str>,
    permission: &Value,
    setting: &str,
) -> Result<()> {
    let mut params = json!({
        "browserContextId": context_id.as_str(),
        "permission": permission,
        "setting": setting,
    });
    if let Some(origin) = origin {
        params["origin"] = json!(origin);
    }
    proto.call("Browser.setPermission", params, None)?;
    Ok(())
}

/// Configure download behavior scoped strictly to `context_id`.
///
/// # Errors
/// Returns a protocol or transport error when Chromium rejects the command.
pub fn set_download_behavior_in_context<P: WireProtocol>(
    proto: &P,
    context_id: &BrowserContextId,
    behavior: &str,
    download_path: Option<&Path>,
) -> Result<()> {
    let mut params = json!({
        "browserContextId": context_id.as_str(),
        "behavior": behavior,
    });
    if let Some(path) = download_path {
        params["downloadPath"] = json!(path.display().to_string());
    }
    proto.call("Browser.setDownloadBehavior", params, None)?;
    Ok(())
}
