//! Compile the shared native theme and, when `stories` is active, story translation catalogs.

use std::env;
use std::path::{Path, PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out_dir = PathBuf::from(env::var("OUT_DIR")?);
    foundation_theme_build::compile_native_theme(
        Path::new("src/theme/native-theme.json"),
        &out_dir.join("native_theme.rs"),
        "NATIVE_THEME",
    )?;
    println!("cargo:rerun-if-env-changed=CARGO_FEATURE_STORIES");
    if env::var_os("CARGO_FEATURE_STORIES").is_some() {
        foundation_i18n_build::build()?;
    }
    Ok(())
}
