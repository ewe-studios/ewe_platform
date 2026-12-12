#![cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]

//! The Hello desktop host case.

use crate::hosts::{HostFixture, PrepareHello, ServerHelloFixture};
use crate::infra::drivers::desktop::{DesktopDriver, RemoteDesktopDriver};
use crate::spec::{desktop_hello_cases, server_hello_cases};
use crate::spec::{valtron, DesktopHelloSpec, ServerHelloSpec};
use ewe_specs::AsyncFixture;

impl Default for DesktopDriver {
    fn default() -> Self {
        Self::new()
    }
}

impl PrepareHello for DesktopDriver {}

type DesktopHelloFixture = HostFixture<DesktopDriver>;
type CombinedDesktopFixture = ServerHelloFixture<RemoteDesktopDriver>;

desktop_hello_cases!(desktop, DesktopHelloFixture);
server_hello_cases!(desktop_example, CombinedDesktopFixture);
