//! Runtime action routing tables, execution targets, and unified action descriptors.

use crate::durable::promises::shared::client::DurableAction;
use crate::durable::promises::shared::error::PromiseStoreError;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::{Arc, PoisonError, RwLock};

/// Execution target selected for one durable task creation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExecutionTarget {
    /// Execute locally in the caller process when a local implementation exists.
    #[default]
    Local,
    /// Schedule as a remote durable task for a worker.
    Remote,
}

/// Unified action identity implemented by typed actions and raw named actions.
pub trait ActionDescriptor: Send + Sync {
    /// Returns the action name used for routing and dispatch.
    fn action_name(&self) -> &str;

    /// Returns the immutable action version string.
    fn version(&self) -> &str;

    /// Returns the optional default action scope.
    fn scope(&self) -> Option<&str> {
        None
    }
}

impl<T: DurableAction> ActionDescriptor for T {
    fn action_name(&self) -> &str {
        DurableAction::action_name(self)
    }

    fn version(&self) -> &str {
        DurableAction::version(self)
    }
}

/// Raw named action without a local handler implementation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NamedAction {
    /// Action name used for routing and dispatch.
    pub action_name: String,
    /// Immutable action version string.
    pub version: String,
    /// Optional default action scope.
    pub scope: Option<String>,
}

impl NamedAction {
    /// Builds a raw named action with no default scope.
    #[must_use]
    pub fn new(action_name: impl Into<String>, version: impl Into<String>) -> Self {
        Self {
            action_name: action_name.into(),
            version: version.into(),
            scope: None,
        }
    }

    /// Attaches a default action scope to this raw named action.
    #[must_use]
    pub fn with_scope(mut self, scope: impl Into<String>) -> Self {
        self.scope = Some(scope.into());
        self
    }
}

impl ActionDescriptor for NamedAction {
    fn action_name(&self) -> &str {
        &self.action_name
    }

    fn version(&self) -> &str {
        &self.version
    }

    fn scope(&self) -> Option<&str> {
        self.scope.as_deref()
    }
}

impl ActionDescriptor for (&str, &str) {
    fn action_name(&self) -> &str {
        self.0
    }

    fn version(&self) -> &str {
        self.1
    }
}

impl ActionDescriptor for (String, String) {
    fn action_name(&self) -> &str {
        &self.0
    }

    fn version(&self) -> &str {
        &self.1
    }
}

/// Consistent point-in-time snapshot of an [`ActionRoutingTable`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoutingRulesSnapshot {
    /// Fallback execution target when no exact or prefix rule matches.
    pub default_target: ExecutionTarget,
    /// Exact action name routing rules.
    pub exact_rules: BTreeMap<String, ExecutionTarget>,
    /// Dot-delimited category prefix routing rules (each key ends with `.`).
    pub prefix_rules: BTreeMap<String, ExecutionTarget>,
}

#[derive(Clone, Debug)]
struct RoutingTableState {
    default_target: ExecutionTarget,
    exact_rules: BTreeMap<String, ExecutionTarget>,
    prefix_rules: BTreeMap<String, ExecutionTarget>,
}

impl RoutingTableState {
    fn snapshot(&self) -> RoutingRulesSnapshot {
        RoutingRulesSnapshot {
            default_target: self.default_target,
            exact_rules: self.exact_rules.clone(),
            prefix_rules: self.prefix_rules.clone(),
        }
    }

    fn target_for(&self, action_name: &str) -> ExecutionTarget {
        if let Some(target) = self.exact_rules.get(action_name) {
            return *target;
        }
        let mut best_prefix: Option<(&str, ExecutionTarget)> = None;
        for (prefix, target) in &self.prefix_rules {
            if action_name.starts_with(prefix.as_str()) {
                let is_longer = best_prefix.is_none_or(|(best, _)| prefix.len() > best.len());
                if is_longer {
                    best_prefix = Some((prefix.as_str(), *target));
                }
            }
        }
        best_prefix.map_or(self.default_target, |(_, target)| target)
    }
}

fn validate_route_pattern(pattern: &str) -> Result<bool, PromiseStoreError> {
    if pattern.is_empty() {
        return Err(PromiseStoreError::InvalidQuery {
            reason: String::from("routing pattern must not be empty"),
        });
    }
    if pattern.starts_with('.') || pattern.contains("..") {
        return Err(PromiseStoreError::InvalidQuery {
            reason: format!("routing pattern '{pattern}' has invalid dot placement"),
        });
    }
    if let Some(prefix_body) = pattern.strip_suffix('.') {
        if prefix_body.is_empty() {
            return Err(PromiseStoreError::InvalidQuery {
                reason: String::from("category prefix routing pattern must not be '.'"),
            });
        }
        return Ok(true);
    }
    Ok(false)
}

/// Thread-safe runtime routing table owned independently by a client or server.
///
/// Precedence order is strictly:
/// 1. Per-call override
/// 2. Exact action name rule
/// 3. Longest matching dot-delimited category prefix rule
/// 4. Default execution target
#[derive(Clone, Debug)]
pub struct ActionRoutingTable {
    state: Arc<RwLock<RoutingTableState>>,
}

impl Default for ActionRoutingTable {
    fn default() -> Self {
        Self::new(ExecutionTarget::Local)
    }
}

impl ActionRoutingTable {
    /// Creates an empty routing table with the given default execution target.
    #[must_use]
    pub fn new(default_target: ExecutionTarget) -> Self {
        Self {
            state: Arc::new(RwLock::new(RoutingTableState {
                default_target,
                exact_rules: BTreeMap::new(),
                prefix_rules: BTreeMap::new(),
            })),
        }
    }

    /// Returns a consistent point-in-time snapshot of all routing rules.
    #[must_use]
    pub fn snapshot(&self) -> RoutingRulesSnapshot {
        let guard = self.state.read().unwrap_or_else(PoisonError::into_inner);
        guard.snapshot()
    }

    /// Returns the current default execution target.
    #[must_use]
    pub fn default_target(&self) -> ExecutionTarget {
        let guard = self.state.read().unwrap_or_else(PoisonError::into_inner);
        guard.default_target
    }

    /// Updates the default execution target atomically.
    pub fn set_default_target(&self, target: ExecutionTarget) {
        let mut guard = self.state.write().unwrap_or_else(PoisonError::into_inner);
        guard.default_target = target;
    }

    /// Adds or updates an exact action rule or dot-delimited category prefix rule (ending in `.`).
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError::InvalidQuery`] when `pattern` is empty or has invalid dot placement.
    pub fn set_route(
        &self,
        pattern: impl Into<String>,
        target: ExecutionTarget,
    ) -> Result<(), PromiseStoreError> {
        let pattern = pattern.into();
        let is_prefix = validate_route_pattern(&pattern)?;
        let mut guard = self.state.write().unwrap_or_else(PoisonError::into_inner);
        if is_prefix {
            guard.prefix_rules.insert(pattern, target);
        } else {
            guard.exact_rules.insert(pattern, target);
        }
        Ok(())
    }

    /// Removes an exact action rule or category prefix rule.
    ///
    /// Returns `Ok(true)` when a rule was removed, or `Ok(false)` when absent.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError::InvalidQuery`] when `pattern` is empty or has invalid dot placement.
    pub fn remove_route(&self, pattern: &str) -> Result<bool, PromiseStoreError> {
        let is_prefix = validate_route_pattern(pattern)?;
        let mut guard = self.state.write().unwrap_or_else(PoisonError::into_inner);
        let removed = if is_prefix {
            guard.prefix_rules.remove(pattern).is_some()
        } else {
            guard.exact_rules.remove(pattern).is_some()
        };
        Ok(removed)
    }

    /// Resolves the target for `action_name` without a per-call override.
    #[must_use]
    pub fn target_for(&self, action_name: &str) -> ExecutionTarget {
        let guard = self.state.read().unwrap_or_else(PoisonError::into_inner);
        guard.target_for(action_name)
    }

    /// Resolves the target for `action_name`, applying `override_target` first when present.
    #[must_use]
    pub fn resolve(
        &self,
        action_name: &str,
        override_target: Option<ExecutionTarget>,
    ) -> ExecutionTarget {
        override_target.unwrap_or_else(|| self.target_for(action_name))
    }

    /// Returns a read-only view of this routing table that rejects every mutation attempt.
    #[must_use]
    pub fn read_only_view(&self) -> ReadOnlyRoutingTable {
        ReadOnlyRoutingTable {
            state: Arc::clone(&self.state),
        }
    }
}

/// Read-only view of an [`ActionRoutingTable`] exposed to workers and running durable actions.
///
/// Any mutation attempt returns [`PromiseStoreError::RoutingMutationForbidden`]
/// and leaves the shared routing table unchanged.
#[derive(Clone, Debug)]
pub struct ReadOnlyRoutingTable {
    state: Arc<RwLock<RoutingTableState>>,
}

impl ReadOnlyRoutingTable {
    /// Returns a consistent point-in-time snapshot of all routing rules.
    #[must_use]
    pub fn snapshot(&self) -> RoutingRulesSnapshot {
        let guard = self.state.read().unwrap_or_else(PoisonError::into_inner);
        guard.snapshot()
    }

    /// Returns the current default execution target.
    #[must_use]
    pub fn default_target(&self) -> ExecutionTarget {
        let guard = self.state.read().unwrap_or_else(PoisonError::into_inner);
        guard.default_target
    }

    /// Resolves the target for `action_name` without a per-call override.
    #[must_use]
    pub fn target_for(&self, action_name: &str) -> ExecutionTarget {
        let guard = self.state.read().unwrap_or_else(PoisonError::into_inner);
        guard.target_for(action_name)
    }

    /// Resolves the target for `action_name`, applying `override_target` first when present.
    #[must_use]
    pub fn resolve(
        &self,
        action_name: &str,
        override_target: Option<ExecutionTarget>,
    ) -> ExecutionTarget {
        override_target.unwrap_or_else(|| self.target_for(action_name))
    }

    /// Always fails with [`PromiseStoreError::RoutingMutationForbidden`].
    ///
    /// # Errors
    ///
    /// Always returns [`PromiseStoreError::RoutingMutationForbidden`].
    pub fn set_default_target(&self, _target: ExecutionTarget) -> Result<(), PromiseStoreError> {
        Err(PromiseStoreError::RoutingMutationForbidden)
    }

    /// Always fails with [`PromiseStoreError::RoutingMutationForbidden`].
    ///
    /// # Errors
    ///
    /// Always returns [`PromiseStoreError::RoutingMutationForbidden`].
    pub fn set_route(
        &self,
        _pattern: impl Into<String>,
        _target: ExecutionTarget,
    ) -> Result<(), PromiseStoreError> {
        Err(PromiseStoreError::RoutingMutationForbidden)
    }

    /// Always fails with [`PromiseStoreError::RoutingMutationForbidden`].
    ///
    /// # Errors
    ///
    /// Always returns [`PromiseStoreError::RoutingMutationForbidden`].
    pub fn remove_route(&self, _pattern: &str) -> Result<bool, PromiseStoreError> {
        Err(PromiseStoreError::RoutingMutationForbidden)
    }
}
