//! Stage the public files before the server embeds them.
fn main() -> std::io::Result<()> {
    let mut resources = foundation_resources::ResourceBundler::from_manifest("resources.toml")?;
    resources.merge_resource_env()?;
    if resources.selected_targets()?.web() {
        let web = resources.web()?;
        web.build()?;
    }
    Ok(())
}
