use super::{BoxedError, ProjectTemplates};
use foundation_packager::{Directorate, PackageConfig, PackageGenerator};
use std::{fs, io, path::Path};

pub(crate) fn identifier(word: &str) -> bool {
    word.starts_with(|c: char| c.is_ascii_alphabetic())
        && word.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

pub(crate) fn package_identifier(id: &str) -> bool {
    const RESERVED: &[&str] = &[
        "as",
        "break",
        "class",
        "continue",
        "do",
        "else",
        "false",
        "for",
        "fun",
        "if",
        "in",
        "interface",
        "is",
        "null",
        "object",
        "package",
        "return",
        "super",
        "this",
        "throw",
        "true",
        "try",
        "typealias",
        "typeof",
        "val",
        "var",
        "when",
        "while",
    ];
    id.contains('.')
        && id
            .split('.')
            .all(|part| identifier(part) && !RESERVED.contains(&part))
}

pub(crate) fn release_values() -> Result<serde_json::Map<String, serde_json::Value>, BoxedError> {
    let release: toml::Table =
        include_str!(concat!(env!("OUT_DIR"), "/mobile-release.toml")).parse()?;
    let mut values = serde_json::Map::new();
    for (name, key) in [
        ("VERSION", "version"),
        ("REPOSITORY", "repository"),
        ("MAVEN_GROUP", "maven_group"),
        ("SWIFT_PRODUCT", "swift_product"),
    ] {
        values.insert(
            name.into(),
            release
                .get(key)
                .and_then(toml::Value::as_str)
                .ok_or_else(|| format!("Missing mobile release setting {key}"))?
                .into(),
        );
    }
    let rust_crates = crate::RUST_CRATE_VERSIONS.parse::<toml::Table>()?;
    values.insert("RUST_CRATES".into(), serde_json::to_value(rust_crates)?);
    Ok(values)
}

pub(crate) fn values(
    project: &str,
    id: &str,
    host: &str,
) -> Result<serde_json::Map<String, serde_json::Value>, BoxedError> {
    let mut values = release_values()?;
    for (key, value) in [("PROJECT_NAME", project), ("APP_ID", id), ("HOST", host)] {
        values.insert(key.into(), value.into());
    }
    values.insert("COMPOSED".into(), false.into());
    Ok(values)
}

pub(super) fn generate(
    template: &str,
    project: &str,
    parent: &Path,
    id: &str,
    host: &str,
) -> Result<(), BoxedError> {
    if !identifier(project) {
        return Err("Project name must start with a letter and contain only letters, numbers, or underscores.".into());
    }
    if !package_identifier(id) || (template == "ios-app" && id.contains('_')) {
        return Err(format!("Invalid application identifier: {id}").into());
    }

    let mut values = values(project, id, host)?;
    let dest = parent.join(project);
    fs::create_dir_all(parent)?;
    fs::create_dir(&dest)
        .map_err(|e| io::Error::new(e.kind(), format!("{}: {e}", dest.display())))?;
    let resources = if host == "on-device" {
        "rust"
    } else {
        "resources"
    };
    values.insert("RESOURCE_PACKAGE".into(), resources.into());
    let resource_target = if template == "ios-app" {
        "ios"
    } else {
        "android"
    };
    values.insert("RESOURCE_TARGETS".into(), vec![resource_target].into());
    let build = || -> Result<(), BoxedError> {
        let packager = PackageGenerator::new(Directorate::<ProjectTemplates>::default());
        for variant in ["common", host] {
            packager.create(PackageConfig::new(
                parent.into(),
                values.clone(),
                format!("{template}/{variant}"),
                project.into(),
            ))?;
        }
        packager.create(PackageConfig::new(
            dest.clone(),
            values.clone(),
            "mobile-resources",
            resources,
        ))?;
        if host == "on-device" {
            packager.create(PackageConfig::new(
                dest.clone(),
                values,
                "mobile-rust",
                "rust",
            ))?;
            executable(&dest.join("build-rust.sh"))?;
        } else {
            packager.create(PackageConfig::new(
                dest.clone(),
                values,
                "mobile-resource-provider",
                resources,
            ))?;
        }
        if template == "ios-app" {
            let xcode = dest.join("Starter.xcodeproj");
            let schemes = xcode.join("xcshareddata/xcschemes");
            fs::rename(
                schemes.join("Starter.xcscheme"),
                schemes.join(format!("{project}.xcscheme")),
            )?;
            fs::rename(xcode, dest.join(format!("{project}.xcodeproj")))?;
        } else {
            executable(&dest.join("gradlew"))?;
        }
        Ok(())
    };
    if let Err(error) = build() {
        fs::remove_dir_all(&dest)
            .map_err(|cleanup| format!("{error}. Cannot remove {}: {cleanup}", dest.display()))?;
        return Err(error);
    }
    Ok(())
}

pub(crate) fn executable(path: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o755))?;
    }
    #[cfg(not(unix))]
    fs::metadata(path)?;
    Ok(())
}
