//! Extract and compile story translation catalogs when `stories` is active.

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-env-changed=CARGO_FEATURE_STORIES");
    if std::env::var_os("CARGO_FEATURE_STORIES").is_some() {
        foundation_i18n_build::build()?;
    }
    Ok(())
}
