//! Local Qwen-backed `llama.cpp` decision provider and model.
//!
//! Evaluates `noul`, `choice`, `score`, and optional vision `box` questions offline through
//! a pluggable [`LlamaDecisionExecutor`] port. Native builds with the `llamacpp` feature also
//! include [`LlamaCppEngineExecutor`], backed by [`crate::backends::llamacpp::LlamaBackends`].

use std::fmt;
#[cfg(not(target_family = "wasm"))]
use std::path::Path;
#[cfg(all(feature = "llamacpp", not(target_family = "wasm")))]
use std::path::PathBuf;
use std::sync::Arc;

use crate::backends::backend_utils::{empty_usage_report, model_id_to_string};
use crate::backends::workers_ai_decision::normalize_clef_result;
use crate::types::base_types::{
    AuthProvider, CostStatus, MessageType, ModelAPI, ModelId, ModelProviderDescriptor,
    ModelProviders, ModelSpec, ModelUsageCosting, UsageCosting, UsageReport,
};
use crate::types::decision_types::{
    DecisionError, DecisionModel, DecisionProvider, DecisionProviderLimits, DecisionQuestion,
    DecisionRequest, DecisionResponse, DecisionResult, DecisionState,
};

#[cfg(all(feature = "llamacpp", not(target_family = "wasm")))]
use foundation_context::Ctx;

#[cfg(all(feature = "llamacpp", not(target_family = "wasm")))]
use crate::backends::llamacpp::{LlamaBackendConfig, LlamaBackendKind, LlamaBackends};
#[cfg(all(feature = "llamacpp", not(target_family = "wasm")))]
use crate::types::base_types::{
    MessageRole, Messages, Model, ModelInteraction, ModelOutput, ModelParams, TextContent,
    ToolDeclarations, UserModelContent,
};

/// Provider identifier for local `llama.cpp` Qwen decision models.
pub const LLAMACPP_DECISION_PROVIDER_ID: &str = "llamacpp-decision";

/// Default local Qwen decision model identifier.
pub const LLAMACPP_DECISION_DEFAULT_MODEL: &str = "clef-flash-qwen-gguf";

/// Default maximum number of output tokens generated per local decision evaluation.
/// Matches compact structured JSON output budgets for single-pass System One evaluation.
pub const LLAMACPP_DECISION_DEFAULT_MAX_OUTPUT_TOKENS: u32 = 1024;

// ============================================================================
// Executor Port Types
// ============================================================================

/// Deterministic prompt payload submitted to a [`LlamaDecisionExecutor`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LlamaDecisionPrompt {
    /// Target local model identifier.
    pub model_id: String,
    /// System prompt enforcing strict JSON System One decision output.
    pub system_prompt: String,
    /// Deterministic rendered user prompt encoding `state`, `assets`, and `questions`.
    pub user_prompt: String,
    /// Maximum output tokens allowed for generation.
    pub max_tokens: u32,
    /// Indicates whether the source request attached image assets or `box` questions.
    pub has_images: bool,
}

/// Raw structured output and token counts returned by a [`LlamaDecisionExecutor`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LlamaDecisionRawOutput {
    /// Raw text produced by the local model (raw JSON or fenced JSON block).
    pub content: String,
    /// Prompt token count reported by the local engine.
    pub input_tokens: u64,
    /// Generated token count reported by the local engine.
    pub output_tokens: u64,
}

/// Asynchronous local inference port decoupling decision logic from native `llama.cpp` FFI.
#[async_trait::async_trait]
pub trait LlamaDecisionExecutor: Send + Sync {
    /// Execute a formatted decision prompt and return raw model output and token counts.
    async fn execute(&self, prompt: LlamaDecisionPrompt) -> DecisionResult<LlamaDecisionRawOutput>;
}

// ============================================================================
// Provider Configuration
// ============================================================================

/// Configuration for [`LlamaCppDecisionProvider`].
#[derive(Debug, Clone, PartialEq)]
pub struct LlamaCppDecisionConfig {
    /// Local decision model identifier served by this provider.
    pub model_id: String,
    /// Optional local filesystem path to a GGUF checkpoint.
    pub model_path: Option<String>,
    /// Whether this local model supports image assets and `box` localization questions.
    pub vision_enabled: bool,
    /// Maximum output tokens generated for one decision call.
    pub max_output_tokens: u32,
    /// Configurable timeouts, payload limits, and probability sum tolerance.
    pub limits: DecisionProviderLimits,
}

impl Default for LlamaCppDecisionConfig {
    fn default() -> Self {
        Self {
            model_id: String::from(LLAMACPP_DECISION_DEFAULT_MODEL),
            model_path: None,
            vision_enabled: false,
            max_output_tokens: LLAMACPP_DECISION_DEFAULT_MAX_OUTPUT_TOKENS,
            limits: DecisionProviderLimits::default(),
        }
    }
}

impl LlamaCppDecisionConfig {
    /// Create a default local Qwen `llama.cpp` decision configuration.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the served local decision model identifier.
    #[must_use]
    pub fn with_model_id(mut self, model_id: impl Into<String>) -> Self {
        self.model_id = model_id.into();
        self
    }

    /// Set the local filesystem path to a GGUF model checkpoint.
    #[must_use]
    pub fn with_model_path(mut self, path: impl Into<String>) -> Self {
        self.model_path = Some(path.into());
        self
    }

    /// Enable or disable image asset and `box` question support.
    #[must_use]
    pub fn with_vision_enabled(mut self, enabled: bool) -> Self {
        self.vision_enabled = enabled;
        self
    }

    /// Set the maximum generated output tokens per decision call.
    #[must_use]
    pub fn with_max_output_tokens(mut self, max_output_tokens: u32) -> Self {
        self.max_output_tokens = max_output_tokens;
        self
    }

    /// Set custom [`DecisionProviderLimits`].
    #[must_use]
    pub fn with_limits(mut self, limits: DecisionProviderLimits) -> Self {
        self.limits = limits;
        self
    }

    /// Validate model identifier, token budget, optional path syntax, and limits.
    pub fn validate(&self) -> DecisionResult<()> {
        if self.model_id.trim().is_empty() {
            return Err(DecisionError::Validation(
                "LlamaCppDecisionConfig model_id must not be blank".to_string(),
            ));
        }
        if self.max_output_tokens == 0 {
            return Err(DecisionError::Validation(
                "LlamaCppDecisionConfig max_output_tokens must be at least 1".to_string(),
            ));
        }
        if let Some(path) = &self.model_path {
            if path.trim().is_empty() {
                return Err(DecisionError::Validation(
                    "LlamaCppDecisionConfig model_path must not be blank when set".to_string(),
                ));
            }
        }
        self.limits.validate()?;
        Ok(())
    }

    fn validate_model_path_exists(&self) -> DecisionResult<()> {
        if let Some(path) = &self.model_path {
            let trimmed = path.trim();
            if trimmed.is_empty() {
                return Err(DecisionError::Validation(
                    "local GGUF model path must not be blank".to_string(),
                ));
            }
            #[cfg(not(target_family = "wasm"))]
            if !Path::new(trimmed).is_file() {
                return Err(DecisionError::Validation(format!(
                    "local GGUF model file does not exist: {trimmed}"
                )));
            }
        }
        Ok(())
    }
}

impl AuthProvider for LlamaCppDecisionConfig {
    fn auth(&self) -> Option<&foundation_auth::AuthCredential> {
        None
    }
}

// ============================================================================
// Deterministic Prompt Builder & Strict Response Normalizer
// ============================================================================

/// Build a deterministic System One decision prompt for local Qwen / Clef models.
///
/// Renders `state`, optional image asset descriptors, and typed `questions` in stable
/// sorted key order so identical requests always produce byte-identical prompts.
pub fn build_qwen_decision_prompt(
    model_id: &str,
    request: &DecisionRequest,
    max_tokens: u32,
) -> DecisionResult<LlamaDecisionPrompt> {
    let system_prompt = String::from(
        "You are a calibrated System One decision evaluator. \
         Evaluate every requested question against the provided state in one pass. \
         Respond with a single valid JSON object and no prose. \
         Each top-level key must match a requested question identifier exactly. \
         Use calibrated probabilities in [0.0, 1.0]: \
         for noul return {\"noul\": {\"true\": p, \"false\": 1-p}}; \
         for choice return {\"choice\": {\"<option>\": p, ...}} summing to 1.0; \
         for score return {\"score\": {\"0\": p0, \"1\": p1, ...}} summing to 1.0; \
         for box return {\"box\": {\"left\": x1, \"top\": y1, \"right\": x2, \"bottom\": y2, \"confidence\": c}}.",
    );

    let mut user_prompt = String::new();
    let state_envelope = match &request.state {
        DecisionState::Text(text) => {
            let encoded = serde_json::to_string(text).map_err(|err| {
                DecisionError::Validation(format!("failed to serialize text decision state: {err}"))
            })?;
            format!("{{\"state\":{encoded}}}")
        }
        DecisionState::Structured(value) => {
            let encoded = serde_json::to_string(value).map_err(|err| {
                DecisionError::Validation(format!(
                    "failed to serialize structured decision state: {err}"
                ))
            })?;
            format!("{{\"state\":{encoded}}}")
        }
    };
    user_prompt.push_str("## State\n");
    user_prompt.push_str(&state_envelope);
    user_prompt.push('\n');

    if !request.assets.is_empty() {
        user_prompt.push_str("\n## Assets\n");
        for (name, asset) in &request.assets {
            user_prompt.push_str("- ");
            user_prompt.push_str(name);
            user_prompt.push_str(" (format: ");
            user_prompt.push_str(asset.format.as_str());
            user_prompt.push_str(")\n");
        }
    }

    user_prompt.push_str("\n## Questions\n");
    for (question_id, question) in &request.questions {
        user_prompt.push_str("- id: ");
        user_prompt.push_str(question_id);
        user_prompt.push('\n');
        match question {
            DecisionQuestion::Noul {
                instructions,
                true_criterion,
                false_criterion,
            } => {
                user_prompt.push_str("  type: noul\n");
                user_prompt.push_str("  instructions: ");
                user_prompt.push_str(instructions);
                user_prompt.push('\n');
                if let Some(t) = true_criterion {
                    user_prompt.push_str("  true: ");
                    user_prompt.push_str(t);
                    user_prompt.push('\n');
                }
                if let Some(f) = false_criterion {
                    user_prompt.push_str("  false: ");
                    user_prompt.push_str(f);
                    user_prompt.push('\n');
                }
            }
            DecisionQuestion::Choice {
                instructions,
                criteria,
            } => {
                user_prompt.push_str("  type: choice\n");
                user_prompt.push_str("  instructions: ");
                user_prompt.push_str(instructions);
                user_prompt.push('\n');
                user_prompt.push_str("  options:\n");
                for (option_key, description) in criteria {
                    user_prompt.push_str("    - ");
                    user_prompt.push_str(option_key);
                    if let Some(desc) = description {
                        user_prompt.push_str(": ");
                        user_prompt.push_str(desc);
                    }
                    user_prompt.push('\n');
                }
            }
            DecisionQuestion::Score {
                instructions,
                criteria,
            } => {
                user_prompt.push_str("  type: score\n");
                user_prompt.push_str("  instructions: ");
                user_prompt.push_str(instructions);
                user_prompt.push('\n');
                user_prompt.push_str("  rubric:\n");
                for (idx, level) in criteria.iter().enumerate() {
                    user_prompt.push_str("    - ");
                    user_prompt.push_str(&idx.to_string());
                    user_prompt.push_str(": ");
                    user_prompt.push_str(level);
                    user_prompt.push('\n');
                }
            }
            DecisionQuestion::Box { instructions } => {
                user_prompt.push_str("  type: box\n");
                user_prompt.push_str("  instructions: ");
                user_prompt.push_str(instructions);
                user_prompt.push('\n');
            }
        }
    }

    user_prompt.push_str("\n## Required JSON Output\n");
    user_prompt.push_str(
        "Return ONLY one valid JSON object matching this exact structure. Replace each placeholder decimal number with your calibrated probability in [0.0, 1.0] so probabilities for each question sum to 1.0. Output no prose or extra keys:\n",
    );
    let mut template = serde_json::Map::new();
    for (question_id, question) in &request.questions {
        let entry = match question {
            DecisionQuestion::Noul { .. } => {
                serde_json::json!({ "noul": { "true": 0.5, "false": 0.5 } })
            }
            DecisionQuestion::Choice { criteria, .. } => {
                let probs = uniform_placeholder_probs(criteria.len());
                let mut map = serde_json::Map::new();
                for (option_key, prob) in criteria.keys().zip(probs) {
                    map.insert(option_key.clone(), serde_json::json!(prob));
                }
                serde_json::json!({ "choice": map })
            }
            DecisionQuestion::Score { criteria, .. } => {
                let probs = uniform_placeholder_probs(criteria.len());
                let mut map = serde_json::Map::new();
                for (idx, prob) in probs.into_iter().enumerate() {
                    map.insert(idx.to_string(), serde_json::json!(prob));
                }
                serde_json::json!({ "score": map })
            }
            DecisionQuestion::Box { .. } => {
                serde_json::json!({
                    "box": {
                        "left": 0.1,
                        "top": 0.1,
                        "right": 0.9,
                        "bottom": 0.9,
                        "confidence": 0.5
                    }
                })
            }
        };
        template.insert(question_id.clone(), entry);
    }
    let rendered_template =
        serde_json::to_string(&serde_json::Value::Object(template)).map_err(|err| {
            DecisionError::Validation(format!(
                "failed to render decision output JSON template: {err}"
            ))
        })?;
    user_prompt.push_str(&rendered_template);
    user_prompt.push('\n');

    Ok(LlamaDecisionPrompt {
        model_id: model_id.to_string(),
        system_prompt,
        user_prompt,
        max_tokens,
        has_images: request.requires_image_mode(),
    })
}

#[allow(clippy::cast_precision_loss)]
fn uniform_placeholder_probs(count: usize) -> Vec<f64> {
    if count == 0 {
        return Vec::new();
    }
    let base = 100 / count;
    let rem = 100 % count;
    (0..count)
        .map(|idx| {
            let hundredths = if idx < rem { base + 1 } else { base };
            (hundredths as f64) / 100.0
        })
        .collect()
}

/// Extract a single JSON object slice from raw or Markdown-fenced local model text.
pub fn extract_json_object_str(raw: &str) -> DecisionResult<&str> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(DecisionError::ResponseIntegrity(
            "local Qwen decision model returned empty output".to_string(),
        ));
    }

    // Search for an embedded Markdown code fence (` ```json ... ``` ` or ` ``` ... ``` `)
    // even when prose precedes it, before falling back to raw `{...}` scanning.
    let candidate = if let Some(open_idx) = trimmed.find("```") {
        let after_open = &trimmed[open_idx + 3..];
        let body = match after_open.find('\n') {
            Some(newline_idx) => &after_open[newline_idx + 1..],
            None => after_open,
        };
        let end = body.find("```").ok_or_else(|| {
            DecisionError::ResponseIntegrity(
                "local Qwen decision model returned an unclosed Markdown code fence".to_string(),
            )
        })?;
        body[..end].trim()
    } else {
        trimmed
    };

    let start = candidate.find('{').ok_or_else(|| {
        DecisionError::ResponseIntegrity(
            "local Qwen decision model output does not contain a JSON object".to_string(),
        )
    })?;

    let mut depth: usize = 0;
    let mut in_string = false;
    let mut escaped = false;
    for (rel_idx, ch) in candidate[start..].char_indices() {
        if in_string {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }
        match ch {
            '"' => in_string = true,
            '{' => depth += 1,
            '}' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    let end = start + rel_idx + ch.len_utf8();
                    let trailing = candidate[end..].trim();
                    if !trailing.is_empty() {
                        return Err(DecisionError::ResponseIntegrity(
                            "local Qwen decision model output contains unexpected trailing text after JSON object".to_string(),
                        ));
                    }
                    return Ok(&candidate[start..end]);
                }
            }
            _ => {}
        }
    }

    Err(DecisionError::ResponseIntegrity(
        "local Qwen decision model returned a truncated JSON object".to_string(),
    ))
}

/// Parse, normalize, and verify raw local Qwen decision output into a [`DecisionResponse`].
#[allow(clippy::cast_precision_loss)]
pub fn parse_and_normalize_llama_output(
    model_id: &str,
    raw: &LlamaDecisionRawOutput,
    request: &DecisionRequest,
    limits: &DecisionProviderLimits,
) -> DecisionResult<DecisionResponse> {
    if raw.content.len() > limits.max_response_body_bytes {
        return Err(DecisionError::ResponseTooLarge {
            limit: limits.max_response_body_bytes,
        });
    }

    let json_slice = extract_json_object_str(&raw.content)?;
    let parsed: serde_json::Value = serde_json::from_str(json_slice).map_err(|err| {
        DecisionError::ResponseIntegrity(format!(
            "local Qwen decision model returned malformed JSON: {err}"
        ))
    })?;

    let mut response = normalize_clef_result(model_id, &parsed, request, limits)?;
    if raw.input_tokens > 0 || raw.output_tokens > 0 {
        let input = raw.input_tokens as f64;
        let output = raw.output_tokens as f64;
        response.usage = UsageReport {
            input,
            output,
            cache_read: 0.0,
            cache_write: 0.0,
            total_tokens: input + output,
            cost: UsageCosting::zero(CostStatus::Actual),
        };
    }

    response.validate_against(request, limits)?;
    Ok(response)
}

// ============================================================================
// Provider & Model
// ============================================================================

/// Local Qwen `llama.cpp` decision provider implementing [`DecisionProvider`].
pub struct LlamaCppDecisionProvider {
    config: LlamaCppDecisionConfig,
    executor: Arc<dyn LlamaDecisionExecutor>,
}

impl fmt::Debug for LlamaCppDecisionProvider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LlamaCppDecisionProvider")
            .field("config", &self.config)
            .finish_non_exhaustive()
    }
}

impl LlamaCppDecisionProvider {
    /// Create a local Qwen decision provider with explicit configuration and executor port.
    #[must_use]
    pub fn with_executor(
        config: LlamaCppDecisionConfig,
        executor: Arc<dyn LlamaDecisionExecutor>,
    ) -> Self {
        Self { config, executor }
    }

    /// Create a local Qwen decision provider backed by a real GGUF file through `llama.cpp`.
    #[cfg(all(feature = "llamacpp", not(target_family = "wasm")))]
    pub fn from_gguf_path(
        model_id: impl Into<String>,
        model_path: impl Into<PathBuf>,
        backend_kind: LlamaBackendKind,
        backend_config: LlamaBackendConfig,
        ctx: Ctx,
    ) -> DecisionResult<Self> {
        let id = model_id.into();
        let path = model_path.into();
        let path_str = path.to_string_lossy().into_owned();
        let executor =
            LlamaCppEngineExecutor::new(id.clone(), path, backend_kind, backend_config, ctx)?;
        let config = LlamaCppDecisionConfig::new()
            .with_model_id(id)
            .with_model_path(path_str);
        Self::with_executor(config, Arc::new(executor)).create(None)
    }

    /// Return the static provider descriptor for local `llama.cpp` decision models.
    #[must_use]
    pub fn provider_descriptor(vision_enabled: bool) -> ModelProviderDescriptor {
        ModelProviderDescriptor {
            id: LLAMACPP_DECISION_PROVIDER_ID,
            name: "llama.cpp Local Qwen Decision",
            reasoning: false,
            api: ModelAPI::Custom(LLAMACPP_DECISION_PROVIDER_ID.to_string()),
            provider: ModelProviders::LLAMACPP,
            base_url: None,
            inputs: if vision_enabled {
                MessageType::TextAndImages
            } else {
                MessageType::Text
            },
            cost: ModelUsageCosting::default(),
            context_window: 0,
            max_tokens: 0,
        }
    }

    fn resolve_model_name(&self, model_id: &ModelId) -> DecisionResult<String> {
        let requested = model_id_to_string(model_id);
        if requested == self.config.model_id {
            Ok(requested)
        } else {
            Err(DecisionError::ModelNotFound(requested))
        }
    }
}

impl DecisionProvider for LlamaCppDecisionProvider {
    type Config = LlamaCppDecisionConfig;
    type Model = LlamaCppDecisionModel;

    #[tracing::instrument(skip(self, config), fields(provider = LLAMACPP_DECISION_PROVIDER_ID))]
    fn create(mut self, config: Option<Self::Config>) -> DecisionResult<Self> {
        if let Some(cfg) = config {
            self.config = cfg;
        }
        self.config.validate()?;
        if self.config.vision_enabled {
            return Err(DecisionError::Unsupported(
                "local llama.cpp multimodal image input is not yet supported".to_string(),
            ));
        }
        tracing::info!(
            provider = LLAMACPP_DECISION_PROVIDER_ID,
            model = %self.config.model_id,
            vision_enabled = self.config.vision_enabled,
            "initialized local Qwen llamacpp decision provider"
        );
        Ok(self)
    }

    #[tracing::instrument(skip(self), fields(provider = LLAMACPP_DECISION_PROVIDER_ID))]
    fn describe(&self) -> DecisionResult<ModelProviderDescriptor> {
        Ok(Self::provider_descriptor(self.config.vision_enabled))
    }

    #[tracing::instrument(skip(self), fields(provider = LLAMACPP_DECISION_PROVIDER_ID, model = %model_id.name()))]
    fn get_model(&self, model_id: ModelId) -> DecisionResult<Self::Model> {
        let model_name = self.resolve_model_name(&model_id)?;
        Ok(LlamaCppDecisionModel {
            config: self.config.clone(),
            model_id,
            model_name,
            executor: Arc::clone(&self.executor),
        })
    }

    #[tracing::instrument(skip(self), fields(provider = LLAMACPP_DECISION_PROVIDER_ID, model = %model_spec.name))]
    fn get_model_by_spec(&self, model_spec: ModelSpec) -> DecisionResult<Self::Model> {
        self.get_model(model_spec.id)
    }

    #[tracing::instrument(skip(self), fields(provider = LLAMACPP_DECISION_PROVIDER_ID, model = %model_id.name()))]
    fn get_one(&self, model_id: ModelId) -> DecisionResult<ModelSpec> {
        let model_name = self.resolve_model_name(&model_id)?;
        Ok(ModelSpec {
            name: model_name,
            id: model_id,
            devices: None,
            model_location: self.config.model_path.as_ref().map(Into::into),
            lora_location: None,
        })
    }

    #[tracing::instrument(skip(self), fields(provider = LLAMACPP_DECISION_PROVIDER_ID))]
    fn get_all(&self) -> DecisionResult<Vec<ModelSpec>> {
        Ok(vec![ModelSpec {
            name: self.config.model_id.clone(),
            id: ModelId::Name(self.config.model_id.clone(), None),
            devices: None,
            model_location: self.config.model_path.as_ref().map(Into::into),
            lora_location: None,
        }])
    }
}

/// Local Qwen `llama.cpp` decision model implementing [`DecisionModel`].
pub struct LlamaCppDecisionModel {
    config: LlamaCppDecisionConfig,
    model_id: ModelId,
    model_name: String,
    executor: Arc<dyn LlamaDecisionExecutor>,
}

impl fmt::Debug for LlamaCppDecisionModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LlamaCppDecisionModel")
            .field("model_name", &self.model_name)
            .field("config", &self.config)
            .finish_non_exhaustive()
    }
}

#[async_trait::async_trait]
impl DecisionModel for LlamaCppDecisionModel {
    fn spec(&self) -> ModelSpec {
        ModelSpec {
            name: self.model_name.clone(),
            id: self.model_id.clone(),
            devices: None,
            model_location: self.config.model_path.as_ref().map(Into::into),
            lora_location: None,
        }
    }

    fn descriptor(&self) -> Option<ModelProviderDescriptor> {
        Some(LlamaCppDecisionProvider::provider_descriptor(
            self.config.vision_enabled,
        ))
    }

    fn costing(&self) -> DecisionResult<UsageReport> {
        Ok(empty_usage_report())
    }

    #[tracing::instrument(
        skip(self, request),
        fields(
            provider = LLAMACPP_DECISION_PROVIDER_ID,
            model = %self.model_name,
            question_count = request.questions.len(),
            asset_count = request.assets.len(),
            vision_enabled = self.config.vision_enabled
        )
    )]
    async fn decide(&self, request: DecisionRequest) -> DecisionResult<DecisionResponse> {
        // 1. Validate request and limits locally before touching the engine.
        request.validate(&self.config.limits)?;

        // 2. Reject multimodal vision requests explicitly until llama.cpp image input is supported.
        if self.config.vision_enabled || !request.assets.is_empty() || request.requires_image_mode()
        {
            tracing::warn!(
                provider = LLAMACPP_DECISION_PROVIDER_ID,
                model = %self.model_name,
                "rejecting unsupported multimodal decision request on local llama.cpp model"
            );
            return Err(DecisionError::Unsupported(
                "local llama.cpp multimodal image input is not yet supported".to_string(),
            ));
        }

        // 3. Reject missing configured model path locally before invoking the engine.
        self.config.validate_model_path_exists()?;

        // 4. Format deterministic System One prompt and enforce request byte budget.
        let prompt =
            build_qwen_decision_prompt(&self.model_name, &request, self.config.max_output_tokens)?;
        let prompt_bytes = prompt.system_prompt.len() + prompt.user_prompt.len();
        if prompt_bytes > self.config.limits.max_request_body_bytes {
            return Err(DecisionError::Validation(format!(
                "rendered local decision prompt size {prompt_bytes} exceeds max_request_body_bytes {}",
                self.config.limits.max_request_body_bytes
            )));
        }

        tracing::debug!(
            provider = LLAMACPP_DECISION_PROVIDER_ID,
            model = %self.model_name,
            prompt_bytes,
            "invoking local Qwen llamacpp decision executor"
        );

        // 5. Execute local inference through the injected or native llamacpp executor.
        let raw_output = self.executor.execute(prompt).await?;

        // 6. Parse, normalize, and verify strict Story 01 response integrity.
        let response = parse_and_normalize_llama_output(
            &self.model_name,
            &raw_output,
            &request,
            &self.config.limits,
        )?;

        tracing::info!(
            provider = LLAMACPP_DECISION_PROVIDER_ID,
            model = %response.model,
            answer_count = response.answers.len(),
            input_tokens = raw_output.input_tokens,
            output_tokens = raw_output.output_tokens,
            "completed local Qwen llamacpp decision evaluation"
        );
        Ok(response)
    }
}

// ============================================================================
// Real Native llama.cpp Engine Executor
// ============================================================================

/// Native `llama.cpp` executor backed by [`LlamaBackends`] and [`crate::backends::llamacpp::LlamaModels`].
#[cfg(all(feature = "llamacpp", not(target_family = "wasm")))]
pub struct LlamaCppEngineExecutor {
    ctx: Ctx,
    backend: LlamaBackends,
    backend_config: LlamaBackendConfig,
    model_spec: ModelSpec,
}

#[cfg(all(feature = "llamacpp", not(target_family = "wasm")))]
impl fmt::Debug for LlamaCppEngineExecutor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LlamaCppEngineExecutor")
            .field("backend_kind", &self.backend.kind())
            .field("model_spec", &self.model_spec)
            .finish_non_exhaustive()
    }
}

#[cfg(all(feature = "llamacpp", not(target_family = "wasm")))]
impl LlamaCppEngineExecutor {
    /// Construct a native `llama.cpp` decision executor for a local GGUF file.
    ///
    /// Rejects blank or nonexistent GGUF paths locally with [`DecisionError::Validation`].
    pub fn new(
        model_id: impl Into<String>,
        model_path: impl Into<PathBuf>,
        backend_kind: LlamaBackendKind,
        backend_config: LlamaBackendConfig,
        ctx: Ctx,
    ) -> DecisionResult<Self> {
        let id = model_id.into();
        if id.trim().is_empty() {
            return Err(DecisionError::Validation(
                "LlamaCppEngineExecutor model_id must not be blank".to_string(),
            ));
        }

        let path = model_path.into();
        if path.as_os_str().is_empty() || !path.is_file() {
            return Err(DecisionError::Validation(format!(
                "local GGUF model file does not exist: {}",
                path.display()
            )));
        }

        let model_spec = ModelSpec {
            name: id.clone(),
            id: ModelId::Name(id, None),
            devices: None,
            model_location: Some(path),
            lora_location: None,
        };

        Ok(Self {
            ctx: ctx.clone(),
            backend: LlamaBackends::new(backend_kind, ctx),
            backend_config,
            model_spec,
        })
    }

    /// Return the configured [`ModelSpec`] for this native engine executor.
    #[must_use]
    pub fn model_spec(&self) -> &ModelSpec {
        &self.model_spec
    }
}

#[cfg(all(feature = "llamacpp", not(target_family = "wasm")))]
type BackgroundJobState<T> = Arc<std::sync::Mutex<(Option<T>, Option<std::task::Waker>)>>;

#[cfg(all(feature = "llamacpp", not(target_family = "wasm")))]
struct BackgroundJobSlot<T> {
    state: BackgroundJobState<T>,
}

#[cfg(all(feature = "llamacpp", not(target_family = "wasm")))]
impl<T> BackgroundJobSlot<T> {
    fn new() -> (Self, BackgroundJobState<T>) {
        let state = Arc::new(std::sync::Mutex::new((None, None)));
        (
            Self {
                state: Arc::clone(&state),
            },
            state,
        )
    }

    fn complete(state: &std::sync::Mutex<(Option<T>, Option<std::task::Waker>)>, value: T) {
        let waker = {
            let mut guard = state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            guard.0 = Some(value);
            guard.1.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
    }
}

#[cfg(all(feature = "llamacpp", not(target_family = "wasm")))]
struct BackgroundJobGuard {
    state: Option<BackgroundJobState<DecisionResult<LlamaDecisionRawOutput>>>,
}

#[cfg(all(feature = "llamacpp", not(target_family = "wasm")))]
impl BackgroundJobGuard {
    fn new(state: BackgroundJobState<DecisionResult<LlamaDecisionRawOutput>>) -> Self {
        Self { state: Some(state) }
    }

    fn complete(mut self, value: DecisionResult<LlamaDecisionRawOutput>) {
        if let Some(state) = self.state.take() {
            BackgroundJobSlot::complete(&state, value);
        }
    }
}

#[cfg(all(feature = "llamacpp", not(target_family = "wasm")))]
impl Drop for BackgroundJobGuard {
    fn drop(&mut self) {
        if let Some(state) = self.state.take() {
            BackgroundJobSlot::complete(
                &state,
                Err(DecisionError::Transport(
                    "llama.cpp background inference job panicked before completing".to_string(),
                )),
            );
        }
    }
}

#[cfg(all(feature = "llamacpp", not(target_family = "wasm")))]
impl<T> std::future::Future for BackgroundJobSlot<T> {
    type Output = T;

    fn poll(
        self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Self::Output> {
        let mut guard = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(value) = guard.0.take() {
            std::task::Poll::Ready(value)
        } else {
            guard.1 = Some(cx.waker().clone());
            std::task::Poll::Pending
        }
    }
}

#[cfg(all(feature = "llamacpp", not(target_family = "wasm")))]
#[async_trait::async_trait]
impl LlamaDecisionExecutor for LlamaCppEngineExecutor {
    #[tracing::instrument(
        skip(self, prompt),
        fields(
            provider = LLAMACPP_DECISION_PROVIDER_ID,
            model = %prompt.model_id,
            max_tokens = prompt.max_tokens
        )
    )]
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    async fn execute(&self, prompt: LlamaDecisionPrompt) -> DecisionResult<LlamaDecisionRawOutput> {
        let Some(path) = self.model_spec.model_location.as_ref() else {
            return Err(DecisionError::Validation(
                "LlamaCppEngineExecutor requires a local GGUF model path".to_string(),
            ));
        };
        if !path.is_file() {
            return Err(DecisionError::Validation(format!(
                "local GGUF model file does not exist: {}",
                path.display()
            )));
        }

        let env = self.ctx.require_env().map_err(|err| {
            DecisionError::Validation(format!(
                "missing runtime environment for local llama.cpp ID generation: {err}"
            ))
        })?;
        let message_id = env.ids().next_id();

        let backend = self.backend.clone();
        let backend_config = self.backend_config.clone();
        let model_spec = self.model_spec.clone();

        let (slot, state) = BackgroundJobSlot::new();
        let guard = BackgroundJobGuard::new(state);
        foundation_core::valtron::run_background_job(move || {
            let outcome = (|| -> DecisionResult<LlamaDecisionRawOutput> {
                let loaded_model =
                    backend
                        .load_model(model_spec, &backend_config)
                        .map_err(|err| {
                            DecisionError::Transport(format!(
                                "failed to load local GGUF model: {err}"
                            ))
                        })?;

                let interaction = ModelInteraction {
                    system_prompt: Some(prompt.system_prompt),
                    soul: None,
                    tools_shed: ToolDeclarations::default(),
                    messages: vec![Messages::User {
                        id: message_id,
                        role: MessageRole::User,
                        content: UserModelContent::Text(TextContent {
                            content: prompt.user_prompt,
                            signature: None,
                        }),
                        signature: None,
                    }],
                    chat_template: None,
                    tool_choice: None,
                };

                let params = ModelParams {
                    max_tokens: prompt.max_tokens as usize,
                    temperature: 0.0,
                    top_p: 1.0,
                    top_k: 1.0,
                    repeat_penalty: 1.0,
                    seed: Some(0),
                    ..ModelParams::default()
                };

                let messages = loaded_model
                    .generate(interaction, Some(params))
                    .map_err(|err| {
                        DecisionError::Transport(format!(
                            "local llama.cpp decision inference failed: {err}"
                        ))
                    })?;

                let mut content = String::new();
                let mut input_tokens: u64 = 0;
                let mut output_tokens: u64 = 0;

                for msg in messages {
                    if let Messages::Assistant {
                        content: ModelOutput::Text(text),
                        usage,
                        ..
                    } = msg
                    {
                        content.push_str(&text.content);
                        if usage.input.is_finite() && usage.input >= 0.0 {
                            input_tokens = input_tokens.saturating_add(usage.input as u64);
                        }
                        if usage.output.is_finite() && usage.output >= 0.0 {
                            output_tokens = output_tokens.saturating_add(usage.output as u64);
                        }
                    }
                }

                if content.trim().is_empty() {
                    return Err(DecisionError::ResponseIntegrity(
                        "local llama.cpp decision engine returned empty assistant content"
                            .to_string(),
                    ));
                }

                Ok(LlamaDecisionRawOutput {
                    content,
                    input_tokens,
                    output_tokens,
                })
            })();
            guard.complete(outcome);
        })
        .map_err(|err| {
            DecisionError::Transport(format!(
                "failed to schedule local llama.cpp inference job: {err}"
            ))
        })?;

        slot.await
    }
}
