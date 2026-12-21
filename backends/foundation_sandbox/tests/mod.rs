//! The test binary.
//!
//! Every test is a module of this binary, registered here.

#[cfg(feature = "address-reporter")]
mod address_reporter;

#[cfg(any(
    all(
        not(target_family = "wasm"),
        any(feature = "artifacts", feature = "cloudflare")
    ),
    all(unix, feature = "control"),
    all(
        unix,
        feature = "testing",
        any(feature = "docker", feature = "libkrun")
    ),
    all(feature = "control", feature = "testing"),
    all(target_os = "linux", feature = "slave"),
    all(
        not(target_family = "wasm"),
        any(
            feature = "deployment-registry-files",
            feature = "deployment-registry-db-tests"
        )
    )
))]
mod pool;

#[cfg(any(
    all(unix, feature = "testing"),
    all(target_os = "linux", feature = "firecracker", feature = "images")
))]
#[path = "support/image_directory.rs"]
mod image_directory;

#[cfg(all(
    unix,
    feature = "testing",
    any(
        feature = "docker",
        feature = "libkrun",
        all(target_os = "linux", feature = "firecracker")
    )
))]
mod driver_files;

mod contract;

mod host_client;

#[cfg(feature = "deploy-cloudflare-cli")]
mod task_history;

#[cfg(all(
    not(target_family = "wasm"),
    any(
        feature = "deployment-registry-files",
        feature = "deployment-registry-db-tests"
    )
))]
mod project_deploy;

mod guest_services;

#[cfg(all(feature = "deploy-cloudflare", not(target_family = "wasm")))]
mod deploy;

/// The guest-artifact tests. They need the native store: the HTTP client, the
/// gzip decoder and the tar reader have no wasm form.
#[cfg(all(feature = "artifacts", not(target_family = "wasm")))]
mod artifacts;

/// The control-plane simulation tests. They need the `testing` helpers.
#[cfg(feature = "testing")]
mod control;

/// The sandbox image tests (feature 12). They need the control plane and its
/// simulation helpers; the store reads real files.
#[cfg(all(unix, feature = "testing"))]
mod images;

/// The `Sandboxfile` builder tests (feature 14). They need the control plane,
/// its simulation helpers and the image store.
#[cfg(all(unix, feature = "images", feature = "testing"))]
mod sandboxfile;

/// The image import end-to-end tests (feature 13). They need a Linux host with
/// KVM, Firecracker and `mkfs.ext4`; each test prints a reason and returns when
/// the host cannot run it, so the module compiles and passes on every Unix host.
#[cfg(all(unix, feature = "images"))]
mod e2e_images;

/// The Firecracker API client tests. They need the `firecracker` feature and a
/// Unix domain socket.
#[cfg(all(feature = "firecracker", unix))]
mod firecracker;

/// The slave process tests. They need Linux: the slave is a Linux guest
/// program, and it controls processes, signals and mounts.
#[cfg(all(target_os = "linux", feature = "slave"))]
mod slave;

/// The Cloudflare tests. They need the `cloudflare` and `testing` features.
#[cfg(all(feature = "cloudflare", feature = "testing"))]
mod cloudflare;

/// The one skip rule for the local Cloudflare runtime limit (issue #1409).
/// Both Cloudflare end-to-end suites use it.
#[cfg(all(
    not(target_family = "wasm"),
    feature = "cloudflare",
    feature = "testing"
))]
mod cloudflare_limit;

/// The bounded create retry of the Cloudflare end-to-end suites. It retries a
/// transport connect failure or a timeout only, with full-jitter exponential
/// backoff (issue #1521).
#[cfg(all(not(target_family = "wasm"), feature = "testing"))]
mod create_retry;

/// The Cloudflare end-to-end tests (spec 77 feature 08). They need a running
/// Worker: `infrastructure/sandbox_worker/test/run.sh` starts it.
#[cfg(all(
    not(target_family = "wasm"),
    feature = "cloudflare",
    feature = "testing"
))]
mod e2e_cloudflare;

/// The Cloudflare Sandbox product end-to-end tests (spec 77 feature 17). They
/// need a running product Worker:
/// `infrastructure/sandbox_worker/test/product.sh` starts it.
#[cfg(all(
    not(target_family = "wasm"),
    feature = "cloudflare",
    feature = "testing"
))]
mod e2e_cf_product;

/// The native side-effect tests of feature 05. They start real processes and
/// dial real Unix sockets, with no virtual machine.
#[cfg(all(unix, feature = "control"))]
mod native_host;

#[cfg(all(not(target_family = "wasm"), feature = "control"))]
mod native_storage;

/// The libkrun driver tests (feature 09). They need the simulation helpers and
/// a Unix host.
#[cfg(all(unix, feature = "libkrun", feature = "testing"))]
mod libkrun;

/// The libkrun runner tests (feature 09). They run the real `agent_sandbox krun`
/// program, which needs no libkrun for these two cases.
#[cfg(all(
    any(target_os = "linux", target_os = "macos"),
    feature = "libkrun-runner"
))]
mod libkrun_runner;

/// The `SandboxService` server and client on a real socket (feature 06). They
/// need the control plane and the simulation helpers; no virtual machine runs.
#[cfg(all(unix, feature = "testing"))]
mod serve;

#[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
mod workload_receive;

/// The command-line tests of feature 06.
#[cfg(all(not(target_family = "wasm"), feature = "cli", feature = "control"))]
mod cli;

/// The source scans of invariants I10 and I12 (feature 06).
#[cfg(not(target_family = "wasm"))]
mod boundary;

/// The Docker driver and container-control tests (feature 10). They need the
/// simulation helpers and a Unix host for the fake process spawner.
#[cfg(all(feature = "docker", feature = "testing", unix))]
mod docker;

/// The execution host installer.
#[cfg(all(not(target_family = "wasm"), feature = "installer"))]
mod install;

/// Real Linux commands for the named host slave workflows (feature 24).
#[cfg(all(
    target_os = "linux",
    feature = "cli",
    feature = "control",
    feature = "slave"
))]
mod named_slaves;

#[cfg(all(
    feature = "workload-client",
    feature = "workload-delivery",
    not(target_family = "wasm")
))]
mod workload_client;

/// The target-namespaced preset selection and Cloudflare deployer inputs.
#[cfg(all(
    not(target_family = "wasm"),
    feature = "workload-client",
    feature = "deploy-cloudflare"
))]
mod preset;

#[cfg(all(target_os = "windows", feature = "cli", feature = "testing"))]
mod windows_local_pipe;

#[cfg(feature = "managed-oauth")]
mod managed_oauth;
