//! Open one Foundation view through each approved rendering host.
#![cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]

include!("hello_tests.rs");
include!("hello_other_hosts.rs");

desktop_hello_tests!(desktop, DesktopHelloFixture);
server_hello_tests!(desktop_example, CombinedDesktopFixture);
