use std::{env, fs, io, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    foundation_i18n_build::build()?;
    prepare_media()?;
    Ok(())
}

fn prepare_media() -> io::Result<()> {
    // A shared target can reuse the build executable from a different source directory.
    println!("cargo:rerun-if-env-changed=PWD");
    if env::var_os("CARGO_FEATURE_DESKTOP").is_none() {
        return Ok(());
    }
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("Package directory"));
    let output = PathBuf::from(env::var_os("OUT_DIR").expect("Build output directory"));
    let source = manifest.join("../../assets/explorer-media");
    println!("cargo:rerun-if-changed={}", source.display());
    let destination = output.join("desktop-media");
    fs::create_dir_all(&destination)?;
    let mut entries: Vec<_> = fs::read_dir(&source)?
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .filter(|entry| entry.path().is_file())
        .collect();
    entries.sort_by_key(fs::DirEntry::file_name);
    for entry in entries {
        let path = entry.path();
        let file = entry.file_name();
        println!("cargo:rerun-if-changed={}", path.display());
        fs::copy(&path, destination.join(file)).map_err(|error| {
            io::Error::new(error.kind(), format!("Copy {}. {error}", path.display()))
        })?;
    }
    Ok(())
}
