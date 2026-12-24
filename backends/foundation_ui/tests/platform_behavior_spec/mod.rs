//! Executable specification-by-example suite for Story 11 platform behavior evaluators.
//!
//! Runs domain scenarios for keyboard parity, native touch targets, user preferences,
//! and structured region mapping over [`FoundationUiBehaviorDriver`].

mod drivers;
mod dsl;
mod protocol;
mod scenarios;

use crate::drivers::FoundationUiBehaviorDriver;
use crate::scenarios::{platform_behavior_cases, PlatformBehaviorFixture, PlatformBehaviorSpec};

type FoundationUiBehaviorFixture = PlatformBehaviorFixture<FoundationUiBehaviorDriver>;

platform_behavior_cases!(foundation_ui_behavior, FoundationUiBehaviorFixture);
