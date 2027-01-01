//! Decision model catalog trait and protobuf wire conversions.
//!
//! Keeps System One decision evaluation separate from conversational chat
//! catalogs while reusing the shared `AgentRpcError` taxonomy.

use std::collections::BTreeMap;

use foundation_ai::types::{
    BoxDecisionModel, DecisionAnswer, DecisionAsset, DecisionBox, DecisionError, DecisionImageData,
    DecisionImageFormat, DecisionQuestion, DecisionRequest, DecisionResponse, DecisionState,
    ModelId,
};

use crate::core::model::ModelDescriptor;
use crate::error::{AgentRpcError, AgentRpcResult};
use crate::proto::v1 as pb;

/// Resolves and lists System One decision models served by an agent-rpc host.
pub trait DecisionCatalog: Send + Sync + 'static {
    /// Resolve a ready decision model for `model_id`.
    ///
    /// # Errors
    /// Returns [`AgentRpcError::ModelNotFound`] when no decision model matches.
    fn resolve_decision(&self, model_id: &ModelId) -> AgentRpcResult<BoxDecisionModel>;

    /// List all configured decision models for capability discovery.
    fn list_decision_models(&self) -> Vec<ModelDescriptor>;
}

/// Default empty decision catalog used when a host registers no decision models.
#[derive(Debug, Clone, Copy, Default)]
pub struct EmptyDecisionCatalog;

impl DecisionCatalog for EmptyDecisionCatalog {
    fn resolve_decision(&self, model_id: &ModelId) -> AgentRpcResult<BoxDecisionModel> {
        Err(AgentRpcError::ModelNotFound(model_id.name().to_string()).into())
    }

    fn list_decision_models(&self) -> Vec<ModelDescriptor> {
        Vec::new()
    }
}

/// Convert a wire [`pb::DecideRequest`] into a validated domain [`DecisionRequest`].
///
/// # Errors
/// Returns [`AgentRpcError::InvalidArgument`] when required fields are missing or invalid.
pub fn decide_request_from_wire(req: &pb::DecideRequest) -> AgentRpcResult<DecisionRequest> {
    let wire_state = req.state.as_option().ok_or_else(|| {
        AgentRpcError::InvalidArgument("decide request requires a decision state".to_string())
    })?;
    let state = match wire_state.kind.as_ref() {
        Some(pb::__buffa::oneof::decision_state::Kind::Text(text)) => {
            DecisionState::Text(text.clone())
        }
        Some(pb::__buffa::oneof::decision_state::Kind::StructuredJson(raw)) => {
            let value: serde_json::Value = serde_json::from_str(raw).map_err(|err| {
                AgentRpcError::InvalidArgument(format!("invalid structured_json state: {err}"))
            })?;
            DecisionState::Structured(value)
        }
        None => {
            return Err(AgentRpcError::InvalidArgument(
                "decision state must specify text or structured_json".to_string(),
            )
            .into());
        }
    };

    let mut assets = BTreeMap::new();
    for (key, asset) in &req.assets {
        let format = DecisionImageFormat::from_format_str(&asset.format)
            .map_err(|err| AgentRpcError::InvalidArgument(err.to_string()))?;
        let data = match asset.data.as_ref() {
            Some(pb::__buffa::oneof::decision_asset::Data::Base64(b64)) => {
                DecisionImageData::Base64(b64.clone())
            }
            Some(pb::__buffa::oneof::decision_asset::Data::RawBytes(bytes)) => {
                DecisionImageData::Bytes(bytes.clone())
            }
            None => {
                return Err(AgentRpcError::InvalidArgument(format!(
                    "decision asset '{key}' must provide base64 or raw_bytes"
                ))
                .into());
            }
        };
        assets.insert(key.clone(), DecisionAsset::new(format, data));
    }

    if req.questions.is_empty() {
        return Err(AgentRpcError::InvalidArgument(
            "decide request must contain at least one question".to_string(),
        )
        .into());
    }

    let mut questions = BTreeMap::new();
    for (key, q) in &req.questions {
        let question = match q.kind.as_ref() {
            Some(pb::__buffa::oneof::decision_question::Kind::Noul(n)) => DecisionQuestion::Noul {
                instructions: n.instructions.clone(),
                true_criterion: n.true_criterion.clone(),
                false_criterion: n.false_criterion.clone(),
            },
            Some(pb::__buffa::oneof::decision_question::Kind::Choice(c)) => {
                let criteria = c
                    .criteria
                    .iter()
                    .map(|(k, v)| (k.clone(), (!v.is_empty()).then(|| v.clone())))
                    .collect();
                DecisionQuestion::Choice {
                    instructions: c.instructions.clone(),
                    criteria,
                }
            }
            Some(pb::__buffa::oneof::decision_question::Kind::Score(s)) => {
                DecisionQuestion::Score {
                    instructions: s.instructions.clone(),
                    criteria: s.criteria.clone(),
                }
            }
            Some(pb::__buffa::oneof::decision_question::Kind::Bbox(b)) => DecisionQuestion::Box {
                instructions: b.instructions.clone(),
            },
            None => {
                return Err(AgentRpcError::InvalidArgument(format!(
                    "decision question '{key}' must specify a question kind"
                ))
                .into());
            }
        };
        questions.insert(key.clone(), question);
    }

    Ok(DecisionRequest {
        state,
        assets,
        questions,
    })
}

/// Convert a verified domain [`DecisionResponse`] into a wire [`pb::DecideResponse`].
#[must_use]
pub fn decide_response_to_wire(resp: DecisionResponse) -> pb::DecideResponse {
    let answers = resp
        .answers
        .into_iter()
        .map(|(key, answer)| {
            let wire_kind = match answer {
                DecisionAnswer::Noul { probability } => {
                    pb::__buffa::oneof::decision_answer::Kind::Noul(Box::new(pb::NoulAnswer {
                        probability,
                        ..Default::default()
                    }))
                }
                DecisionAnswer::Choice {
                    choice,
                    confidence,
                    probabilities,
                } => {
                    pb::__buffa::oneof::decision_answer::Kind::Choice(Box::new(pb::ChoiceAnswer {
                        choice,
                        confidence,
                        probabilities: probabilities.into_iter().collect(),
                        ..Default::default()
                    }))
                }
                DecisionAnswer::Score {
                    score,
                    confidence,
                    legend,
                    probabilities,
                } => pb::__buffa::oneof::decision_answer::Kind::Score(Box::new(pb::ScoreAnswer {
                    score,
                    confidence,
                    legend: legend.into_iter().collect(),
                    probabilities: probabilities.into_iter().collect(),
                    ..Default::default()
                })),
                DecisionAnswer::Box {
                    bbox:
                        DecisionBox {
                            left,
                            top,
                            right,
                            bottom,
                        },
                    confidence,
                } => pb::__buffa::oneof::decision_answer::Kind::Bbox(Box::new(pb::BoxAnswer {
                    bbox: Some(pb::DecisionBox {
                        left,
                        top,
                        right,
                        bottom,
                        ..Default::default()
                    })
                    .into(),
                    confidence,
                    ..Default::default()
                })),
            };
            (
                key,
                pb::DecisionAnswer {
                    kind: Some(wire_kind),
                    ..Default::default()
                },
            )
        })
        .collect();

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let usage = pb::Usage {
        input_tokens: resp.usage.input.max(0.0) as u64,
        output_tokens: resp.usage.output.max(0.0) as u64,
        total_tokens: resp.usage.total_tokens.max(0.0) as u64,
        ..Default::default()
    };

    pb::DecideResponse {
        model: resp.model,
        answers,
        usage: usage.into(),
        ..Default::default()
    }
}

/// Map a domain [`DecisionError`] into [`AgentRpcError`].
#[must_use]
pub fn map_decision_error(err: DecisionError) -> AgentRpcError {
    match err {
        DecisionError::Validation(msg) => AgentRpcError::InvalidArgument(msg),
        DecisionError::ModelNotFound(msg) => AgentRpcError::ModelNotFound(msg),
        DecisionError::MissingCredentials(msg) => AgentRpcError::Config(msg),
        DecisionError::Authentication { body, .. } => AgentRpcError::Auth(body),
        DecisionError::Timeout(msg) | DecisionError::Transport(msg) => {
            AgentRpcError::Transport(msg)
        }
        DecisionError::ResponseTooLarge { limit } => AgentRpcError::ReplyTooLarge(limit),
        DecisionError::RemoteHttp { status, body } => {
            AgentRpcError::Inference(format!("remote decision HTTP {status}: {body}"))
        }
        DecisionError::ResponseIntegrity(msg) => AgentRpcError::Inference(msg),
        DecisionError::RuleMismatch { model, provider } => AgentRpcError::Config(format!(
            "decision routing rule references unregistered provider {provider} for model {model}"
        )),
        DecisionError::Unsupported(msg) => AgentRpcError::Unsupported(msg),
    }
}
