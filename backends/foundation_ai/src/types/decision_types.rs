//! Shared decision provider and decision model contracts.
//!
//! A decision provider evaluates application state against named typed questions in one pass.
//! This module keeps decision contracts separate from conversational chat contracts.

use std::collections::BTreeMap;

use derive_more::{Display, Error};
use serde::{Deserialize, Serialize};

use super::base_types::{
    AuthProvider, ImageContent, MimeType, ModelId, ModelProviderDescriptor, ModelSpec, UsageReport,
};

/// Result alias for decision provider and decision model operations.
pub type DecisionResult<T> = Result<T, DecisionError>;

/// Typed failure returned by decision providers, routers, and models.
#[derive(Debug, Clone, PartialEq, Eq, Display, Error)]
pub enum DecisionError {
    /// Local validation failed before remote transmission.
    #[display("decision validation error: {_0}")]
    Validation(#[error(not(source))] String),
    /// Required provider credentials are missing or blank.
    #[display("missing decision provider credentials: {_0}")]
    MissingCredentials(#[error(not(source))] String),
    /// The requested decision model identifier does not exist.
    #[display("decision model not found: {_0}")]
    ModelNotFound(#[error(not(source))] String),
    /// The remote service rejected authentication credentials.
    #[display("decision authentication failed with status {status}: {body}")]
    Authentication { status: u16, body: String },
    /// The remote service returned a non-success HTTP status.
    #[display("decision remote HTTP error {status}: {body}")]
    RemoteHttp { status: u16, body: String },
    /// The remote evaluation exceeded the configured timeout.
    #[display("decision request timed out: {_0}")]
    Timeout(#[error(not(source))] String),
    /// The remote success response exceeded the configured byte limit.
    #[display("decision response body exceeded limit of {limit} bytes")]
    ResponseTooLarge { limit: usize },
    /// The underlying network transport failed.
    #[display("decision transport error: {_0}")]
    Transport(#[error(not(source))] String),
    /// The remote response violated schema, key-set, or numeric integrity rules.
    #[display("decision response integrity error: {_0}")]
    ResponseIntegrity(#[error(not(source))] String),
    /// An explicit routing rule references an unregistered provider.
    #[display("routing rule references unregistered provider {provider} for model {model}")]
    RuleMismatch { model: String, provider: String },
}

/// Configurable timeouts, payload caps, and numeric tolerances for decision providers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DecisionProviderLimits {
    /// Total request timeout in milliseconds.
    /// Defaults to 30,000 ms (30 seconds), matching Caddy and Go `net/http` defaults.
    pub request_timeout_ms: u64,
    /// Maximum serialized request payload size in bytes.
    /// Defaults to 10 MiB, matching common API gateway payload defaults.
    pub max_request_body_bytes: usize,
    /// Maximum byte size for one image asset (decoded or encoded).
    /// Defaults to 16 MiB, matching upstream `TypeSafe` image limits.
    pub max_asset_bytes: usize,
    /// Maximum number of attached image assets per request.
    /// Defaults to 16 assets.
    pub max_asset_count: usize,
    /// Maximum success response body size in bytes.
    /// Defaults to 4 MiB.
    pub max_response_body_bytes: usize,
    /// Maximum error response body size in bytes.
    /// Defaults to 16 KiB.
    pub max_error_body_bytes: usize,
    /// Allowed absolute deviation from `1.0` for probability distributions.
    /// Defaults to `0.02`.
    pub probability_sum_tolerance: f64,
}

impl Default for DecisionProviderLimits {
    fn default() -> Self {
        Self {
            request_timeout_ms: 30_000,
            max_request_body_bytes: 10 * 1024 * 1024,
            max_asset_bytes: 16 * 1024 * 1024,
            max_asset_count: 16,
            max_response_body_bytes: 4 * 1024 * 1024,
            max_error_body_bytes: 16 * 1024,
            probability_sum_tolerance: 0.02,
        }
    }
}

impl DecisionProviderLimits {
    /// Create limits with documented default values.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the request timeout in milliseconds.
    #[must_use]
    pub fn with_request_timeout_ms(mut self, ms: u64) -> Self {
        self.request_timeout_ms = ms;
        self
    }

    /// Set the maximum serialized request payload size in bytes.
    #[must_use]
    pub fn with_max_request_body_bytes(mut self, bytes: usize) -> Self {
        self.max_request_body_bytes = bytes;
        self
    }

    /// Set the maximum image asset size in bytes.
    #[must_use]
    pub fn with_max_asset_bytes(mut self, bytes: usize) -> Self {
        self.max_asset_bytes = bytes;
        self
    }

    /// Set the maximum number of image assets per request.
    #[must_use]
    pub fn with_max_asset_count(mut self, count: usize) -> Self {
        self.max_asset_count = count;
        self
    }

    /// Set the maximum success response body size in bytes.
    #[must_use]
    pub fn with_max_response_body_bytes(mut self, bytes: usize) -> Self {
        self.max_response_body_bytes = bytes;
        self
    }

    /// Set the maximum error response body size in bytes.
    #[must_use]
    pub fn with_max_error_body_bytes(mut self, bytes: usize) -> Self {
        self.max_error_body_bytes = bytes;
        self
    }

    /// Set the allowed deviation from `1.0` for probability distributions.
    #[must_use]
    pub fn with_probability_sum_tolerance(mut self, tolerance: f64) -> Self {
        self.probability_sum_tolerance = tolerance;
        self
    }

    /// Validate all configured limits.
    pub fn validate(&self) -> DecisionResult<()> {
        if self.request_timeout_ms == 0 {
            return Err(DecisionError::Validation(
                "request_timeout_ms must be at least 1".to_string(),
            ));
        }
        if self.max_request_body_bytes == 0 {
            return Err(DecisionError::Validation(
                "max_request_body_bytes must be at least 1".to_string(),
            ));
        }
        if self.max_asset_bytes == 0 {
            return Err(DecisionError::Validation(
                "max_asset_bytes must be at least 1".to_string(),
            ));
        }
        if self.max_asset_count == 0 {
            return Err(DecisionError::Validation(
                "max_asset_count must be at least 1".to_string(),
            ));
        }
        if self.max_response_body_bytes == 0 {
            return Err(DecisionError::Validation(
                "max_response_body_bytes must be at least 1".to_string(),
            ));
        }
        if self.max_error_body_bytes == 0 {
            return Err(DecisionError::Validation(
                "max_error_body_bytes must be at least 1".to_string(),
            ));
        }
        if !self.probability_sum_tolerance.is_finite()
            || self.probability_sum_tolerance < 0.0
            || self.probability_sum_tolerance > 0.1
        {
            return Err(DecisionError::Validation(
                "probability_sum_tolerance must be finite and between 0.0 and 0.1".to_string(),
            ));
        }
        Ok(())
    }
}

/// Application state evaluated by a decision model.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DecisionState {
    /// Non-blank plain text state.
    Text(String),
    /// Structured JSON object or array with finite numbers.
    Structured(serde_json::Value),
}

impl DecisionState {
    /// Build a plain text state.
    #[must_use]
    pub fn text(value: impl Into<String>) -> Self {
        Self::Text(value.into())
    }

    /// Build a structured JSON state.
    #[must_use]
    pub fn structured(value: serde_json::Value) -> Self {
        Self::Structured(value)
    }

    /// Validate that the state is non-empty and contains only finite numbers.
    pub fn validate(&self) -> DecisionResult<()> {
        match self {
            Self::Text(text) => {
                if text.trim().is_empty() {
                    return Err(DecisionError::Validation(
                        "decision text state must not be blank".to_string(),
                    ));
                }
                Ok(())
            }
            Self::Structured(value) => validate_structured_state(value),
        }
    }
}

fn validate_structured_state(value: &serde_json::Value) -> DecisionResult<()> {
    match value {
        serde_json::Value::Object(map) => {
            for val in map.values() {
                validate_json_numbers(val)?;
            }
            Ok(())
        }
        serde_json::Value::Array(items) => {
            for item in items {
                validate_json_numbers(item)?;
            }
            Ok(())
        }
        serde_json::Value::Null => Err(DecisionError::Validation(
            "structured decision state must not be null".to_string(),
        )),
        serde_json::Value::String(text) if text.trim().is_empty() => Err(
            DecisionError::Validation("structured decision state must not be blank".to_string()),
        ),
        _ => Err(DecisionError::Validation(
            "structured decision state must be a JSON object or array".to_string(),
        )),
    }
}

fn validate_json_numbers(value: &serde_json::Value) -> DecisionResult<()> {
    match value {
        serde_json::Value::Number(num) => {
            if !num.as_f64().is_some_and(f64::is_finite) {
                return Err(DecisionError::Validation(
                    "structured decision state contains a non-finite number".to_string(),
                ));
            }
            Ok(())
        }
        serde_json::Value::Array(items) => {
            for item in items {
                validate_json_numbers(item)?;
            }
            Ok(())
        }
        serde_json::Value::Object(map) => {
            for val in map.values() {
                validate_json_numbers(val)?;
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

/// Supported image formats for decision image assets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DecisionImageFormat {
    /// Portable Network Graphics (PNG).
    Png,
    /// Joint Photographic Experts Group (`jpg`).
    Jpg,
    /// Joint Photographic Experts Group (`jpeg`).
    Jpeg,
}

impl DecisionImageFormat {
    /// Parse a format string case-insensitively (`png`, `jpg`, or `jpeg`).
    pub fn from_format_str(value: &str) -> DecisionResult<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "png" => Ok(Self::Png),
            "jpg" => Ok(Self::Jpg),
            "jpeg" => Ok(Self::Jpeg),
            other => Err(DecisionError::Validation(format!(
                "unsupported decision image format: {other}"
            ))),
        }
    }

    /// Convert a shared `MimeType` into a supported `DecisionImageFormat`.
    pub fn from_mime_type(mime: &MimeType) -> DecisionResult<Self> {
        match mime {
            MimeType::ImagePng => Ok(Self::Png),
            MimeType::ImageJpeg => Ok(Self::Jpeg),
            MimeType::Custom(raw) => match raw.trim().to_ascii_lowercase().as_str() {
                "image/png" => Ok(Self::Png),
                "image/jpeg" => Ok(Self::Jpeg),
                "image/jpg" => Ok(Self::Jpg),
                other => Err(DecisionError::Validation(format!(
                    "unsupported decision image MIME type: {other}"
                ))),
            },
            other => Err(DecisionError::Validation(format!(
                "unsupported decision image MIME type: {other:?}"
            ))),
        }
    }

    /// Return the wire format string (`png`, `jpg`, or `jpeg`).
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpg => "jpg",
            Self::Jpeg => "jpeg",
        }
    }

    /// Return the matching `MimeType`.
    #[must_use]
    pub const fn mime_type(&self) -> MimeType {
        match self {
            Self::Png => MimeType::ImagePng,
            Self::Jpg | Self::Jpeg => MimeType::ImageJpeg,
        }
    }
}

/// Encoded or raw byte payload for a decision image asset.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DecisionImageData {
    /// Standard Base64-encoded image bytes.
    Base64(String),
    /// Raw image bytes encoded to Base64 during serialization.
    Bytes(Vec<u8>),
}

impl DecisionImageData {
    /// Validate the payload against `max_asset_bytes` and return standard Base64 text.
    pub fn to_base64_checked(&self, max_asset_bytes: usize) -> DecisionResult<String> {
        match self {
            Self::Bytes(bytes) => {
                if bytes.is_empty() {
                    return Err(DecisionError::Validation(
                        "decision image asset payload must not be empty".to_string(),
                    ));
                }
                if bytes.len() > max_asset_bytes {
                    return Err(DecisionError::Validation(format!(
                        "decision image asset byte length {} exceeds max_asset_bytes {}",
                        bytes.len(),
                        max_asset_bytes
                    )));
                }
                let encoded = encode_base64(bytes);
                if encoded.len() > max_asset_bytes {
                    return Err(DecisionError::Validation(format!(
                        "encoded decision image asset length {} exceeds max_asset_bytes {}",
                        encoded.len(),
                        max_asset_bytes
                    )));
                }
                Ok(encoded)
            }
            Self::Base64(text) => {
                if text.is_empty() {
                    return Err(DecisionError::Validation(
                        "decision image asset Base64 payload must not be empty".to_string(),
                    ));
                }
                if text.len() > max_asset_bytes {
                    return Err(DecisionError::Validation(format!(
                        "encoded decision image asset length {} exceeds max_asset_bytes {}",
                        text.len(),
                        max_asset_bytes
                    )));
                }
                let decoded_len = validate_base64_decoded_len(text)?;
                if decoded_len == 0 {
                    return Err(DecisionError::Validation(
                        "decision image asset Base64 payload decodes to zero bytes".to_string(),
                    ));
                }
                if decoded_len > max_asset_bytes {
                    return Err(DecisionError::Validation(format!(
                        "decoded decision image asset length {decoded_len} exceeds max_asset_bytes {max_asset_bytes}"
                    )));
                }
                Ok(text.clone())
            }
        }
    }
}

/// Named image asset attached to a decision request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DecisionAsset {
    /// Image format (`png`, `jpg`, or `jpeg`).
    pub format: DecisionImageFormat,
    /// Image byte payload.
    pub data: DecisionImageData,
}

impl DecisionAsset {
    /// Create a decision asset from format and payload.
    #[must_use]
    pub fn new(format: DecisionImageFormat, data: DecisionImageData) -> Self {
        Self { format, data }
    }

    /// Create a decision asset from raw bytes.
    #[must_use]
    pub fn from_bytes(format: DecisionImageFormat, bytes: Vec<u8>) -> Self {
        Self {
            format,
            data: DecisionImageData::Bytes(bytes),
        }
    }

    /// Create a decision asset from Base64 text.
    #[must_use]
    pub fn from_base64(format: DecisionImageFormat, b64: impl Into<String>) -> Self {
        Self {
            format,
            data: DecisionImageData::Base64(b64.into()),
        }
    }

    /// Convert an existing `foundation_ai` `ImageContent` into a `DecisionAsset`.
    pub fn from_image_content(image: &ImageContent) -> DecisionResult<Self> {
        let format = DecisionImageFormat::from_mime_type(&image.mime_type)?;
        let decoded_len = validate_base64_decoded_len(&image.b64)?;
        if decoded_len == 0 {
            return Err(DecisionError::Validation(
                "image content Base64 payload must not be empty".to_string(),
            ));
        }
        Ok(Self {
            format,
            data: DecisionImageData::Base64(image.b64.clone()),
        })
    }

    /// Validate this asset against the configured provider limits.
    pub fn validate(&self, limits: &DecisionProviderLimits) -> DecisionResult<()> {
        let _ = self.data.to_base64_checked(limits.max_asset_bytes)?;
        Ok(())
    }
}

/// One typed decision evaluation question.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DecisionQuestion {
    /// Binary yes-or-no evaluation with independently optional criteria.
    Noul {
        /// Evaluation instructions.
        instructions: String,
        /// Optional description of what counts as true.
        true_criterion: Option<String>,
        /// Optional description of what counts as false.
        false_criterion: Option<String>,
    },
    /// Discrete selection over 1 to 255 named options.
    Choice {
        /// Evaluation instructions.
        instructions: String,
        /// Option keys mapped to optional descriptions.
        criteria: BTreeMap<String, Option<String>>,
    },
    /// Ordered rubric over 2 to 10 non-blank levels.
    Score {
        /// Evaluation instructions.
        instructions: String,
        /// Ordered rubric levels indexed `"0"` through `"N - 1"`.
        criteria: Vec<String>,
    },
    /// Visual object localization over an attached image asset.
    Box {
        /// Localization instructions referencing an attached image asset.
        instructions: String,
    },
}

impl DecisionQuestion {
    /// Build a `noul` question.
    #[must_use]
    pub fn noul(
        instructions: impl Into<String>,
        true_criterion: Option<&str>,
        false_criterion: Option<&str>,
    ) -> Self {
        Self::Noul {
            instructions: instructions.into(),
            true_criterion: true_criterion.map(ToString::to_string),
            false_criterion: false_criterion.map(ToString::to_string),
        }
    }

    /// Build a `choice` question.
    #[must_use]
    pub fn choice(
        instructions: impl Into<String>,
        criteria: BTreeMap<String, Option<String>>,
    ) -> Self {
        Self::Choice {
            instructions: instructions.into(),
            criteria,
        }
    }

    /// Build a `score` question.
    #[must_use]
    pub fn score(instructions: impl Into<String>, criteria: Vec<String>) -> Self {
        Self::Score {
            instructions: instructions.into(),
            criteria,
        }
    }

    /// Build a `box` localization question.
    #[must_use]
    pub fn bounding_box(instructions: impl Into<String>) -> Self {
        Self::Box {
            instructions: instructions.into(),
        }
    }

    /// Validate this question locally against primitive bounds and asset availability.
    pub fn validate(&self, has_assets: bool) -> DecisionResult<()> {
        match self {
            Self::Noul {
                instructions,
                true_criterion,
                false_criterion,
            } => {
                if instructions.trim().is_empty() {
                    return Err(DecisionError::Validation(
                        "noul question instructions must not be blank".to_string(),
                    ));
                }
                if let Some(t) = true_criterion {
                    if t.trim().is_empty() {
                        return Err(DecisionError::Validation(
                            "noul true_criterion must not be blank when present".to_string(),
                        ));
                    }
                }
                if let Some(f) = false_criterion {
                    if f.trim().is_empty() {
                        return Err(DecisionError::Validation(
                            "noul false_criterion must not be blank when present".to_string(),
                        ));
                    }
                }
                Ok(())
            }
            Self::Choice {
                instructions,
                criteria,
            } => {
                if instructions.trim().is_empty() {
                    return Err(DecisionError::Validation(
                        "choice question instructions must not be blank".to_string(),
                    ));
                }
                if criteria.is_empty() || criteria.len() > 255 {
                    return Err(DecisionError::Validation(format!(
                        "choice question must have between 1 and 255 options, got {}",
                        criteria.len()
                    )));
                }
                for key in criteria.keys() {
                    if key.trim().is_empty() {
                        return Err(DecisionError::Validation(
                            "choice option key must not be blank".to_string(),
                        ));
                    }
                }
                Ok(())
            }
            Self::Score {
                instructions,
                criteria,
            } => {
                if instructions.trim().is_empty() {
                    return Err(DecisionError::Validation(
                        "score question instructions must not be blank".to_string(),
                    ));
                }
                if criteria.len() < 2 || criteria.len() > 10 {
                    return Err(DecisionError::Validation(format!(
                        "score question must have between 2 and 10 levels, got {}",
                        criteria.len()
                    )));
                }
                for level in criteria {
                    if level.trim().is_empty() {
                        return Err(DecisionError::Validation(
                            "score rubric level must not be blank".to_string(),
                        ));
                    }
                }
                Ok(())
            }
            Self::Box { instructions } => {
                if instructions.trim().is_empty() {
                    return Err(DecisionError::Validation(
                        "box question instructions must not be blank".to_string(),
                    ));
                }
                if !has_assets {
                    return Err(DecisionError::Validation(
                        "box question requires at least one attached image asset".to_string(),
                    ));
                }
                Ok(())
            }
        }
    }
}

/// Complete single-pass input bundle submitted to `DecisionModel::decide`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DecisionRequest {
    /// Application state to evaluate.
    pub state: DecisionState,
    /// Optional named image assets. An empty map means zero attached images.
    #[serde(default)]
    pub assets: BTreeMap<String, DecisionAsset>,
    /// Non-empty map of named typed questions.
    pub questions: BTreeMap<String, DecisionQuestion>,
}

impl DecisionRequest {
    /// Create a decision request with state and questions.
    #[must_use]
    pub fn new(state: DecisionState, questions: BTreeMap<String, DecisionQuestion>) -> Self {
        Self {
            state,
            assets: BTreeMap::new(),
            questions,
        }
    }

    /// Attach one named image asset.
    #[must_use]
    pub fn with_asset(mut self, key: impl Into<String>, asset: DecisionAsset) -> Self {
        self.assets.insert(key.into(), asset);
        self
    }

    /// Attach a map of named image assets.
    #[must_use]
    pub fn with_assets(mut self, assets: BTreeMap<String, DecisionAsset>) -> Self {
        self.assets = assets;
        self
    }

    /// Return true when image evaluation mode must be enabled on the remote request.
    #[must_use]
    pub fn requires_image_mode(&self) -> bool {
        !self.assets.is_empty()
            || self
                .questions
                .values()
                .any(|question| matches!(question, DecisionQuestion::Box { .. }))
    }

    /// Validate the complete decision request locally before transmission.
    pub fn validate(&self, limits: &DecisionProviderLimits) -> DecisionResult<()> {
        limits.validate()?;
        self.state.validate()?;

        if self.assets.len() > limits.max_asset_count {
            return Err(DecisionError::Validation(format!(
                "attached image asset count {} exceeds max_asset_count {}",
                self.assets.len(),
                limits.max_asset_count
            )));
        }

        for (asset_key, asset) in &self.assets {
            if asset_key.trim().is_empty() {
                return Err(DecisionError::Validation(
                    "decision asset key must not be blank".to_string(),
                ));
            }
            asset.validate(limits)?;
        }

        if self.questions.is_empty() {
            return Err(DecisionError::Validation(
                "decision request must contain at least one question".to_string(),
            ));
        }

        let has_assets = !self.assets.is_empty();
        for (question_id, question) in &self.questions {
            if question_id.trim().is_empty() {
                return Err(DecisionError::Validation(
                    "decision question key must not be blank".to_string(),
                ));
            }
            question.validate(has_assets)?;
        }

        Ok(())
    }
}

/// Fractional bounding box coordinates in `[0.0, 1.0]`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DecisionBox {
    /// Left edge fraction in `[0.0, 1.0]`.
    pub left: f64,
    /// Top edge fraction in `[0.0, 1.0]`.
    pub top: f64,
    /// Right edge fraction in `[0.0, 1.0]`.
    pub right: f64,
    /// Bottom edge fraction in `[0.0, 1.0]`.
    pub bottom: f64,
}

impl DecisionBox {
    /// Validate that coordinates are finite and non-degenerate in `[0.0, 1.0]`.
    pub fn validate(&self) -> DecisionResult<()> {
        let coords = [self.left, self.top, self.right, self.bottom];
        if !coords.iter().all(|c| c.is_finite()) {
            return Err(DecisionError::ResponseIntegrity(
                "bounding box coordinates must be finite".to_string(),
            ));
        }
        if !(0.0 <= self.left && self.left < self.right && self.right <= 1.0) {
            return Err(DecisionError::ResponseIntegrity(format!(
                "bounding box horizontal bounds invalid: left={}, right={}",
                self.left, self.right
            )));
        }
        if !(0.0 <= self.top && self.top < self.bottom && self.bottom <= 1.0) {
            return Err(DecisionError::ResponseIntegrity(format!(
                "bounding box vertical bounds invalid: top={}, bottom={}",
                self.top, self.bottom
            )));
        }
        Ok(())
    }
}

/// Verified typed answer returned for one requested decision question.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum DecisionAnswer {
    /// Calibrated probability `P(true)` in `[0.0, 1.0]`.
    Noul { probability: f64 },
    /// Winning choice key, confidence score, and per-option probabilities.
    Choice {
        choice: String,
        confidence: f64,
        probabilities: BTreeMap<String, f64>,
    },
    /// Weighted score in `[0.0, N - 1]`, confidence, 0-based legend, and level probabilities.
    Score {
        score: f64,
        confidence: f64,
        legend: BTreeMap<String, String>,
        probabilities: BTreeMap<String, f64>,
    },
    /// Localized fractional bounding box and optional confidence score.
    Box {
        bbox: DecisionBox,
        confidence: Option<f64>,
    },
}

/// Verified response returned by `DecisionModel::decide`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DecisionResponse {
    /// Resolved remote model identifier.
    pub model: String,
    /// Verified answers keyed by exact requested question identifiers.
    pub answers: BTreeMap<String, DecisionAnswer>,
    /// Token usage report for the evaluation call.
    pub usage: UsageReport,
}

impl DecisionResponse {
    /// Verify exact key-set bijection, primitive match, finite bounds, and probability sums.
    pub fn validate_against(
        &self,
        request: &DecisionRequest,
        limits: &DecisionProviderLimits,
    ) -> DecisionResult<()> {
        if self.model.trim().is_empty() {
            return Err(DecisionError::ResponseIntegrity(
                "decision response model identifier must not be blank".to_string(),
            ));
        }

        validate_usage_report(&self.usage)?;

        if self.answers.len() != request.questions.len() {
            return Err(DecisionError::ResponseIntegrity(format!(
                "decision response answer count {} does not match requested question count {}",
                self.answers.len(),
                request.questions.len()
            )));
        }

        for (question_id, question) in &request.questions {
            let answer = self.answers.get(question_id).ok_or_else(|| {
                DecisionError::ResponseIntegrity(format!(
                    "decision response omitted requested question '{question_id}'"
                ))
            })?;
            validate_answer_for_question(question_id, question, answer, limits)?;
        }

        Ok(())
    }
}

fn validate_usage_report(usage: &UsageReport) -> DecisionResult<()> {
    let counts = [
        usage.input,
        usage.output,
        usage.cache_read,
        usage.cache_write,
        usage.total_tokens,
    ];
    if !counts.iter().all(|v| v.is_finite() && *v >= 0.0) {
        return Err(DecisionError::ResponseIntegrity(
            "decision usage report contains negative or non-finite token counts".to_string(),
        ));
    }
    Ok(())
}

fn validate_unit_float(label: &str, value: f64) -> DecisionResult<()> {
    if !value.is_finite() || !(0.0..=1.0).contains(&value) {
        return Err(DecisionError::ResponseIntegrity(format!(
            "{label} must be finite and within [0.0, 1.0], got {value}"
        )));
    }
    Ok(())
}

fn validate_answer_for_question(
    question_id: &str,
    question: &DecisionQuestion,
    answer: &DecisionAnswer,
    limits: &DecisionProviderLimits,
) -> DecisionResult<()> {
    match (question, answer) {
        (DecisionQuestion::Noul { .. }, DecisionAnswer::Noul { probability }) => {
            validate_unit_float(&format!("noul '{question_id}' probability"), *probability)
        }
        (
            DecisionQuestion::Choice { criteria, .. },
            DecisionAnswer::Choice {
                choice,
                confidence,
                probabilities,
            },
        ) => {
            if !criteria.contains_key(choice) {
                return Err(DecisionError::ResponseIntegrity(format!(
                    "choice '{question_id}' winner '{choice}' is not in requested criteria"
                )));
            }
            validate_unit_float(&format!("choice '{question_id}' confidence"), *confidence)?;
            if probabilities.len() != criteria.len() {
                return Err(DecisionError::ResponseIntegrity(format!(
                    "choice '{question_id}' probabilities key count {} does not match criteria count {}",
                    probabilities.len(),
                    criteria.len()
                )));
            }
            let mut sum = 0.0;
            for key in criteria.keys() {
                let prob = probabilities.get(key).ok_or_else(|| {
                    DecisionError::ResponseIntegrity(format!(
                        "choice '{question_id}' probabilities omitted requested option '{key}'"
                    ))
                })?;
                validate_unit_float(&format!("choice '{question_id}' option '{key}'"), *prob)?;
                sum += *prob;
            }
            if (sum - 1.0).abs() > limits.probability_sum_tolerance {
                return Err(DecisionError::ResponseIntegrity(format!(
                    "choice '{question_id}' probabilities sum {sum} deviates from 1.0 beyond tolerance {}",
                    limits.probability_sum_tolerance
                )));
            }
            Ok(())
        }
        (
            DecisionQuestion::Score { criteria, .. },
            DecisionAnswer::Score {
                score,
                confidence,
                legend,
                probabilities,
            },
        ) => {
            let level_count = criteria.len();
            let max_score = (level_count - 1) as f64;
            if !score.is_finite() || *score < 0.0 || *score > max_score {
                return Err(DecisionError::ResponseIntegrity(format!(
                    "score '{question_id}' value {score} must be finite and in [0.0, {max_score}]"
                )));
            }
            validate_unit_float(&format!("score '{question_id}' confidence"), *confidence)?;
            if legend.len() != level_count {
                return Err(DecisionError::ResponseIntegrity(format!(
                    "score '{question_id}' legend count {} does not match rubric level count {level_count}",
                    legend.len()
                )));
            }
            if probabilities.len() != level_count {
                return Err(DecisionError::ResponseIntegrity(format!(
                    "score '{question_id}' probabilities count {} does not match rubric level count {level_count}",
                    probabilities.len()
                )));
            }
            let mut sum = 0.0;
            for idx in 0..level_count {
                let key = idx.to_string();
                if !legend.contains_key(&key) {
                    return Err(DecisionError::ResponseIntegrity(format!(
                        "score '{question_id}' legend omitted index '{key}'"
                    )));
                }
                let prob = probabilities.get(&key).ok_or_else(|| {
                    DecisionError::ResponseIntegrity(format!(
                        "score '{question_id}' probabilities omitted index '{key}'"
                    ))
                })?;
                validate_unit_float(&format!("score '{question_id}' level '{key}'"), *prob)?;
                sum += *prob;
            }
            if (sum - 1.0).abs() > limits.probability_sum_tolerance {
                return Err(DecisionError::ResponseIntegrity(format!(
                    "score '{question_id}' probabilities sum {sum} deviates from 1.0 beyond tolerance {}",
                    limits.probability_sum_tolerance
                )));
            }
            Ok(())
        }
        (DecisionQuestion::Box { .. }, DecisionAnswer::Box { bbox, confidence }) => {
            bbox.validate()?;
            if let Some(conf) = confidence {
                validate_unit_float(&format!("box '{question_id}' confidence"), *conf)?;
            }
            Ok(())
        }
        _ => Err(DecisionError::ResponseIntegrity(format!(
            "answer type mismatch for question '{question_id}'"
        ))),
    }
}

/// Provider trait for discovering and creating decision models.
pub trait DecisionProvider: Send + Sync {
    /// Configuration type supplying credentials and limits.
    type Config: AuthProvider;
    /// Concrete decision model produced by this provider.
    type Model: DecisionModel;

    /// Initialize this provider with optional configuration.
    fn create(self, config: Option<Self::Config>) -> DecisionResult<Self>
    where
        Self: Sized;

    /// Describe this decision provider.
    fn describe(&self) -> DecisionResult<ModelProviderDescriptor>;

    /// Resolve a ready decision model by model identifier.
    fn get_model(&self, model_id: ModelId) -> DecisionResult<Self::Model>;

    /// Resolve a ready decision model from a model specification.
    fn get_model_by_spec(&self, model_spec: ModelSpec) -> DecisionResult<Self::Model>;

    /// Return the model specification for one model identifier.
    fn get_one(&self, model_id: ModelId) -> DecisionResult<ModelSpec>;

    /// Return all available decision model specifications.
    fn get_all(&self) -> DecisionResult<Vec<ModelSpec>>;
}

/// Object-safe asynchronous decision model trait.
#[async_trait::async_trait]
pub trait DecisionModel: Send + Sync {
    /// Return the model specification for this decision model.
    fn spec(&self) -> ModelSpec;

    /// Return the provider descriptor when available.
    fn descriptor(&self) -> Option<ModelProviderDescriptor>;

    /// Return baseline usage costing for this decision model.
    fn costing(&self) -> DecisionResult<UsageReport>;

    /// Evaluate a decision request in one pass and return verified typed answers.
    async fn decide(&self, request: DecisionRequest) -> DecisionResult<DecisionResponse>;
}

/// Boxed object-safe decision model handle.
pub type BoxDecisionModel = Box<dyn DecisionModel + Send + Sync>;

/// Encode raw bytes as standard RFC 4648 Base64 with `=` padding.
fn encode_base64(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0];
        let b1 = if chunk.len() > 1 { chunk[1] } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] } else { 0 };

        out.push(TABLE[(b0 >> 2) as usize] as char);
        out.push(TABLE[(((b0 & 0x03) << 4) | (b1 >> 4)) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[(((b1 & 0x0F) << 2) | (b2 >> 6)) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(b2 & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

/// Validate standard RFC 4648 Base64 text and return its decoded byte length.
fn validate_base64_decoded_len(input: &str) -> DecisionResult<usize> {
    let bytes = input.as_bytes();
    if bytes.is_empty() || !bytes.len().is_multiple_of(4) {
        return Err(DecisionError::Validation(
            "invalid Base64 image payload length".to_string(),
        ));
    }

    let mut padding = 0usize;
    for (idx, &ch) in bytes.iter().enumerate() {
        let is_valid_char = ch.is_ascii_alphanumeric() || ch == b'+' || ch == b'/';
        if is_valid_char {
            if padding > 0 {
                return Err(DecisionError::Validation(
                    "invalid Base64 image payload: data after padding".to_string(),
                ));
            }
        } else if ch == b'=' {
            if idx < bytes.len() - 2 {
                return Err(DecisionError::Validation(
                    "invalid Base64 image payload: unexpected padding position".to_string(),
                ));
            }
            padding += 1;
        } else {
            return Err(DecisionError::Validation(
                "invalid Base64 image payload: illegal character".to_string(),
            ));
        }
    }

    if padding > 2 {
        return Err(DecisionError::Validation(
            "invalid Base64 image payload: too many padding characters".to_string(),
        ));
    }

    Ok((bytes.len() / 4) * 3 - padding)
}
