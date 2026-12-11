//! Target-namespaced preset selection and Cloudflare deployer inputs.

use foundation_sandbox::native::workload::{preset_target_for_driver, CloudflarePresetDeployment};
use foundation_sandbox::shared::ids::DriverId;
use foundation_sandbox_release::preset::{
    PresetArtifact, PresetArtifacts, PresetEntry, PresetTarget, AGENT_RPC_BASE,
};
use foundation_sandbox_release::GuestArch;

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

fn entry(base: &str, artifacts: PresetArtifacts) -> PresetEntry {
    PresetEntry {
        base: base.to_owned(),
        arch: GuestArch::X86_64,
        artifacts,
        program: None,
    }
}

#[test]
fn preset_target_maps_libkrun_and_both_cloudflare_drivers() {
    assert_eq!(
        preset_target_for_driver(DriverId::Libkrun),
        Some(PresetTarget::Libkrun)
    );
    assert_eq!(
        preset_target_for_driver(DriverId::CloudflareWorker),
        Some(PresetTarget::CloudflareWorker)
    );
    assert_eq!(
        preset_target_for_driver(DriverId::CloudflareContainer),
        Some(PresetTarget::CloudflareContainer)
    );
    assert_eq!(
        preset_target_for_driver(DriverId::Firecracker),
        Some(PresetTarget::Firecracker)
    );
    assert_eq!(
        preset_target_for_driver(DriverId::Docker),
        Some(PresetTarget::Docker)
    );
    assert_eq!(preset_target_for_driver(DriverId::Nested), None);
    assert_eq!(preset_target_for_driver(DriverId::CloudflareDo), None);
}

#[test]
fn cloudflare_worker_preset_receives_modules_and_image() {
    let preset = entry(
        AGENT_RPC_BASE,
        PresetArtifacts::CloudflareWorker {
            modules: artifact("agent-rpc-worker.tar.gz"),
            image: image("docker.io/ewe/agent-rpc-worker"),
        },
    );
    let deployment =
        CloudflarePresetDeployment::for_entry(&preset).expect("the Worker preset is Cloudflare");
    assert_eq!(deployment.target, PresetTarget::CloudflareWorker);
    assert_eq!(
        deployment
            .modules
            .as_ref()
            .expect("the Worker modules")
            .location,
        "agent-rpc-worker.tar.gz"
    );
    assert_eq!(deployment.image.location, preset_image());
    assert!(!deployment.uses_native_archive());
    let image = deployment
        .container_image(PresetTarget::CloudflareWorker)
        .expect("the registry image");
    let foundation_deployment_cloudflare::deploy::ContainerImage::Registry { tag, digest } = image
    else {
        panic!("the catalog image must use its registry digest")
    };
    assert_eq!(tag, "docker.io/ewe/agent-rpc-worker");
    assert_eq!(digest, Some(format!("sha256:{}", "a".repeat(64))));
}

#[test]
fn cloudflare_container_preset_receives_the_image_only() {
    let preset = entry(
        "ewe/container-app:1.0.0",
        PresetArtifacts::CloudflareContainer {
            image: image("docker.io/ewe/container-app"),
        },
    );
    let deployment =
        CloudflarePresetDeployment::for_entry(&preset).expect("the container preset is Cloudflare");
    assert_eq!(deployment.target, PresetTarget::CloudflareContainer);
    assert!(deployment.modules.is_none());
    let image = deployment
        .container_image(PresetTarget::CloudflareContainer)
        .expect("the registry image");
    assert_eq!(
        image,
        foundation_deployment_cloudflare::deploy::ContainerImage::Registry {
            tag: "docker.io/ewe/container-app".to_owned(),
            digest: Some(format!("sha256:{}", "a".repeat(64))),
        }
    );
    assert!(!deployment.uses_native_archive());
}

#[test]
fn one_base_in_both_cloudflare_forms_maps_each_form() {
    let worker = entry(
        AGENT_RPC_BASE,
        PresetArtifacts::CloudflareWorker {
            modules: artifact("worker.tar.gz"),
            image: image("docker.io/ewe/agent-rpc-worker"),
        },
    );
    let container = entry(
        AGENT_RPC_BASE,
        PresetArtifacts::CloudflareContainer {
            image: image("docker.io/ewe/agent-rpc-container"),
        },
    );
    let worker = CloudflarePresetDeployment::for_entry(&worker).expect("Worker form");
    let container = CloudflarePresetDeployment::for_entry(&container).expect("container form");
    assert_eq!(worker.target, PresetTarget::CloudflareWorker);
    assert_eq!(container.target, PresetTarget::CloudflareContainer);
    assert!(worker.modules.is_some());
    assert!(container.modules.is_none());
    assert_ne!(worker.image, container.image);
}

#[test]
fn native_preset_is_rejected_by_the_cloudflare_mapping() {
    let preset = entry(
        AGENT_RPC_BASE,
        PresetArtifacts::Libkrun {
            disk: artifact("agent-rpc-guest.tar.gz"),
            kernel: artifact("build-libkrun-kernel.tar.gz"),
        },
    );
    assert!(CloudflarePresetDeployment::for_entry(&preset).is_err());
}

fn preset_image() -> String {
    format!("docker.io/ewe/agent-rpc-worker@sha256:{}", "a".repeat(64))
}
