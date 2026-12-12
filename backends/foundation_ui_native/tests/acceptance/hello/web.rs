#![cfg(not(feature = "hello-desktop-only"))]
#![cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]

//! The Hello web host cases.

use crate::hosts::{HostFixture, ServerHelloFixture};
use crate::infra::drivers::web::{BrowserHelloDriver, RemoteBrowserDriver};
use crate::spec::{server_hello_cases, shared_hello_cases};
use crate::spec::{valtron, ServerHelloSpec, SharedHelloSpec};
use ewe_specs::AsyncFixture;

type BrowserHelloFixture = HostFixture<BrowserHelloDriver>;
type CombinedBrowserFixture = ServerHelloFixture<RemoteBrowserDriver>;

shared_hello_cases!(web, BrowserHelloFixture);
server_hello_cases!(web_example, CombinedBrowserFixture);
