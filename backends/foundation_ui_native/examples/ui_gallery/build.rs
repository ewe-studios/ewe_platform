//! Stage Gallery resources and provide test fixture paths.

use foundation_resources::ResourceBundler;

fn main() -> std::io::Result<()> {
    if std::env::var("CARGO_CFG_TARGET_FAMILY").as_deref() == Ok("wasm") {
        return Ok(());
    }

    let resources = ResourceBundler::from_manifest("resources.toml")?;
    let workspace = resources.workspace()?;
    workspace.emit_root("EWE_GALLERY_WORKSPACE_DIR")?;
    workspace.emit_path(
        "EWE_GALLERY_DESIGN_DIR",
        ".workbenches/ewe_desktop_ui/stories/03-browse-image-gallery/design",
    )?;

    #[cfg(all(feature = "server", not(feature = "browser-tests")))]
    {
        println!("cargo:rerun-if-env-changed=EWE_GALLERY_WASM_DIR");
        if std::env::var_os("EWE_GALLERY_WASM_DIR").is_some() {
            return Ok(());
        }
    }
    #[cfg(feature = "server")]
    resources
        .web()?
        .with_dev_preview(false)
        .build_browser_from_manifest()?;

    Ok(())
}
