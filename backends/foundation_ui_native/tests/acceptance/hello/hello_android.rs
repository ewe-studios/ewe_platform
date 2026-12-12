#![cfg(all(
    any(target_os = "macos", target_os = "linux", target_os = "windows"),
    feature = "tasks"
))]

//! The Hello Android host cases.

use crate::infra::drivers::android::{AndroidDriver, RemoteAndroidDriver};
use crate::hosts::{HostFixture, ServerHelloFixture};
use crate::spec::{hello_cases, server_cases};
use ewe_specs::AsyncFixture;
use crate::spec::{valtron, DesktopHelloSpec, ServerHelloSpec, SharedHelloSpec};

impl Default for AndroidDriver {
    fn default() -> Self {
        Self::new()
    }
}

type AndroidHelloFixture = HostFixture<AndroidDriver>;
type CombinedAndroidFixture = ServerHelloFixture<RemoteAndroidDriver>;

hello_cases!(android, AndroidHelloFixture);
server_cases!(android_example, CombinedAndroidFixture);
