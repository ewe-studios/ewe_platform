//! Generate the version and stage this application's package resources.
fn main() -> std::io::Result<()> {
    println!("cargo:rerun-if-env-changed=EWE_RESOURCE_TARGET");
    if !cfg!(feature = "package-resources") && std::env::var_os("EWE_RESOURCE_TARGET").is_none() {
        return Ok(());
    }

    let mut resources = foundation_resources::ResourceBundler::from_manifest("resources.toml")?;
    resources.merge_resource_env()?;
    resources.generated("version.txt", env!("CARGO_PKG_VERSION"))?;
    let targets = resources.selected_targets()?;

    if targets.web() {
        let web = resources.web()?;
        web.build()?;
    }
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
    Ok(())
}
