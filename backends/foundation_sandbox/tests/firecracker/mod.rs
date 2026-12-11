//! The Firecracker API client tests (feature 04).
//!
//! Every test talks to a mock HTTP server on a Unix domain socket. One test
//! needs the real `firecracker` program; it returns with a message when the
//! program is absent.

mod body;
#[cfg(all(target_os = "linux", feature = "testing"))]
mod driver;
/// The real microVM tests. They need Linux with KVM and the programs.
#[cfg(all(target_os = "linux", feature = "control", feature = "artifacts"))]
mod e2e;
mod errors;
#[cfg(target_os = "linux")]
mod linked_jailer;
mod mock_socket;
/// The guest-network helper tests (issue #1433).
#[cfg(target_os = "linux")]
mod network;
mod real;
mod source;
mod support;
