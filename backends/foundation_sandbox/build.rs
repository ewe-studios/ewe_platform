//! Keeps `src/native/firecracker/generated/` honest against the vendored API
//! file.
//!
//! WHY: This file is the declaration of what this crate generates: the provider,
//! the pinned API version and the destination. Keeping it here makes the
//! surface visible next to the code that uses it, and lets anyone reproduce the
//! output (spec 77 feature 04).
//!
//! WHAT: Verifies the pin still holds, and regenerates when the committed output
//! no longer matches this declaration. A moved specification fails the build on
//! purpose: regenerating against a changed document would rewrite the types with
//! nobody choosing to.
//!
//! HOW: The three outcomes are different:
//!
//! | `check()` says | meaning | what happens |
//! |---|---|---|
//! | `Ok` | output is current | nothing |
//! | `Stale` | the declaration moved | **regenerate** |
//! | anything else | the specification moved under the pin, or is unreadable | **fail the build** |
//!
//! The generated code sits behind the `firecracker` feature. Without that feature
//! this script does nothing, so the crate builds with no generated code and no
//! `foundation_deployment` dependency.
//!
//! Regenerate by hand with the build script of this crate, or with the shared
//! command:
//!
//! ```text
//! cargo check -p foundation_sandbox --features firecracker
//! ```

fn main() {
    configure_firecracker_release();
    configure_static_libkrun();
    println!("cargo:rustc-check-cfg=cfg(sandbox_embedded_guest)");
    println!("cargo:rustc-check-cfg=cfg(sandbox_embedded_catalog)");
    #[cfg(feature = "installer")]
    configure_embedded_guest();
    #[cfg(feature = "installer")]
    configure_embedded_catalog();
    #[cfg(feature = "firecracker")]
    generate();
}

fn configure_static_libkrun() {
    println!("cargo:rustc-check-cfg=cfg(sandbox_static_libkrun)");
    println!("cargo:rerun-if-env-changed=FOUNDATION_SANDBOX_STATIC_LIBKRUN_DIR");
    let directory = std::env::var_os("FOUNDATION_SANDBOX_STATIC_LIBKRUN_DIR");
    #[cfg(not(feature = "libkrun-runner"))]
    assert!(
        directory.is_none(),
        "static libkrun needs the operator's libkrun process mode"
    );
    let Some(directory) = directory else {
        return;
    };
    let directory = std::path::PathBuf::from(directory);
    let library = directory.join("libkrun.a");
    assert!(
        directory.is_absolute() && library.is_file(),
        "expected an absolute libkrun archive path"
    );
    println!("cargo:rerun-if-changed={}", library.display());
    println!("cargo:rustc-link-search=native={}", directory.display());
    // Keep the upstream archive separate from this crate until final linkage.
    println!("cargo:rustc-link-lib=static:-bundle=krun");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        println!("cargo:rustc-link-lib=framework=Hypervisor");
        println!("cargo:rustc-link-lib=iconv");
    }
    println!("cargo:rustc-cfg=sandbox_static_libkrun");
}

/// Read a value from the release manifest shipped with the crate.
fn firecracker_pin(name: &str) -> &'static str {
    include_str!("specs/firecracker-release.toml")
        .lines()
        .filter_map(|line| line.split_once('='))
        .find(|(key, _)| key.trim() == name)
        .map_or_else(
            || panic!("missing Firecracker release value: {name}"),
            |(_, value)| value.trim().trim_matches('"'),
        )
}

fn configure_firecracker_release() {
    println!("cargo:rerun-if-changed=specs/firecracker-release.toml");
    let minimum = firecracker_pin("min_firecracker_version");
    println!("cargo:rustc-env=FOUNDATION_SANDBOX_MIN_FIRECRACKER_VERSION={minimum}");

    for key in [
        "firecracker_x86_64_jailer_sha256",
        "firecracker_aarch64_jailer_sha256",
    ] {
        let name = key.to_ascii_uppercase();
        let value = firecracker_pin(key);
        println!("cargo:rustc-env=FOUNDATION_SANDBOX_{name}={value}");
    }

    #[cfg(feature = "installer-runtime")]
    for key in [
        "firecracker_version",
        "firecracker_x86_64_sha256",
        "firecracker_x86_64_executable_sha256",
        "firecracker_aarch64_sha256",
        "firecracker_aarch64_executable_sha256",
    ] {
        let name = key.to_ascii_uppercase();
        let value = firecracker_pin(key);
        println!("cargo:rustc-env=FOUNDATION_SANDBOX_{name}={value}");
    }
}

#[cfg(feature = "firecracker")]
fn generate() {
    use std::path::Path;

    let manifest = std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");
    let manifest = Path::new(&manifest);
    let spec = manifest.join("../../artefacts/cloud_providers/firecracker/openapi.json");

    // The specification artefact is not published to crates.io, so a consumer
    // that builds this crate from the registry has no specification to check
    // against. The committed `src/native/firecracker/generated/` is exactly
    // what they compile. Nothing to do.
    if !spec.exists() {
        return;
    }

    // Rerun only when the specification or this declaration changes. Without
    // these, Cargo watches every file in the package, and because this script
    // writes into `src/`, that would rebuild forever.
    println!("cargo:rerun-if-changed={}", spec.display());
    println!("cargo:rerun-if-changed=build.rs");

    let codegen = foundation_codegentools::generate()
        .provider("firecracker")
        .with_provider_feature_only()
        .spec(&spec)
        .spec_version(firecracker_pin("firecracker_version"))
        // The output root is the crate, so the generator finds this crate's
        // Cargo.toml. The provider directory is the module beside the client.
        .output_dir(manifest)
        .provider_dir(manifest.join("src/native/firecracker"))
        // Firecracker sends enum values with a space (`Not started`) and a
        // leading digit (`2M`), and rejects a `null` for several optional
        // fields. The client parses the vendor's `fault_message`, so the error
        // schema is generated too. These are opt-in generator rules, so other
        // providers keep their committed output.
        .with_inline_enums(true)
        .with_skip_optional_none(true)
        .with_error_types(true)
        // The generated client imports the common types from the small crate,
        // so the static guest slave links no database and no C code
        // (spec 77 feature 11, section 6.5).
        .with_common_import_path("foundation_api_common");

    match codegen.check() {
        Ok(()) => {}
        Err(foundation_codegentools::CodegenError::Stale { .. }) => {
            codegen
                .write()
                .expect("regenerate the Firecracker API surface");
            println!(
                "cargo:warning=regenerated src/native/firecracker/generated/ from {}",
                spec.display()
            );
        }
        Err(error) => panic!("{error}"),
    }
}

/// Select the optional Linux guest that the release build supplies.
#[cfg(feature = "installer")]
fn configure_embedded_guest() {
    println!("cargo:rerun-if-env-changed=FOUNDATION_SANDBOX_EMBED_GUEST");
    println!("cargo:rerun-if-env-changed=FOUNDATION_SANDBOX_GUEST_SHA256");
    let Some(path) = std::env::var_os("FOUNDATION_SANDBOX_EMBED_GUEST") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    assert!(
        path.is_absolute() && path.is_file(),
        "the bundled Linux guest must be an absolute file path"
    );
    let digest = std::env::var("FOUNDATION_SANDBOX_GUEST_SHA256")
        .expect("the bundled Linux guest needs a SHA-256 digest");
    assert!(
        digest.len() == 64 && digest.bytes().all(|byte| byte.is_ascii_hexdigit()),
        "expected a 64-digit SHA-256 digest"
    );
    println!("cargo:rerun-if-changed={}", path.display());
    println!("cargo:rustc-cfg=sandbox_embedded_guest");
}

/// Select the release catalog that the package build supplies.
///
/// The package build supplies the same file that it publishes.
/// The operator can then resolve a named preset before its first installation.
#[cfg(feature = "installer")]
fn configure_embedded_catalog() {
    println!("cargo:rerun-if-env-changed=FOUNDATION_SANDBOX_EMBED_CATALOG");
    let Some(path) = std::env::var_os("FOUNDATION_SANDBOX_EMBED_CATALOG") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    assert!(
        path.is_absolute() && path.is_file(),
        "the bundled release catalog must be an absolute file path"
    );
    assert!(
        std::env::var_os("FOUNDATION_SANDBOX_RELEASE_TAG").is_some(),
        "the bundled release catalog needs the release tag"
    );
    println!("cargo:rerun-if-changed={}", path.display());
    println!("cargo:rustc-cfg=sandbox_embedded_catalog");
}
