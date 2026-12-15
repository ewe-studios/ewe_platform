use std::{env, fs, path::PathBuf};

#[path = "src/media_files.rs"]
mod media_files;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    foundation_i18n_build::build()?;
    if env::var_os("CARGO_FEATURE_DESKTOP").is_some() {
        copy_desktop_media()?;
    }
    Ok(())
}

fn copy_desktop_media() -> std::io::Result<()> {
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("Package directory"));
    let output = PathBuf::from(env::var_os("OUT_DIR").expect("Build output directory"));
    let source = manifest.join("web/explorer-media");
    let destination = output.join("desktop-media");
    fs::create_dir_all(&destination)?;
    for file in media_files::MEDIA_FILES {
        let path = source.join(file);
        println!("cargo:rerun-if-changed={}", path.display());
        fs::copy(path, destination.join(file))?;
    }
    Ok(())
}
