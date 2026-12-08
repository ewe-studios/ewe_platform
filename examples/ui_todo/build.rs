//! Build the service schema and package the application resources.
#[path = "src/theme.rs"]
mod theme;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let browser = std::env::var_os("CARGO_FEATURE_WEB").is_some()
        || std::env::var_os("CARGO_FEATURE_BROWSER_TESTS").is_some();
    let mobile = std::env::var_os("CARGO_FEATURE_MOBILE").is_some();
    let server = std::env::var_os("CARGO_FEATURE_SERVER").is_some();
    foundation_buildtools::emit_action_roles_with([browser, mobile, server]);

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
        web.build_browser_from_manifest()?;
        #[cfg(not(feature = "server"))]
        web.with_dev_preview(false).build()?;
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
