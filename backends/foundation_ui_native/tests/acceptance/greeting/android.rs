#![cfg(not(feature = "greeting-desktop-only"))]
//! Submit one greeting through the Android emulator.

use crate::infra::drivers::android::AndroidGreetingDriver;
use crate::spec::{greeting_cases, valtron, GreetingSpec, HostFixture};
use ewe_specs::AsyncFixture;

type AndroidGreetingFixture = HostFixture<AndroidGreetingDriver>;

greeting_cases!(android, AndroidGreetingFixture);
