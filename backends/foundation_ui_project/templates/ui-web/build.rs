//! Build the browser application and prepare its public resources.
fn main() -> std::io::Result<()> {
    if std::env::var("CARGO_CFG_TARGET_FAMILY").as_deref() == Ok("wasm") {
        return Ok(());
    }

    let mut resources = foundation_resources::ResourceBundler::from_manifest("resources.toml")?;
    resources.merge_resource_env()?;
    resources.generated("title.txt", app_identity::TITLE)?;
    if resources.selected_targets()?.web() {
        let web = resources
            .web()?
            .with_browser(std::path::Path::new("client/app.js"))
            .with_module_path("module.wasm")
            .with_npm_runtime(std::path::Path::new("package-lock.json"));
        web.build()?;
    }
    Ok(())
}
