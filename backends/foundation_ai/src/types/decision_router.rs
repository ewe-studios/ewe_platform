//! Object-safe routing surface for decision providers.
//!
//! `DecisionRouter` resolves decision models independently of chat `ProviderRouter`.
//! Explicit routing rules take precedence, and registration order resolves ties.

use super::base_types::{ModelId, ModelProviders, ModelSpec};
use super::decision_types::{BoxDecisionModel, DecisionError, DecisionProvider, DecisionResult};

/// Object-safe wrapper surface over any concrete `DecisionProvider`.
pub trait RoutableDecisionProvider: Send + Sync {
    /// Return the provider name used for explicit routing rules.
    fn name(&self) -> &str;

    /// Return the provider identity enum value.
    fn provider_id(&self) -> ModelProviders;

    /// Return true when this provider serves `model_id`.
    fn serves(&self, model_id: &ModelId) -> bool;

    /// Create an erased decision model for `model_id`.
    fn get_model(&self, model_id: ModelId) -> DecisionResult<BoxDecisionModel>;

    /// List all decision model specifications from this provider.
    fn get_all(&self) -> DecisionResult<Vec<ModelSpec>>;
}

/// Blanket adapter that wraps a concrete `DecisionProvider` into `RoutableDecisionProvider`.
pub struct RoutableDecisionProviderBox<P: Send + Sync> {
    provider: P,
    name: String,
    provider_id: ModelProviders,
}

impl<P> RoutableDecisionProviderBox<P>
where
    P: DecisionProvider + Send + Sync + 'static,
    P::Model: Send + Sync + 'static,
{
    /// Wrap a decision provider using its descriptor for name and identity.
    pub fn new(provider: P) -> DecisionResult<Self> {
        let desc = provider.describe()?;
        Ok(Self {
            provider,
            name: desc.name.to_owned(),
            provider_id: desc.provider,
        })
    }

    /// Wrap a decision provider with an explicit routing name and provider identity.
    #[must_use]
    pub fn with_identity(
        provider: P,
        name: impl Into<String>,
        provider_id: ModelProviders,
    ) -> Self {
        Self {
            provider,
            name: name.into(),
            provider_id,
        }
    }
}

impl<P> RoutableDecisionProvider for RoutableDecisionProviderBox<P>
where
    P: DecisionProvider + Send + Sync + 'static,
    P::Model: Send + Sync + 'static,
{
    fn name(&self) -> &str {
        &self.name
    }

    fn provider_id(&self) -> ModelProviders {
        self.provider_id.clone()
    }

    fn serves(&self, model_id: &ModelId) -> bool {
        self.provider.get_one(model_id.clone()).is_ok()
    }

    fn get_model(&self, model_id: ModelId) -> DecisionResult<BoxDecisionModel> {
        let model = self.provider.get_model(model_id)?;
        Ok(Box::new(model))
    }

    fn get_all(&self) -> DecisionResult<Vec<ModelSpec>> {
        self.provider.get_all()
    }
}

/// Explicit routing override mapping a model identifier to a named decision provider.
#[derive(Debug, Clone, PartialEq)]
pub struct DecisionRoutingRule {
    /// Target model identifier.
    pub model: ModelId,
    /// Target provider name matching `RoutableDecisionProvider::name`.
    pub provider_name: String,
}

impl DecisionRoutingRule {
    /// Create a new routing rule for `model` pointing to `provider_name`.
    #[must_use]
    pub fn new(model: ModelId, provider_name: impl Into<String>) -> Self {
        Self {
            model,
            provider_name: provider_name.into(),
        }
    }
}

/// Router that resolves decision models across registered decision providers.
#[derive(Default)]
pub struct DecisionRouter {
    providers: Vec<Box<dyn RoutableDecisionProvider>>,
    rules: Vec<DecisionRoutingRule>,
}

impl DecisionRouter {
    /// Create an empty decision router.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a concrete `DecisionProvider`.
    pub fn register<P>(&mut self, provider: P)
    where
        P: DecisionProvider + Send + Sync + 'static,
        P::Model: Send + Sync + 'static,
    {
        let Ok(boxed) = RoutableDecisionProviderBox::new(provider) else {
            // Describe failed; skip registration so registration never panics.
            return;
        };
        self.providers.push(Box::new(boxed));
    }

    /// Register an already-boxed `RoutableDecisionProvider`.
    pub fn register_boxed(&mut self, provider: Box<dyn RoutableDecisionProvider>) {
        self.providers.push(provider);
    }

    /// Add an explicit model-to-provider routing rule.
    pub fn add_rule(&mut self, rule: DecisionRoutingRule) {
        self.rules.push(rule);
    }

    /// Add an explicit routing rule in builder style.
    #[must_use]
    pub fn with_rule(mut self, rule: DecisionRoutingRule) -> Self {
        self.rules.push(rule);
        self
    }

    /// Return the number of registered decision providers.
    #[must_use]
    pub fn provider_count(&self) -> usize {
        self.providers.len()
    }

    /// Resolve a decision model by identifier.
    ///
    /// Explicit rules take precedence. Otherwise, the first registered provider that
    /// serves `model_id` wins. An empty router returns `DecisionError::ModelNotFound`.
    #[tracing::instrument(skip(self), fields(model = %model_id.name()))]
    pub fn get_model(&self, model_id: ModelId) -> DecisionResult<BoxDecisionModel> {
        let model_name = model_id.name().to_owned();

        // 1. Explicit routing rules take precedence.
        for rule in &self.rules {
            if rule.model.name() == model_name {
                for provider in &self.providers {
                    if provider.name() == rule.provider_name {
                        tracing::debug!(
                            model = %model_name,
                            provider = %provider.name(),
                            "routed decision model via explicit rule"
                        );
                        return provider.get_model(model_id);
                    }
                }
                return Err(DecisionError::RuleMismatch {
                    model: model_name,
                    provider: rule.provider_name.clone(),
                });
            }
        }

        // 2. Registration order resolves ties among providers that serve the model.
        for provider in &self.providers {
            if provider.serves(&model_id) {
                tracing::debug!(
                    model = %model_name,
                    provider = %provider.name(),
                    "routed decision model via registration order"
                );
                return provider.get_model(model_id);
            }
        }

        Err(DecisionError::ModelNotFound(model_name))
    }

    /// List all decision model specifications across all registered providers.
    pub fn get_all(&self) -> DecisionResult<Vec<ModelSpec>> {
        let mut specs = Vec::new();
        for provider in &self.providers {
            specs.extend(provider.get_all()?);
        }
        Ok(specs)
    }
}
