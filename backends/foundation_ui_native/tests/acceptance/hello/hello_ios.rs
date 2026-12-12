#![cfg(target_os = "macos")]

//! The Hello iOS host cases.

use crate::infra::drivers::ios::{IosDriver, RemoteIosDriver};
use crate::hosts::{HostFixture, ServerHelloFixture};
use crate::spec::{hello_cases, server_cases};
use ewe_specs::AsyncFixture;
use crate::spec::{valtron, DesktopHelloSpec, ServerHelloSpec, SharedHelloSpec};

impl Default for IosDriver {
    fn default() -> Self {
        Self::new()
    }
}

type IosHelloFixture = HostFixture<IosDriver>;
type CombinedIosFixture = ServerHelloFixture<RemoteIosDriver>;

hello_cases!(ios, IosHelloFixture);
server_cases!(ios_example, CombinedIosFixture);
