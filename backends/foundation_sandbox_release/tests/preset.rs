use std::collections::BTreeMap;

use foundation_sandbox_release::preset::{
    resolve_preset, PresetArtifact, PresetArtifacts, PresetEntry, PresetReference,
    PresetResolutionError, PresetTarget, AGENT_RPC_BASE, AGENT_RPC_PRESET,
};
use foundation_sandbox_release::{
    CatalogError, GuestArch, KernelDriver, NAMESPACED_CATALOG_VERSION,
};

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

fn entry(artifacts: PresetArtifacts) -> PresetEntry {
    PresetEntry {
        program: None,
        base: AGENT_RPC_BASE.to_string(),
        arch: GuestArch::X86_64,
        artifacts,
    }
}

fn rows() -> BTreeMap<PresetTarget, Vec<PresetEntry>> {
    let mut rows = BTreeMap::new();
    rows.insert(
        PresetTarget::Docker,
        vec![entry(PresetArtifacts::Docker {
            image: image("docker.io/ewe/agent-rpc"),
        })],
    );
    rows.insert(
        PresetTarget::Firecracker,
        vec![entry(PresetArtifacts::Firecracker {
            disk: artifact("agent-rpc-guest.tar.gz"),
            kernel: artifact("build-kernel.tar.gz"),
            driver: KernelDriver::Firecracker,
        })],
    );
    rows.insert(
        PresetTarget::Libkrun,
        vec![entry(PresetArtifacts::Libkrun {
            disk: artifact("agent-rpc-guest.tar.gz"),
            kernel: artifact("build-libkrun-kernel.tar.gz"),
        })],
    );
    rows.insert(
        PresetTarget::CloudflareWorker,
        vec![entry(PresetArtifacts::CloudflareWorker {
            modules: artifact("agent-rpc-worker.tar.gz"),
            image: image("docker.io/ewe/agent-rpc-worker"),
        })],
    );
    rows.insert(
        PresetTarget::CloudflareContainer,
        vec![PresetEntry {
            base: "ewe/container-app:1.0.0".into(),
            arch: GuestArch::X86_64,
            artifacts: PresetArtifacts::CloudflareContainer {
                image: image("docker.io/ewe/container-app"),
            },
            program: None,
        }],
    );
    rows
}

fn all_arches() -> BTreeMap<PresetTarget, Vec<PresetEntry>> {
    let mut rows = rows();
    for target in [
        PresetTarget::Docker,
        PresetTarget::Firecracker,
        PresetTarget::Libkrun,
    ] {
        let mut arm = rows[&target][0].clone();
        arm.arch = GuestArch::Aarch64;
        rows.get_mut(&target).unwrap().push(arm);
    }
    rows
}

fn v6_catalog() -> foundation_sandbox_release::Catalog {
    let mut catalog = super::full_v3_catalog();
    catalog.version = NAMESPACED_CATALOG_VERSION;
    catalog.presets = all_arches();
    catalog
}

#[test]
fn command_and_recipe_select_same_exact_release_on_each_target() {
    let rows = rows();
    for (target, entries) in &rows {
        let selector = if *target == PresetTarget::CloudflareContainer {
            "ewe/container-app:1.0.0"
        } else {
            AGENT_RPC_BASE
        };
        let reference = if selector == AGENT_RPC_BASE {
            PresetReference::Preset(AGENT_RPC_PRESET)
        } else {
            PresetReference::Base(selector)
        };
        let resolve = |selected| resolve_preset(entries, selected, *target, GuestArch::X86_64);
        assert_eq!(resolve(reference), resolve(PresetReference::Base(selector)));
        assert_eq!(
            resolve(PresetReference::Base("ewe/agent-rpc:0.0.4")),
            Err(PresetResolutionError::Missing),
        );
        assert_eq!(
            resolve_preset(entries, reference, *target, GuestArch::Aarch64),
            if target.supports_arch(GuestArch::Aarch64) {
                Err(PresetResolutionError::Missing)
            } else {
                Err(PresetResolutionError::InvalidArtifact)
            },
        );
    }
}

#[test]
fn each_target_reads_only_its_own_list() {
    let rows = rows();
    for (target, entries) in &rows {
        assert_eq!(entries[0].artifacts.platform(), *target);
    }
    let docker = &rows[&PresetTarget::Docker][0];
    assert_eq!(
        resolve_preset(
            std::slice::from_ref(docker),
            PresetReference::Base(AGENT_RPC_BASE),
            PresetTarget::CloudflareWorker,
            GuestArch::X86_64,
        ),
        Err(PresetResolutionError::Missing),
    );
}

#[test]
fn conflicting_catalog_rows_cannot_choose_arbitrarily() {
    let mut rows = rows();
    let docker = rows.get_mut(&PresetTarget::Docker).unwrap();
    docker.push(docker[0].clone());
    assert_eq!(
        resolve_preset(
            rows[&PresetTarget::Docker].as_slice(),
            PresetReference::Preset(AGENT_RPC_PRESET),
            PresetTarget::Docker,
            GuestArch::X86_64,
        ),
        Err(PresetResolutionError::Ambiguous),
    );
}

#[test]
fn missing_digest_is_an_invalid_artifact() {
    let mut rows = rows();
    let PresetArtifacts::Docker { image } =
        &mut rows.get_mut(&PresetTarget::Docker).unwrap()[0].artifacts
    else {
        unreachable!()
    };
    image.sha256.clear();
    assert_eq!(
        resolve_preset(
            rows[&PresetTarget::Docker].as_slice(),
            PresetReference::Preset(AGENT_RPC_PRESET),
            PresetTarget::Docker,
            GuestArch::X86_64,
        ),
        Err(PresetResolutionError::InvalidArtifact),
    );
}

#[test]
fn invalid_archive_location_cannot_escape_the_release() {
    let mut rows = rows();
    let PresetArtifacts::Firecracker { disk, .. } =
        &mut rows.get_mut(&PresetTarget::Firecracker).unwrap()[0].artifacts
    else {
        unreachable!()
    };
    disk.location = "../agent-rpc-guest.tar.gz".into();
    assert_eq!(
        resolve_preset(
            rows[&PresetTarget::Firecracker].as_slice(),
            PresetReference::Base(AGENT_RPC_BASE),
            PresetTarget::Firecracker,
            GuestArch::X86_64,
        ),
        Err(PresetResolutionError::InvalidArtifact),
    );
}

#[test]
fn v6_catalog_groups_presets_by_five_target_namespaces() {
    let catalog = v6_catalog();
    assert!(catalog.validate(None).is_ok());
    assert_eq!(catalog.validate_complete(&catalog.release_tag), Ok(()));

    let json = serde_json::to_value(&catalog).unwrap();
    let presets = json.get("presets").unwrap().as_object().unwrap();
    for key in [
        "firecracker",
        "libkrun",
        "docker",
        "cloudflareworker",
        "cloudflarecontainer",
    ] {
        assert!(presets.contains_key(key), "missing target namespace {key}");
    }
    assert!(!presets.contains_key("cloudflare"));

    for (target, list) in catalog.presets.clone() {
        if target == PresetTarget::CloudflareContainer {
            continue;
        }
        for entry in list {
            let mut without = catalog.clone();
            without
                .presets
                .get_mut(&target)
                .unwrap()
                .retain(|candidate| candidate != &entry);
            assert_eq!(
                without.validate_complete(&without.release_tag),
                Err(CatalogError::InvalidPreset)
            );
        }
    }
}

#[test]
fn one_base_name_can_exist_in_both_cloudflare_forms() {
    let mut rows = rows();
    let worker = rows[&PresetTarget::CloudflareWorker][0].clone();
    let mut container = worker.clone();
    container.base = worker.base.clone();
    container.artifacts = PresetArtifacts::CloudflareContainer {
        image: image("docker.io/ewe/agent-rpc-container"),
    };
    container.program = None;
    rows.get_mut(&PresetTarget::CloudflareContainer)
        .unwrap()
        .push(container.clone());

    assert_eq!(
        resolve_preset(
            &rows[&PresetTarget::CloudflareWorker],
            PresetReference::Base(&worker.base),
            PresetTarget::CloudflareWorker,
            GuestArch::X86_64,
        ),
        Ok(&worker)
    );
    assert_eq!(
        resolve_preset(
            &rows[&PresetTarget::CloudflareContainer],
            PresetReference::Base(&container.base),
            PresetTarget::CloudflareContainer,
            GuestArch::X86_64,
        ),
        Ok(&container)
    );
}

#[test]
fn container_preset_needs_no_program_recipe() {
    let mut rows = rows();
    let container = &rows[&PresetTarget::CloudflareContainer][0];
    assert!(container.program.is_none());
    assert_eq!(
        resolve_preset(
            std::slice::from_ref(container),
            PresetReference::Base("ewe/container-app:1.0.0"),
            PresetTarget::CloudflareContainer,
            GuestArch::X86_64,
        ),
        Ok(container)
    );

    // A native target still needs the agent service or a program recipe.
    let mut docker = rows.remove(&PresetTarget::Docker).unwrap();
    docker[0].base = "ewe/http-identity:1.0.0".into();
    docker[0].program = None;
    assert_eq!(
        resolve_preset(
            &docker,
            PresetReference::Base("ewe/http-identity:1.0.0"),
            PresetTarget::Docker,
            GuestArch::X86_64,
        ),
        Err(PresetResolutionError::InvalidArtifact)
    );
}

#[test]
fn v6_requires_the_agent_preset() {
    let mut catalog = super::full_v3_catalog();
    catalog.version = NAMESPACED_CATALOG_VERSION;
    let mut program = rows().remove(&PresetTarget::Docker).unwrap();
    program[0].base = "ewe/http-identity:1.0.0".into();
    program[0].program = Some(foundation_sandbox_release::preset::ProgramRecipe {
        file: "server.py".into(),
        command: vec!["/usr/local/bin/python3".into(), "server.py".into()],
        port: 8090,
    });
    catalog.presets.insert(PresetTarget::Docker, program);
    assert_eq!(
        catalog.validate(None),
        Err(CatalogError::InvalidPreset),
        "a version 6 program-only catalog is invalid"
    );
    assert_eq!(
        catalog.validate_complete(&catalog.release_tag),
        Err(CatalogError::InvalidPreset)
    );

    let mut complete = catalog.clone();
    complete.presets = all_arches();
    assert_eq!(complete.validate_complete(&complete.release_tag), Ok(()));
}

#[test]
fn v6_requires_libkrun_presets_for_both_architectures() {
    let mut catalog = v6_catalog();
    let libkrun = catalog.presets.get_mut(&PresetTarget::Libkrun).unwrap();
    libkrun.retain(|entry| entry.arch == GuestArch::X86_64);
    assert_eq!(
        catalog.validate_complete(&catalog.release_tag),
        Err(CatalogError::InvalidPreset)
    );
}

#[test]
fn versions_four_and_five_are_rejected() {
    for version in [4, 5] {
        let mut catalog = super::full_v3_catalog();
        catalog.version = version;
        assert_eq!(
            catalog.validate(None),
            Err(CatalogError::UnsupportedVersion)
        );
    }
}

#[test]
fn program_recipe_resolves_by_name_and_version_and_checks_the_project_member() {
    use foundation_sandbox_release::preset::ProgramRecipe;
    let mut catalog = v6_catalog();
    let mut program = catalog.presets[&PresetTarget::Docker][0].clone();
    program.base = "ewe/http-identity:1.0.0".into();
    program.program = Some(ProgramRecipe {
        file: "server.py".into(),
        command: vec!["/usr/local/bin/python3".into(), "server.py".into()],
        port: 8090,
    });
    catalog
        .presets
        .get_mut(&PresetTarget::Docker)
        .unwrap()
        .push(program.clone());
    assert_eq!(catalog.validate_complete(&catalog.release_tag), Ok(()));

    let docker = catalog.presets[&PresetTarget::Docker].as_slice();
    let resolve = |entries: &[PresetEntry], reference| {
        resolve_preset(entries, reference, PresetTarget::Docker, GuestArch::X86_64).cloned()
    };
    assert_eq!(
        resolve(docker, PresetReference::Preset("http_identity")),
        Ok(program.clone())
    );
    assert_eq!(
        resolve(docker, PresetReference::Base("ewe/http-identity:1.0.0")),
        Ok(program)
    );
    for member in [
        "../server.py",
        "/tmp/server.py",
        "manifest.json",
        "Sandboxfile",
        "a/b",
    ] {
        catalog
            .presets
            .get_mut(&PresetTarget::Docker)
            .unwrap()
            .last_mut()
            .unwrap()
            .program
            .as_mut()
            .unwrap()
            .file = member.into();
        assert_eq!(
            resolve(
                catalog.presets[&PresetTarget::Docker].as_slice(),
                PresetReference::Preset("http_identity")
            ),
            Err(PresetResolutionError::InvalidArtifact)
        );
    }
}

#[test]
fn cloudflare_targets_reject_an_arm64_artifact() {
    let mut worker = rows()
        .remove(&PresetTarget::CloudflareWorker)
        .unwrap()
        .pop()
        .unwrap();
    worker.arch = GuestArch::Aarch64;
    assert_eq!(
        resolve_preset(
            std::slice::from_ref(&worker),
            PresetReference::Base(AGENT_RPC_BASE),
            PresetTarget::CloudflareWorker,
            GuestArch::Aarch64,
        ),
        Err(PresetResolutionError::InvalidArtifact)
    );
    assert!(PresetTarget::CloudflareWorker.supports_arch(GuestArch::X86_64));
    assert!(PresetTarget::CloudflareContainer.supports_arch(GuestArch::X86_64));
    assert!(!PresetTarget::CloudflareWorker.supports_arch(GuestArch::Aarch64));
    assert!(!PresetTarget::CloudflareContainer.supports_arch(GuestArch::Aarch64));
    assert!(!PresetTarget::CloudflareWorker.is_native());
    assert!(PresetTarget::CloudflareWorker.is_cloudflare());
}
