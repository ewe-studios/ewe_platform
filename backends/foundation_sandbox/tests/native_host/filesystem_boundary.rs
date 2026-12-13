//! Checks the filesystem boundary of the migrated storage adapters.

#[test]
fn storage_adapters_use_the_injected_filesystem() {
    let modules = [
        ("sandbox_cli", include_str!("../../src/cli/sandbox.rs")),
        (
            "artifact_fetch",
            include_str!("../../src/native/artifacts/fetch.rs"),
        ),
        (
            "artifact_tarball",
            include_str!("../../src/native/artifacts/tarball.rs"),
        ),
        (
            "diagnostics",
            include_str!("../../src/native/diagnostics.rs"),
        ),
        ("enrollment", include_str!("../../src/native/enrollment.rs")),
        ("host_slave", include_str!("../../src/native/host_slave.rs")),
        ("slave_auth", include_str!("../../src/native/rpc_auth.rs")),
        ("local_tls", include_str!("../../src/native/local_tls.rs")),
        (
            "runtime_release",
            include_str!("../../src/native/install/runtime_release.rs"),
        ),
        ("record", include_str!("../../src/native/record.rs")),
    ];
    for (name, source) in modules {
        for forbidden in [
            "std::fs",
            "HostFs",
            "NativeFs::for_host",
            "NativeFs::new",
            ".canonicalize(",
            ".symlink_metadata(",
        ] {
            assert!(
                !source.contains(forbidden),
                "{name} must get filesystem access from its caller: {forbidden}"
            );
        }
    }
}
