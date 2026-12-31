//! Typed tool descriptors extending `ActionDescriptor` for durable tools.

use crate::agentic_v2::error::AgenticV2Error;
use crate::types::Args;
use foundation_auth::authorization::CapabilityRule;
use foundation_core::durable::promises::shared::client::DurableAction;
use foundation_core::durable::promises::shared::routing::ActionDescriptor;
use foundation_core::durable::promises::shared::scope::normalize_and_validate_action_scope;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::{Arc, PoisonError, RwLock};

/// Complete typed metadata trait for every durable tool action in `agentic_v2`.
pub trait ToolActionDescriptor: ActionDescriptor {
    /// Returns the model-facing description for this tool.
    fn description(&self) -> &str;

    /// Returns the typed JSON Schema input definition for this tool.
    fn schema(&self) -> &Args;

    /// Returns the capability authorization rule for this tool.
    fn capability(&self) -> &CapabilityRule;
}

/// Combined durable tool action trait implemented by every executable tool in [`ToolActionRegistry`].
pub trait RegisteredToolAction: DurableAction + ToolActionDescriptor + Send + Sync {}

impl<T: DurableAction + ToolActionDescriptor + Send + Sync> RegisteredToolAction for T {}

type RegisteredToolEntry = (ToolDescriptor, Arc<dyn RegisteredToolAction>);

/// Registry holding all registered durable tool actions and their validated [`ToolDescriptor`]s.
///
/// Supplies exact model-facing tool definitions for a conversation's `granted_tools`,
/// validates that every tool call maps to a registered durable action, and supports
/// sub-agent non-escalation checks against registered descriptors.
#[derive(Default)]
pub struct ToolActionRegistry {
    entries: RwLock<BTreeMap<String, RegisteredToolEntry>>,
}

impl ToolActionRegistry {
    /// Creates an empty [`ToolActionRegistry`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a durable tool action after validating its [`ToolDescriptor`].
    ///
    /// # Errors
    ///
    /// Returns [`AgenticV2Error::InvalidToolDescriptor`] if validation fails.
    pub fn register<T: RegisteredToolAction + 'static>(
        &self,
        tool: Arc<T>,
        max_scope_bytes: usize,
    ) -> Result<ToolDescriptor, AgenticV2Error> {
        let descriptor = ToolDescriptor::from_action(tool.as_ref());
        descriptor.validate(max_scope_bytes)?;
        let mut guard = self.entries.write().unwrap_or_else(PoisonError::into_inner);
        guard.insert(descriptor.action_name.clone(), (descriptor.clone(), tool));
        Ok(descriptor)
    }

    /// Looks up the registered [`ToolDescriptor`] for `action_name`.
    #[must_use]
    pub fn descriptor(&self, action_name: &str) -> Option<ToolDescriptor> {
        let guard = self.entries.read().unwrap_or_else(PoisonError::into_inner);
        guard.get(action_name).map(|(desc, _)| desc.clone())
    }

    /// Looks up the registered durable tool action runner for `action_name`.
    #[must_use]
    pub fn action(&self, action_name: &str) -> Option<Arc<dyn RegisteredToolAction>> {
        let guard = self.entries.read().unwrap_or_else(PoisonError::into_inner);
        guard.get(action_name).map(|(_, action)| Arc::clone(action))
    }

    /// Returns all registered [`ToolDescriptor`]s in canonical action-name order.
    #[must_use]
    pub fn list_descriptors(&self) -> Vec<ToolDescriptor> {
        let guard = self.entries.read().unwrap_or_else(PoisonError::into_inner);
        guard.values().map(|(desc, _)| desc.clone()).collect()
    }
}

/// Immutable, serializable tool descriptor persisted on a conversation record.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ToolDescriptor {
    /// Durable action name used for routing and dispatch.
    pub action_name: String,
    /// Immutable durable action version string.
    pub version: String,
    /// Optional validated tool-level scope restriction.
    pub scope: Option<String>,
    /// Model-facing tool description.
    pub description: String,
    /// Typed JSON Schema input parameters.
    pub schema: Args,
    /// Capability authorization rule (`action_pattern`, `action_kinds`, `scope_prefix`, `decision`).
    pub capability: CapabilityRule,
}

impl ToolDescriptor {
    /// Builds an immutable [`ToolDescriptor`] snapshot from any [`ToolActionDescriptor`].
    #[must_use]
    pub fn from_action(action: &dyn ToolActionDescriptor) -> Self {
        Self {
            action_name: action.action_name().to_owned(),
            version: action.version().to_owned(),
            scope: action.scope().map(str::to_owned),
            description: action.description().to_owned(),
            schema: action.schema().clone(),
            capability: action.capability().clone(),
        }
    }

    /// Validates that every required descriptor field and optional scope is well-formed.
    ///
    /// # Errors
    ///
    /// Returns [`AgenticV2Error::InvalidToolDescriptor`] when any required field is empty
    /// or a scope string fails grammar validation.
    pub fn validate(&self, max_scope_bytes: usize) -> Result<(), AgenticV2Error> {
        if self.action_name.trim().is_empty() {
            return Err(AgenticV2Error::InvalidToolDescriptor {
                reason: String::from("action_name must not be empty"),
            });
        }
        if self.version.trim().is_empty() {
            return Err(AgenticV2Error::InvalidToolDescriptor {
                reason: format!("version must not be empty for tool '{}'", self.action_name),
            });
        }
        if self.description.trim().is_empty() {
            return Err(AgenticV2Error::InvalidToolDescriptor {
                reason: format!(
                    "description must not be empty for tool '{}'",
                    self.action_name
                ),
            });
        }
        if let Some(scope) = self.scope.as_deref() {
            normalize_and_validate_action_scope(scope, max_scope_bytes).map_err(|err| {
                AgenticV2Error::InvalidToolDescriptor {
                    reason: format!("invalid tool scope for '{}': {err}", self.action_name),
                }
            })?;
        }
        if self.capability.action_pattern.trim().is_empty() {
            return Err(AgenticV2Error::InvalidToolDescriptor {
                reason: format!(
                    "capability action_pattern must not be empty for tool '{}'",
                    self.action_name
                ),
            });
        }
        if self.capability.action_kinds.is_empty() {
            return Err(AgenticV2Error::InvalidToolDescriptor {
                reason: format!(
                    "capability action_kinds must not be empty for tool '{}'",
                    self.action_name
                ),
            });
        }
        if let Some(prefix) = self.capability.scope_prefix.as_deref() {
            normalize_and_validate_action_scope(prefix, max_scope_bytes).map_err(|err| {
                AgenticV2Error::InvalidToolDescriptor {
                    reason: format!(
                        "invalid capability scope_prefix for '{}': {err}",
                        self.action_name
                    ),
                }
            })?;
        }
        Ok(())
    }
}
