#![cfg(not(feature = "hello-desktop-only"))]
#![cfg(target_os = "macos")]

//! The Hello iOS host cases.

use crate::hosts::{HostFixture, ServerHelloFixture};
use crate::infra::drivers::ios::{IosDriver, RemoteIosDriver};
use crate::spec::{server_hello_cases, shared_hello_cases};
use crate::spec::{valtron, ServerHelloSpec, SharedHelloSpec};
use ewe_specs::AsyncFixture;

impl Default for IosDriver {
    fn default() -> Self {
        Self::new()
    }
}

type IosHelloFixture = HostFixture<IosDriver>;
type CombinedIosFixture = ServerHelloFixture<RemoteIosDriver>;

shared_hello_cases!(ios, IosHelloFixture);
server_hello_cases!(ios_example, CombinedIosFixture);
