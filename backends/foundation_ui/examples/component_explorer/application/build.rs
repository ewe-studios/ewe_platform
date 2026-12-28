//! Stage the shared resources for native application packages.
fn main() -> std::io::Result<()> {
    if std::env::var("CARGO_CFG_TARGET_FAMILY").as_deref() == Ok("wasm") {
        return Ok(());
    }

    #[cfg(feature = "desktop-launch")]
    if matches!(
        std::env::var("CARGO_CFG_TARGET_OS").as_deref(),
        Ok("macos" | "windows" | "linux")
    ) {
        foundation_resources::build::DesktopLaunch::from_cargo("../public").build()?;
    }

    // Dependency builds package resources only when the caller selects a resource target.
    println!("cargo:rerun-if-env-changed=EWE_RESOURCE_TARGET");
    if !cfg!(feature = "package-resources") && std::env::var_os("EWE_RESOURCE_TARGET").is_none() {
        return Ok(());
    }

    let mut resources = foundation_resources::ResourceBundler::from_manifest("resources.toml")?;
    resources.merge_resource_env()?;
    resources.generated("version.txt", env!("CARGO_PKG_VERSION"))?;
    let theme_path = "../../../src/stories/explorer/native-theme.json";
    println!("cargo:rerun-if-changed={theme_path}");
    let theme_json = std::fs::read_to_string(theme_path)?;
    resources.generated("native-theme.json", &theme_json)?;
    let targets = resources.selected_targets()?;

    if targets.android() {
        let android = resources.android()?;
        android.build()?;
    }
    if targets.ios() {
        let ios = resources.ios()?;
        ios.build()?;
    }
    if targets.desktop() {
        let desktop = resources.desktop()?;
        desktop.build()?;
    }
    if targets.android() || targets.ios() {
        let package = std::env::var_os("CARGO_MANIFEST_DIR")
            .ok_or_else(|| std::io::Error::other("Missing CARGO_MANIFEST_DIR"))?;
        let public = std::path::PathBuf::from(package).join("../public");
        foundation_resources::build::launch::stage_from_cargo(&public)?;
    }
    Ok(())
}