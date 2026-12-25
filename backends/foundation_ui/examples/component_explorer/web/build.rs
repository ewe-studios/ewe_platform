//! Build the browser application and prepare its public resources.
fn main() -> std::io::Result<()> {
    if std::env::var("CARGO_CFG_TARGET_FAMILY").as_deref() == Ok("wasm") {
        return Ok(());
    }

    let mut resources = foundation_resources::ResourceBundler::from_manifest("resources.toml")?;
    resources.merge_resource_env()?;
    resources.generated("title.txt", app_identity::TITLE)?;
    resources.generated("explorer.css", include_str!("explorer.css"))?;
    for (name, bytes) in foundation_ui::stories::ExplorerMedia::directory().entries() {
        resources.generated(&format!("explorer-media/{name}"), bytes)?;
    }
    if resources.selected_targets()?.web() {
        resources.web()?.build_browser_from_manifest()?;
    }
    Ok(())
}
