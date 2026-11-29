use std::{env, fs, io, path::Path, process::Command};
use toml::{Table, Value};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let [crate_root, temporary, test, executable] = env::args_os()
        .skip(1)
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| {
            io::Error::other(
                "Provide the crate root, Cargo temporary directory, test name, and test binary",
            )
        })?;
    let crate_root = Path::new(&crate_root);
    let target = Path::new(&temporary)
        .parent()
        .ok_or_else(|| io::Error::other("The Cargo target directory is missing"))?;
    let (_, test) = test
        .to_str()
        .and_then(|name| name.split_once("::"))
        .ok_or_else(|| io::Error::other("Provide the full test name with its crate"))?;
    verify_test(Path::new(&executable), test)?;
    let repo = crate_root
        .ancestors()
        .nth(2)
        .ok_or_else(|| io::Error::other("The repository root is missing"))?;
    fs::create_dir_all(target)?;
    let scratch = tempfile::Builder::new()
        .prefix("diagnostic-workspace-")
        .tempdir_in(target)?;
    let stage = scratch.path();
    stage_manifest(repo, stage)?;
    fs::copy(repo.join("Cargo.lock"), stage.join("Cargo.lock"))?;
    fs::create_dir(stage.join("src"))?;
    fs::write(stage.join("src/lib.rs"), [])?;
    fs::create_dir(stage.join("tests"))?;
    let fixtures = crate_root.join("tests/trybuild");
    copy_fixtures(&fixtures, &stage.join("tests/trybuild")).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!(
                "Copy diagnostic fixtures from {}: {error}",
                fixtures.display()
            ),
        )
    })?;

    // Trybuild gets the source crate from the environment. It gets the
    // workspace metadata from Cargo in the current directory.
    let status = Command::new(executable)
        .args(["--nocapture", "--exact"])
        .arg(test)
        .current_dir(stage)
        .env("CARGO", env!("CARGO"))
        .env("CARGO_MANIFEST_DIR", crate_root)
        .env("CARGO_TARGET_DIR", target)
        .env("EWE_DIAGNOSTIC_WORKSPACE", "1")
        .status()?;
    scratch.close()?;
    if !status.success() {
        return Err(
            io::Error::other(format!("Diagnostic test {test:?} fails with {status}")).into(),
        );
    }
    Ok(())
}

fn verify_test(executable: &Path, test: &str) -> Result<(), Box<dyn std::error::Error>> {
    let output = Command::new(executable)
        .args(["--list", "--exact", test])
        .output()?;
    let expected = format!("{test}: test");
    let listing = String::from_utf8(output.stdout)?;
    if !output.status.success() || listing.lines().filter(|line| *line == expected).count() != 1 {
        return Err(
            io::Error::other(format!("Expected one diagnostic test named {test:?}")).into(),
        );
    }
    Ok(())
}

fn stage_manifest(repo: &Path, stage: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let mut manifest = fs::read_to_string(repo.join("Cargo.toml"))?.parse::<Table>()?;
    manifest.retain(|key, _| matches!(key, "cargo-features" | "profile" | "workspace"));
    let workspace = manifest
        .get_mut("workspace")
        .and_then(Value::as_table_mut)
        .ok_or_else(|| io::Error::other("The repository workspace is missing"))?;
    workspace.retain(|key, _| matches!(key, "resolver" | "package" | "dependencies"));
    let dependencies = workspace
        .get_mut("dependencies")
        .and_then(Value::as_table_mut)
        .ok_or_else(|| io::Error::other("The workspace dependencies are missing"))?;
    for dependency in dependencies
        .iter_mut()
        .filter_map(|(_, value)| value.as_table_mut())
    {
        if let Some(path) = dependency.get_mut("path") {
            let relative = path
                .as_str()
                .ok_or_else(|| io::Error::other("Invalid dependency path"))?;
            let absolute = repo.join(relative);
            let absolute = absolute
                .to_str()
                .ok_or_else(|| io::Error::other("Dependency path is not Unicode"))?;
            *path = Value::String(absolute.to_owned());
        }
    }
    manifest.insert(
        "package".to_owned(),
        "name = \"ewe-diagnostic-workspace\"\nversion = \"0.0.0\"\nedition = \"2021\"\npublish = false"
            .parse::<Table>()?
            .into(),
    );
    fs::write(stage.join("Cargo.toml"), toml::to_string(&manifest)?)?;
    Ok(())
}

fn copy_fixtures(source: &Path, destination: &Path) -> io::Result<()> {
    fs::create_dir(destination)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        let output = destination.join(entry.file_name());
        if kind.is_dir() {
            copy_fixtures(&entry.path(), &output)?;
        } else if kind.is_file() {
            fs::copy(entry.path(), output)?;
        } else {
            return Err(io::Error::other(format!(
                "Unsupported fixture file: {}",
                entry.path().display()
            )));
        }
    }
    Ok(())
}
