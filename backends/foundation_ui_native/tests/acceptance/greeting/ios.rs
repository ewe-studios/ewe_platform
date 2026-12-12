#![cfg(all(not(feature = "greeting-desktop-only"), target_os = "macos"))]
//! Submit one greeting through the iPhone simulator.

use crate::infra::drivers::ios::IosGreetingDriver;
use crate::spec::{greeting_cases, valtron, GreetingSpec, HostFixture};
use ewe_specs::AsyncFixture;

type IosGreetingFixture = HostFixture<IosGreetingDriver>;

greeting_cases!(ios, IosGreetingFixture);
