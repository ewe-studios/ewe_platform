use std::{env, fs, io, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    foundation_i18n_build::build()?;
    prepare_media()?;
    Ok(())
}

fn prepare_media() -> io::Result<()> {
    // A shared target can reuse the build executable from a different source directory.
    println!("cargo:rerun-if-env-changed=PWD");
    println!("cargo:rerun-if-changed=src/media_files.txt");
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("Package directory"));
    let output = PathBuf::from(env::var_os("OUT_DIR").expect("Build output directory"));
    let names = fs::read_to_string(manifest.join("src/media_files.txt"))?;
    let files: Vec<_> = names.lines().collect();
    fs::write(output.join("media_files.rs"), format!("&{files:?}"))?;
    if env::var_os("CARGO_FEATURE_DESKTOP").is_none() {
        return Ok(());
    }
    let source = manifest.join("web/explorer-media");
    let destination = output.join("desktop-media");
    fs::create_dir_all(&destination)?;
    for file in files {
        let path = source.join(file);
        println!("cargo:rerun-if-changed={}", path.display());
        fs::copy(&path, destination.join(file)).map_err(|error| {
            io::Error::new(error.kind(), format!("Copy {}. {error}", path.display()))
        })?;
    }
    Ok(())
}
