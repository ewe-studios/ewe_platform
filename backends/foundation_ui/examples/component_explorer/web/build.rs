//! Build the browser application and prepare its public resources.

mod theme_css;

fn main() -> std::io::Result<()> {
    if std::env::var("CARGO_CFG_TARGET_FAMILY").as_deref() == Ok("wasm") {
        return Ok(());
    }
    println!("cargo:rerun-if-changed=shell.css");
    println!("cargo:rerun-if-changed=theme_css.rs");

    let mut resources = foundation_resources::ResourceBundler::from_manifest("resources.toml")?;
    resources.merge_resource_env()?;
    resources.generated("title.txt", app_identity::TITLE)?;
    let css = theme_css::generate_explorer_css(
        foundation_ui::stories::explorer::NATIVE_THEME_JSON,
        include_str!("shell.css"),
    )
    .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))?;
    resources.generated("explorer.css", css.as_bytes())?;
    let mut seen_media = std::collections::BTreeSet::new();
    for (name, bytes) in foundation_ui::stories::ExplorerMedia::directory().entries() {
        if seen_media.insert(name) {
            resources.generated(&format!("explorer-media/{name}"), bytes)?;
        }
    }
    if resources.selected_targets()?.web() {
        resources.web()?.build_browser_from_manifest()?;
    }
    Ok(())
}
