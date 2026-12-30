//! Stage the shared resources for native application packages.
fn main() -> std::io::Result<()> {
    if std::env::var("CARGO_CFG_TARGET_FAMILY").as_deref() == Ok("wasm") {
        return Ok(());
    }

    #[cfg(feature = "desktop-launch")]
    if matches!(
        std::env::var("CARGO_CFG_TARGET_OS").as_deref(),
        Ok("macos" | "windows" | "linux")
    ) {
        foundation_resources::build::DesktopLaunch::from_cargo("../public").build()?;
    }

    // Dependency builds package resources only when the caller selects a resource target.
    println!("cargo:rerun-if-env-changed=EWE_RESOURCE_TARGET");
    if !cfg!(feature = "package-resources") && std::env::var_os("EWE_RESOURCE_TARGET").is_none() {
        return Ok(());
    }

    let mut resources = foundation_resources::ResourceBundler::from_manifest("resources.toml")?;
    resources.merge_resource_env()?;
    resources.generated("version.txt", env!("CARGO_PKG_VERSION"))?;
    let theme_path = resolve_native_theme_path()?;
    println!("cargo:rerun-if-changed={}", theme_path.display());
    let theme_json = std::fs::read_to_string(&theme_path)?;
    resources.generated("native-theme.json", &theme_json)?;
    let targets = resources.selected_targets()?;
    if targets.android() || targets.ios() {
        stage_explorer_media(&mut resources)?;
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
    if targets.android() || targets.ios() {
        let package = std::env::var_os("CARGO_MANIFEST_DIR")
            .ok_or_else(|| std::io::Error::other("Missing CARGO_MANIFEST_DIR"))?;
        let public = std::path::PathBuf::from(package).join("../public");
        foundation_resources::build::launch::stage_from_cargo(&public)?;
    }
    Ok(())
}

/// Resolve the shared native theme file from the package or repository root.
fn resolve_native_theme_path() -> std::io::Result<std::path::PathBuf> {
    let manifest_dir = std::path::PathBuf::from(
        std::env::var_os("CARGO_MANIFEST_DIR")
            .ok_or_else(|| std::io::Error::other("Missing CARGO_MANIFEST_DIR"))?,
    );
    let relative = manifest_dir.join("../../../src/stories/explorer/native-theme.json");
    if relative.is_file() {
        return Ok(relative);
    }
    for ancestor in manifest_dir.ancestors() {
        let candidate =
            ancestor.join("backends/foundation_ui/src/stories/explorer/native-theme.json");
        if candidate.is_file() {
            return Ok(candidate);
        }
    }
    Err(std::io::Error::new(
        std::io::ErrorKind::NotFound,
        format!(
            "Could not find native-theme.json from {}",
            manifest_dir.display()
        ),
    ))
}

/// Resolve the shared explorer media directory from the package or repository root.
fn resolve_explorer_media_dir() -> std::io::Result<std::path::PathBuf> {
    let manifest_dir = std::path::PathBuf::from(
        std::env::var_os("CARGO_MANIFEST_DIR")
            .ok_or_else(|| std::io::Error::other("Missing CARGO_MANIFEST_DIR"))?,
    );
    let relative = manifest_dir.join("../../../assets/explorer-media");
    if relative.is_dir() {
        return Ok(relative);
    }
    for ancestor in manifest_dir.ancestors() {
        let candidate = ancestor.join("backends/foundation_ui/assets/explorer-media");
        if candidate.is_dir() {
            return Ok(candidate);
        }
    }
    Err(std::io::Error::new(
        std::io::ErrorKind::NotFound,
        format!(
            "Could not find assets/explorer-media from {}",
            manifest_dir.display()
        ),
    ))
}

/// Stage explorer portraits, icons, and artwork under `explorer-media/` for mobile targets.
fn stage_explorer_media(resources: &mut foundation_resources::ResourceBundler) -> std::io::Result<()> {
    let media_dir = resolve_explorer_media_dir()?;
    println!("cargo:rerun-if-changed={}", media_dir.display());
    let mut entries = Vec::new();
    collect_media_files(&media_dir, &media_dir, &mut entries)?;
    entries.sort_by(|left, right| left.0.cmp(&right.0));
    for (relative_name, path) in entries {
        println!("cargo:rerun-if-changed={}", path.display());
        let bytes = std::fs::read(&path)?;
        resources.generated(&format!("explorer-media/{relative_name}"), &bytes)?;
    }
    Ok(())
}

fn collect_media_files(
    root: &std::path::Path,
    dir: &std::path::Path,
    out: &mut Vec<(String, std::path::PathBuf)>,
) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            collect_media_files(root, &path, out)?;
        } else if path.is_file() {
            let relative = path
                .strip_prefix(root)
                .map_err(|error| std::io::Error::other(error.to_string()))?;
            let normalized = relative.to_string_lossy().replace('\\', "/");
            out.push((normalized, path));
        }
    }
    Ok(())
}
