#![cfg(not(feature = "hello-desktop-only"))]
#![cfg(all(
    any(target_os = "macos", target_os = "linux", target_os = "windows"),
    feature = "tasks"
))]

//! The Hello Android host cases.

use crate::hosts::{HostFixture, ServerHelloFixture};
use crate::infra::drivers::android::{AndroidDriver, RemoteAndroidDriver};
use crate::spec::{server_hello_cases, shared_hello_cases};
use crate::spec::{valtron, ServerHelloSpec, SharedHelloSpec};
use ewe_specs::AsyncFixture;

impl Default for AndroidDriver {
    fn default() -> Self {
        Self::new()
    }
}

type AndroidHelloFixture = HostFixture<AndroidDriver>;
type CombinedAndroidFixture = ServerHelloFixture<RemoteAndroidDriver>;

shared_hello_cases!(android, AndroidHelloFixture);
server_hello_cases!(android_example, CombinedAndroidFixture);
