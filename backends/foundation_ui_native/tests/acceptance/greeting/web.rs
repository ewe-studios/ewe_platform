#![cfg(not(feature = "greeting-desktop-only"))]
//! Submit one greeting through the production browser runtime.

use crate::infra::drivers::web::BrowserGreetingDriver;
use crate::spec::{greeting_cases, valtron, GreetingSpec, HostFixture};
use ewe_specs::AsyncFixture;

type BrowserGreetingFixture = HostFixture<BrowserGreetingDriver>;

greeting_cases!(web, BrowserGreetingFixture);
