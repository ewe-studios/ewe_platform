//! Extract and compile story translation catalogs and native themes when `stories` is active.

use std::env;
use std::path::{Path, PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-env-changed=CARGO_FEATURE_STORIES");
    if env::var_os("CARGO_FEATURE_STORIES").is_some() {
        foundation_i18n_build::build()?;
        let out_dir = PathBuf::from(env::var("OUT_DIR")?);
        foundation_theme_build::compile_native_theme(
            Path::new("src/stories/explorer/native-theme.json"),
            &out_dir.join("explorer_native_theme.rs"),
            "EXPLORER_NATIVE_THEME",
        )?;
    }
    Ok(())
}
