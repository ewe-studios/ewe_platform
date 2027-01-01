//! Core definition for what models entail

pub mod agentic;
pub mod base_types;
pub mod decision_router;
#[cfg(any(feature = "testing-mock", feature = "testing"))]
pub mod decision_testing;
pub mod decision_types;
pub mod routable_provider;

// Re-export base types for backward compatibility
pub use base_types::*;

pub use decision_router::{
    DecisionRouter, DecisionRoutingRule, RoutableDecisionProvider, RoutableDecisionProviderBox,
};
#[cfg(any(feature = "testing-mock", feature = "testing"))]
pub use decision_testing::{MockDecisionConfig, MockDecisionModel, MockDecisionProvider};
pub use decision_types::{
    BoxDecisionModel, DecisionAnswer, DecisionAsset, DecisionBox, DecisionError, DecisionImageData,
    DecisionImageFormat, DecisionModel, DecisionProvider, DecisionProviderLimits, DecisionQuestion,
    DecisionRequest, DecisionResponse, DecisionResult, DecisionState,
};

pub use routable_provider::{
    PreloadedProvider, ProviderRouter, ProviderRouterBuilder, RoutableProvider,
    RoutableProviderBox, RouterError, RoutingRule,
};

pub use agentic::{
    AgenticError, MemoryFact, ObservationEntry, ObservationKind, ReflectionEntry, SessionId,
    SessionRecord, TimeRange, TokenSnapshot,
};
