//! Resolve and emit the action role configuration for a package.
//!
//! A build script calls [`emit_action_roles`] or [`emit_action_roles_with`].
//! The two functions write a check-cfg line for each role.
//! They write a cfg line only for an enabled role.
//! The caller then uses `#[cfg(ewe_action_*)]` on its items and fields.

/// Resolve the enabled action roles.
///
/// The input order is browser, mobile, and server.
/// The output order is browser, mobile, server, and host.
/// The host role is on when the browser role or the mobile role is on.
/// An explicit role wins over the target rule.
#[must_use]
pub fn resolve_roles(explicit: [bool; 3], os: &str, families: &str) -> [bool; 4] {
    let [browser, mobile, server] = explicit;
    if browser || mobile || server {
        return [browser, mobile, server, browser || mobile];
    }
    match os {
        "android" | "ios" => [false, true, false, true],
        _ if families.split(',').any(|family| family == "wasm") => [true, false, false, true],
        _ => [true, true, true, true],
    }
}

/// Emit the action role cfgs for a package that uses feature names.
///
/// This function reads `CARGO_FEATURE_WEB`, `CARGO_FEATURE_MOBILE`, and
/// `CARGO_FEATURE_SERVER`.
/// Use it in the build script of an app that enables those features.
pub fn emit_action_roles() {
    let explicit = ["WEB", "MOBILE", "SERVER"]
        .map(|role| std::env::var_os(format!("CARGO_FEATURE_{role}")).is_some());
    emit_action_roles_with(explicit);
}

/// Emit the action role cfgs for a package that passes explicit booleans.
///
/// The input order is browser, mobile, and server.
/// This function reads `CARGO_CFG_TARGET_OS` and `CARGO_CFG_TARGET_FAMILY`
/// when no explicit role is set.
///
/// # Panics
/// Panics outside a Cargo build if the target environment is absent or invalid.
pub fn emit_action_roles_with(explicit: [bool; 3]) {
    let os = std::env::var("CARGO_CFG_TARGET_OS").expect("Cargo supplies the target OS");
    let families =
        std::env::var("CARGO_CFG_TARGET_FAMILY").expect("Cargo supplies the target family");
    let [browser, mobile, server, host] = resolve_roles(explicit, &os, &families);
    let desktop = host && matches!(os.as_str(), "linux" | "macos" | "windows");
    for (name, enabled) in ["browser", "mobile", "server", "host", "desktop"]
        .into_iter()
        .zip([browser, mobile, server, host, desktop])
    {
        println!("cargo::rustc-check-cfg=cfg(ewe_action_{name})");
        if enabled {
            println!("cargo::rustc-cfg=ewe_action_{name}");
        }
    }
}
