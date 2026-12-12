#![cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
//! Submit one greeting through an approved desktop host.

use crate::infra::drivers::desktop::DesktopGreetingDriver;
use crate::spec::{greeting_cases, valtron, GreetingSpec, HostFixture};
use ewe_specs::AsyncFixture;

type DesktopGreetingFixture = HostFixture<DesktopGreetingDriver>;

greeting_cases!(desktop, DesktopGreetingFixture);
