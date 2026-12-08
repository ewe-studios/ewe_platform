#![cfg(not(target_family = "wasm"))]

use std::path::PathBuf;

use cf_sandbox_demo::tasks::deploy::{plan, task_set};
use foundation_context::Ctx;
use foundation_deployment_cloudflare::deploy::{Binding, ContainerImage, DeploymentPlan};
use foundation_tasks::TaskRunner;

#[test]
fn the_example_and_standalone_plans_have_separate_configuration() {
    let standalone = DeploymentPlan::sandbox_worker();
    let demo = plan(
        Some("ewe-sandbox-rust-example".to_string()),
        PathBuf::from("build/index.js"),
        "native-demo:test".to_string(),
    )
    .expect("the checked example configuration produces a plan");
    let persistent = plan(
        None,
        PathBuf::from("build/index.js"),
        "native-demo:test".to_string(),
    )
    .expect("the checked configuration gives the persistent plan");
    assert_eq!(persistent.worker.name, "ewe-sandbox-demo");
    assert_eq!(persistent.containers[0].name, "ewe-sandbox-demo-container");
    assert_eq!(standalone.worker.name, "ewe-sandbox");
    assert_eq!(standalone.secrets[0].name, "SANDBOX_TOKEN");
    assert!(!standalone
        .bindings
        .iter()
        .any(|binding| binding.name() == "SANDBOX_GUEST_SERVICE_MANIFEST"));
    assert_eq!(demo.worker.name, "ewe-sandbox-rust-example");
    assert_eq!(demo.containers[0].name, demo.worker.name);
    assert_eq!(
        demo.containers[0].image,
        ContainerImage::LocalImage("native-demo:test".to_string())
    );
    assert_eq!(demo.worker.cpu_ms, Some(60_000));
    assert_eq!(demo.migrations[0].tag, "v1");
    assert_eq!(demo.migrations[1].tag, "v2");
    assert_eq!(
        demo.migrations[1].renamed_classes,
        [("ModelSlaveDo".to_string(), "AgentDo".to_string())]
    );
    assert_eq!(demo.secrets[0].name, "OPENROUTER_API_KEY");
    assert!(demo.bindings.iter().any(
        |binding| matches!(binding, Binding::PlainText { name, .. } if name == "SANDBOX_GUEST_SERVICE_MANIFEST")
    ));
    assert!(demo
        .bindings
        .iter()
        .all(|binding| binding.name() != "SANDBOX_CONTROL_ONLY"));
}

#[test]
fn the_task_help_names_only_prepared_artifact_inputs() {
    let mut runner = TaskRunner::new(Ctx::host(), Vec::new());
    runner
        .register(task_set().expect("define project tasks"))
        .expect("register project tasks");
    let result = runner
        .root_command()
        .try_get_matches_from(["cf-sandbox-demo", "tasks", "deploy", "--help"])
        .expect_err("the task renders help");
    let help = result.to_string();
    for option in ["--name", "--worker-main", "--guest-image"] {
        assert!(help.contains(option), "help omits {option}");
    }
    for credential in ["--api-token", "--openrouter-key"] {
        assert!(!help.contains(credential));
    }
}
