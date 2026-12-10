//! Bundle the Hello desktop application's launch assets.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    #[cfg(feature = "desktop-hello")]
    if matches!(
        std::env::var("CARGO_CFG_TARGET_OS").as_deref(),
        Ok("macos" | "windows" | "linux")
    ) {
        foundation_resources::build::DesktopLaunch::from_cargo("tests/acceptance/hello/app/public")
            .build()
            .expect("stage the Hello desktop launch assets");
    }
}
