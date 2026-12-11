use foundation_sandbox_release::preset::{
    resolve_preset, PresetArtifact, PresetArtifacts, PresetEntry, PresetPlatform, PresetReference,
    PresetResolutionError, AGENT_RPC_BASE, AGENT_RPC_PRESET,
};
use foundation_sandbox_release::{GuestArch, KernelDriver};

fn artifact(name: &str) -> PresetArtifact {
    PresetArtifact {
        location: name.to_owned(),
        sha256: "a".repeat(64),
    }
}

fn image(name: &str) -> PresetArtifact {
    let sha256 = "a".repeat(64);
    PresetArtifact {
        location: format!("{name}@sha256:{sha256}"),
        sha256,
    }
}

fn rows() -> Vec<PresetEntry> {
    [
        PresetArtifacts::Docker {
            image: image("docker.io/ewe/agent-rpc"),
        },
        PresetArtifacts::Firecracker {
            disk: artifact("agent-rpc-guest.tar.gz"),
            kernel: artifact("build-kernel.tar.gz"),
            driver: KernelDriver::Firecracker,
        },
        PresetArtifacts::Cloudflare {
            modules: artifact("agent-rpc-worker.tar.gz"),
            image: image("docker.io/ewe/agent-rpc-worker"),
        },
    ]
    .into_iter()
    .map(|artifacts| PresetEntry {
        program: None,
        base: AGENT_RPC_BASE.to_string(),
        arch: GuestArch::X86_64,
        artifacts,
    })
    .collect()
}

#[test]
fn command_and_recipe_select_same_exact_release_on_each_target() {
    let entries = rows();
    for platform in [
        PresetPlatform::Docker,
        PresetPlatform::Firecracker,
        PresetPlatform::Cloudflare,
    ] {
        let resolve = |selected| resolve_preset(&entries, selected, platform, GuestArch::X86_64);
        assert_eq!(
            resolve(PresetReference::Preset(AGENT_RPC_PRESET)),
            resolve(PresetReference::Base(AGENT_RPC_BASE)),
        );
        assert_eq!(
            resolve(PresetReference::Base("ewe/agent-rpc:0.0.4")),
            Err(PresetResolutionError::Missing),
        );
        assert_eq!(
            resolve_preset(
                &entries,
                PresetReference::Base(AGENT_RPC_BASE),
                platform,
                GuestArch::Aarch64
            ),
            Err(PresetResolutionError::Missing),
        );
    }
}

#[test]
fn conflicting_catalog_rows_cannot_choose_arbitrarily() {
    let mut entries = rows();
    entries.push(entries[0].clone());
    assert_eq!(
        resolve_preset(
            &entries,
            PresetReference::Preset(AGENT_RPC_PRESET),
            PresetPlatform::Docker,
            GuestArch::X86_64
        ),
        Err(PresetResolutionError::Ambiguous),
    );
}

#[test]
fn missing_digest_is_an_invalid_artifact() {
    let mut entries = rows();
    let PresetArtifacts::Docker { image } = &mut entries[0].artifacts else {
        unreachable!()
    };
    image.sha256.clear();
    assert_eq!(
        resolve_preset(
            &entries,
            PresetReference::Preset(AGENT_RPC_PRESET),
            PresetPlatform::Docker,
            GuestArch::X86_64
        ),
        Err(PresetResolutionError::InvalidArtifact),
    );
}

#[test]
fn invalid_archive_location_cannot_escape_the_release() {
    let mut entries = rows();
    let PresetArtifacts::Firecracker { disk, .. } = &mut entries[1].artifacts else {
        unreachable!()
    };
    disk.location = "../agent-rpc-guest.tar.gz".into();
    assert_eq!(
        resolve_preset(
            &entries,
            PresetReference::Base(AGENT_RPC_BASE),
            PresetPlatform::Firecracker,
            GuestArch::X86_64
        ),
        Err(PresetResolutionError::InvalidArtifact),
    );
}

#[test]
fn v4_catalog_carries_presets_without_changing_legacy_catalogs() {
    use super::full_v3_catalog;
    use foundation_sandbox_release::{Catalog, CatalogError, PRESET_CATALOG_VERSION};
    let mut catalog = full_v3_catalog();
    let legacy = serde_json::to_value(&catalog).unwrap();
    assert!(legacy.get("presets").is_none());
    assert_eq!(
        serde_json::from_value::<Catalog>(legacy).unwrap().presets,
        Vec::<PresetEntry>::new(),
    );

    catalog.presets = rows();
    assert_eq!(catalog.validate(None), Err(CatalogError::InvalidPreset));
    catalog.version = PRESET_CATALOG_VERSION;
    assert!(catalog.validate(None).is_ok());
    assert_eq!(
        catalog.validate_complete(&catalog.release_tag),
        Err(CatalogError::InvalidPreset)
    );
    let arm_rows = rows().into_iter().filter_map(|mut entry| {
        if entry.artifacts.platform() == PresetPlatform::Cloudflare {
            return None;
        }
        entry.arch = GuestArch::Aarch64;
        Some(entry)
    });
    catalog.presets.extend(arm_rows);
    assert_eq!(catalog.presets.len(), 5);
    assert_eq!(catalog.validate_complete(&catalog.release_tag), Ok(()));

    for index in 0..catalog.presets.len() {
        let removed = catalog.presets.remove(index);
        assert_eq!(
            catalog.validate_complete(&catalog.release_tag),
            Err(CatalogError::InvalidPreset)
        );
        catalog.presets.insert(index, removed);
    }

    let mut unsupported = rows().pop().unwrap();
    assert_eq!(unsupported.artifacts.platform(), PresetPlatform::Cloudflare);
    unsupported.arch = GuestArch::Aarch64;
    assert_eq!(
        resolve_preset(
            std::slice::from_ref(&unsupported),
            PresetReference::Base(AGENT_RPC_BASE),
            PresetPlatform::Cloudflare,
            GuestArch::Aarch64,
        ),
        Err(PresetResolutionError::InvalidArtifact)
    );
    catalog.presets.push(unsupported);
    assert_eq!(catalog.validate(None), Err(CatalogError::InvalidPreset));
}

#[test]
fn program_recipe_resolves_by_name_and_version_and_checks_the_project_member() {
    use foundation_sandbox_release::preset::ProgramRecipe;
    let mut entries = rows();
    let mut program = entries[0].clone();
    program.base = "ewe/http-identity:1.0.0".into();
    program.program = Some(ProgramRecipe {
        file: "server.py".into(),
        command: vec!["/usr/local/bin/python3".into(), "server.py".into()],
        port: 8090,
    });
    let mut standalone = super::full_v3_catalog();
    standalone.version = foundation_sandbox_release::PROGRAM_CATALOG_VERSION;
    standalone.presets.push(program.clone());
    assert!(standalone
        .validate_complete(&standalone.release_tag)
        .is_ok());
    standalone.version = foundation_sandbox_release::PRESET_CATALOG_VERSION;
    assert!(standalone.validate(None).is_err());
    entries.push(program.clone());
    let resolve = |entries: &[PresetEntry], reference| {
        resolve_preset(
            entries,
            reference,
            PresetPlatform::Docker,
            GuestArch::X86_64,
        )
        .cloned()
    };
    assert_eq!(
        resolve(&entries, PresetReference::Preset("http_identity")),
        Ok(program.clone())
    );
    assert_eq!(
        resolve(&entries, PresetReference::Base("ewe/http-identity:1.0.0")),
        Ok(program)
    );
    for member in [
        "../server.py",
        "/tmp/server.py",
        "manifest.json",
        "Sandboxfile",
        "a/b",
    ] {
        entries.last_mut().unwrap().program.as_mut().unwrap().file = member.into();
        assert_eq!(
            resolve(&entries, PresetReference::Preset("http_identity")),
            Err(PresetResolutionError::InvalidArtifact)
        );
    }
}
