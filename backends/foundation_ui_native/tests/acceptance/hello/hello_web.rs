#![cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]

//! The Hello web host cases.

use crate::infra::drivers::web::{BrowserHelloDriver, RemoteBrowserDriver};
use crate::hosts::{HostFixture, ServerHelloFixture};
use crate::spec::{hello_cases, server_cases};
use ewe_specs::AsyncFixture;
use crate::spec::{valtron, DesktopHelloSpec, ServerHelloSpec, SharedHelloSpec};

type BrowserHelloFixture = HostFixture<BrowserHelloDriver>;
type CombinedBrowserFixture = ServerHelloFixture<RemoteBrowserDriver>;

hello_cases!(web, BrowserHelloFixture);
server_cases!(web_example, CombinedBrowserFixture);
