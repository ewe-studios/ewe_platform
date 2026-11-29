//! Build the service schema and package the application resources.
#[path = "src/theme.rs"]
mod theme;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(any(feature = "server", feature = "mobile"))]
    foundation_connectrpc_codegen::build::compile_service("proto", "todos", "todo_service.rs")?;
    if std::env::var("CARGO_CFG_TARGET_FAMILY").as_deref() == Ok("wasm") {
        return Ok(());
    }

    let mut resources = foundation_resources::ResourceBundler::from_manifest("resources.toml")?;
    resources.merge_resource_env()?;
    resources.generated("app-version.txt", env!("CARGO_PKG_VERSION"))?;
    resources.generated("theme.css", theme::todo_theme().to_css())?;
    let targets = resources.selected_targets()?;

    if targets.web() {
        let web = resources.web()?;
        #[cfg(feature = "server")]
        let web = web
            .with_browser(std::path::Path::new("web/app.js"))
            .with_page(std::path::Path::new("web/index.html"))
            .with_module_path("module.wasm")
            .with_connect()
            .with_resources()
            .with_companion("mathalley-web", "mathalley");
        #[cfg(not(feature = "server"))]
        let web = web.with_dev_preview(false);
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
