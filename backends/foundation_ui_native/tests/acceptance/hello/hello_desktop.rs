#![cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]

//! The Hello desktop host case.

use crate::infra::drivers::desktop::{DesktopDriver, RemoteDesktopDriver};
use crate::hosts::{HostFixture, PrepareHello, ServerHelloFixture};
use crate::spec::{hello_cases, server_cases};
use ewe_specs::AsyncFixture;
use crate::spec::{valtron, DesktopHelloSpec, ServerHelloSpec, SharedHelloSpec};

impl Default for DesktopDriver {
    fn default() -> Self {
        Self::new()
    }
}

impl PrepareHello for DesktopDriver {}

type DesktopHelloFixture = HostFixture<DesktopDriver>;
type CombinedDesktopFixture = ServerHelloFixture<RemoteDesktopDriver>;

hello_cases!(desktop, DesktopHelloFixture);
server_cases!(desktop_example, CombinedDesktopFixture);
