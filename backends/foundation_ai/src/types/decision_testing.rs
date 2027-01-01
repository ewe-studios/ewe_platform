//! Deterministic scripted mock decision provider for offline and simulation tests.
//!
//! Compiles under `--no-default-features --features testing-mock` without requiring
//! the `multi` feature or any network transport.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use foundation_auth::AuthCredential;

use super::base_types::{
    AuthProvider, CostStatus, MessageType, ModelAPI, ModelId, ModelProviderDescriptor,
    ModelProviders, ModelSpec, ModelUsageCosting, UsageCosting, UsageReport,
};
use super::decision_types::{
    DecisionError, DecisionModel, DecisionProvider, DecisionProviderLimits, DecisionRequest,
    DecisionResponse, DecisionResult,
};

/// Provider identifier for [`MockDecisionProvider`].
pub const MOCK_DECISION_PROVIDER_ID: &str = "mock-decision";

/// Default model identifier served by [`MockDecisionProvider`].
pub const MOCK_DECISION_DEFAULT_MODEL: &str = "mock-decision-1";

/// Configuration for [`MockDecisionProvider`].
#[derive(Debug, Clone)]
pub struct MockDecisionConfig {
    /// Limits enforced during local request and response validation.
    pub limits: DecisionProviderLimits,
    /// Model identifiers served by this mock provider.
    pub models: Vec<String>,
}

impl Default for MockDecisionConfig {
    fn default() -> Self {
        Self {
            limits: DecisionProviderLimits::default(),
            models: vec![String::from(MOCK_DECISION_DEFAULT_MODEL)],
        }
    }
}

impl MockDecisionConfig {
    /// Create a default mock decision configuration.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Set custom [`DecisionProviderLimits`].
    #[must_use]
    pub fn with_limits(mut self, limits: DecisionProviderLimits) -> Self {
        self.limits = limits;
        self
    }

    /// Override served model identifiers.
    #[must_use]
    pub fn with_models(mut self, models: Vec<String>) -> Self {
        self.models = models;
        self
    }
}

impl AuthProvider for MockDecisionConfig {
    fn auth(&self) -> Option<&AuthCredential> {
        None
    }
}

/// Deterministic scripted [`DecisionProvider`] for offline simulation and unit tests.
#[derive(Debug, Clone)]
pub struct MockDecisionProvider {
    config: MockDecisionConfig,
    responses: Arc<Mutex<VecDeque<DecisionResult<DecisionResponse>>>>,
    recorded: Arc<Mutex<Vec<DecisionRequest>>>,
}

impl Default for MockDecisionProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl MockDecisionProvider {
    /// Create a new mock decision provider with default configuration.
    #[must_use]
    pub fn new() -> Self {
        Self {
            config: MockDecisionConfig::default(),
            responses: Arc::new(Mutex::new(VecDeque::new())),
            recorded: Arc::new(Mutex::new(Vec::new())),
        }
    }

    /// Override served model identifiers in builder style.
    #[must_use]
    pub fn with_models(mut self, models: Vec<String>) -> Self {
        self.config.models = models;
        self
    }

    /// Override validation limits in builder style.
    #[must_use]
    pub fn with_limits(mut self, limits: DecisionProviderLimits) -> Self {
        self.config.limits = limits;
        self
    }

    /// Enqueue one scripted decision outcome in builder style.
    #[must_use]
    pub fn with_response(self, response: DecisionResult<DecisionResponse>) -> Self {
        self.push_response(response);
        self
    }

    /// Enqueue one scripted decision outcome onto the FIFO queue.
    pub fn push_response(&self, response: DecisionResult<DecisionResponse>) {
        if let Ok(mut guard) = self.responses.lock() {
            guard.push_back(response);
        }
    }

    /// Return a snapshot of all recorded [`DecisionRequest`] values.
    #[must_use]
    pub fn recorded_requests(&self) -> Vec<DecisionRequest> {
        self.recorded.lock().map_or_default(|guard| guard.clone())
    }

    /// Return the total number of recorded decision requests.
    #[must_use]
    pub fn call_count(&self) -> usize {
        self.recorded.lock().map_or(0, |guard| guard.len())
    }

    /// Return the provider descriptor for this mock provider.
    #[must_use]
    pub fn provider_descriptor() -> ModelProviderDescriptor {
        ModelProviderDescriptor {
            id: MOCK_DECISION_PROVIDER_ID,
            name: "Mock Decision Provider",
            reasoning: false,
            api: ModelAPI::Custom(MOCK_DECISION_PROVIDER_ID.to_string()),
            provider: ModelProviders::Custom(MOCK_DECISION_PROVIDER_ID.to_string()),
            base_url: None,
            inputs: MessageType::TextAndImages,
            cost: ModelUsageCosting::default(),
            context_window: 0,
            max_tokens: 0,
        }
    }

    fn resolve_model_name(&self, model_id: &ModelId) -> DecisionResult<String> {
        let requested = model_id.name().to_string();
        if self.config.models.iter().any(|m| m == &requested) {
            Ok(requested)
        } else {
            Err(DecisionError::ModelNotFound(requested))
        }
    }
}

impl DecisionProvider for MockDecisionProvider {
    type Config = MockDecisionConfig;
    type Model = MockDecisionModel;

    fn create(mut self, config: Option<Self::Config>) -> DecisionResult<Self> {
        if let Some(cfg) = config {
            self.config = cfg;
        }
        self.config.limits.validate()?;
        if self.config.models.is_empty() || self.config.models.iter().any(|m| m.trim().is_empty()) {
            return Err(DecisionError::Validation(
                "MockDecisionConfig models must contain at least one non-blank model identifier"
                    .to_string(),
            ));
        }
        Ok(self)
    }

    fn describe(&self) -> DecisionResult<ModelProviderDescriptor> {
        Ok(Self::provider_descriptor())
    }

    fn get_model(&self, model_id: ModelId) -> DecisionResult<Self::Model> {
        let model_name = self.resolve_model_name(&model_id)?;
        Ok(MockDecisionModel {
            model_id,
            model_name,
            limits: self.config.limits.clone(),
            responses: Arc::clone(&self.responses),
            recorded: Arc::clone(&self.recorded),
        })
    }

    fn get_model_by_spec(&self, model_spec: ModelSpec) -> DecisionResult<Self::Model> {
        self.get_model(model_spec.id)
    }

    fn get_one(&self, model_id: ModelId) -> DecisionResult<ModelSpec> {
        let model_name = self.resolve_model_name(&model_id)?;
        Ok(ModelSpec {
            name: model_name,
            id: model_id,
            devices: None,
            model_location: None,
            lora_location: None,
        })
    }

    fn get_all(&self) -> DecisionResult<Vec<ModelSpec>> {
        Ok(self
            .config
            .models
            .iter()
            .map(|name| ModelSpec {
                name: name.clone(),
                id: ModelId::Name(name.clone(), None),
                devices: None,
                model_location: None,
                lora_location: None,
            })
            .collect())
    }
}

/// Deterministic scripted [`DecisionModel`] produced by [`MockDecisionProvider`].
#[derive(Debug, Clone)]
pub struct MockDecisionModel {
    model_id: ModelId,
    model_name: String,
    limits: DecisionProviderLimits,
    responses: Arc<Mutex<VecDeque<DecisionResult<DecisionResponse>>>>,
    recorded: Arc<Mutex<Vec<DecisionRequest>>>,
}

impl MockDecisionModel {
    /// Return a snapshot of all recorded [`DecisionRequest`] values.
    #[must_use]
    pub fn recorded_requests(&self) -> Vec<DecisionRequest> {
        self.recorded.lock().map_or_default(|guard| guard.clone())
    }
}

#[async_trait::async_trait]
impl DecisionModel for MockDecisionModel {
    fn spec(&self) -> ModelSpec {
        ModelSpec {
            name: self.model_name.clone(),
            id: self.model_id.clone(),
            devices: None,
            model_location: None,
            lora_location: None,
        }
    }

    fn descriptor(&self) -> Option<ModelProviderDescriptor> {
        Some(MockDecisionProvider::provider_descriptor())
    }

    fn costing(&self) -> DecisionResult<UsageReport> {
        Ok(UsageReport {
            input: 0.0,
            output: 0.0,
            cache_read: 0.0,
            cache_write: 0.0,
            total_tokens: 0.0,
            cost: UsageCosting::zero(CostStatus::Unknown),
        })
    }

    #[tracing::instrument(
        skip(self, request),
        fields(
            provider = MOCK_DECISION_PROVIDER_ID,
            model = %self.model_name,
            question_count = request.questions.len()
        )
    )]
    async fn decide(&self, request: DecisionRequest) -> DecisionResult<DecisionResponse> {
        request.validate(&self.limits)?;

        if let Ok(mut guard) = self.recorded.lock() {
            guard.push(request.clone());
        }

        let scripted = self
            .responses
            .lock()
            .map_err(|_| {
                DecisionError::Transport("mock decision response queue lock poisoned".to_string())
            })?
            .pop_front()
            .ok_or_else(|| {
                DecisionError::Transport(
                    "mock decision provider has no scripted response queued".to_string(),
                )
            })?;

        let response = scripted?;
        response.validate_against(&request, &self.limits)?;
        Ok(response)
    }
}
