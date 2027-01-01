//! Live tests for automatic `secrets.toml` and `secrets.yaml` discovery in `ewe_sandbox deploy`.

use std::collections::BTreeMap;

use foundation_core::valtron::block_on_future;
use foundation_deployment_cloudflare::deploy::SecretSource;
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_sandbox::cli::deploy::{
    discover_manifest_secret_names, prepare_worker_options_with_lookup,
};
use foundation_sandbox::shared::limits::SandboxLimits;

#[test]
fn deploy_help_lists_env_selector_for_secrets_manifest() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_agent_sandbox"))
        .args(["deploy", "--help"])
        .output()
        .expect("CLI help runs");
    assert!(output.status.success());
    let help = String::from_utf8(output.stdout).expect("CLI help is valid UTF-8");
    assert!(help.contains("--env"), "deploy help omits --env:\n{help}");
}

#[test]
fn discovers_secrets_toml_beside_sandboxfile_and_deduplicates_with_explicit_flags() {
    let _pool = foundation_core::valtron::initialize_pool(69, Some(2));
    block_on_future(async move {
        let dir = tempfile::tempdir().expect("create tempdir");
        std::fs::write(dir.path().join("Sandboxfile"), "FROM ewe/Cloudflare:0.5.0\n")
            .expect("write Sandboxfile");
        std::fs::write(
            dir.path().join("secrets.toml"),
            r#"[shared]
SESSION_SIGNING_SECRET = "auth/SESSION_SIGNING_SECRET"

[dev]
vault = "auth-dev"
DEV_ONLY_KEY = "auth/DEV_ONLY_KEY"

[prod]
vault = "auth-prod"
TOTP_ENCRYPTION_KEY = "auth/TOTP_ENCRYPTION_KEY"
"#,
        )
        .expect("write secrets.toml");

        let files = NativeFs::new(dir.path()).expect("open NativeFs");
        let limits = SandboxLimits::default();

        let default_names = discover_manifest_secret_names(&files, None, limits.max_message_bytes)
            .await
            .expect("default env selects prod");
        assert_eq!(
            default_names,
            vec![
                "SESSION_SIGNING_SECRET".to_string(),
                "TOTP_ENCRYPTION_KEY".to_string(),
            ]
        );

        let dev_names =
            discover_manifest_secret_names(&files, Some("dev"), limits.max_message_bytes)
                .await
                .expect("explicit --env dev resolves");
        assert_eq!(
            dev_names,
            vec![
                "DEV_ONLY_KEY".to_string(),
                "SESSION_SIGNING_SECRET".to_string(),
            ]
        );

        let mut merged = vec![
            "EXTRA_SECRET".to_string(),
            "SESSION_SIGNING_SECRET".to_string(),
        ];
        merged.extend(default_names);

        let env_values = BTreeMap::from([
            ("EXTRA_SECRET", "extra-value"),
            ("SESSION_SIGNING_SECRET", "session-value"),
            ("TOTP_ENCRYPTION_KEY", "totp-value"),
        ]);
        let (options, store) = prepare_worker_options_with_lookup(merged, false, Vec::new(), |k| {
            env_values.get(k).map(|value| (*value).to_string())
        })
        .expect("merged secrets resolve from local env");

        assert_eq!(
            options.secrets,
            vec![
                "EXTRA_SECRET".to_string(),
                "SESSION_SIGNING_SECRET".to_string(),
                "TOTP_ENCRYPTION_KEY".to_string(),
            ]
        );
        let store = store.expect("secret store is created");
        let resolved = store
            .get("TOTP_ENCRYPTION_KEY", &SecretSource::WorkerSecret)
            .await
            .expect("secret store resolves TOTP_ENCRYPTION_KEY");
        assert_eq!(resolved.expose(), "totp-value");
    });
}

#[test]
fn discovers_secrets_yaml_beside_sandboxfile() {
    let _pool = foundation_core::valtron::initialize_pool(69, Some(2));
    block_on_future(async move {
        let dir = tempfile::tempdir().expect("create tempdir");
        std::fs::write(dir.path().join("Sandboxfile"), "FROM ewe/Cloudflare:0.5.0\n")
            .expect("write Sandboxfile");
        std::fs::write(
            dir.path().join("secrets.yaml"),
            r#"shared:
  API_KEY: "shared/api_key"
production:
  vault: "acme-production"
  SIGNING_KEY: "prod/signing_key"
"#,
        )
        .expect("write secrets.yaml");

        let files = NativeFs::new(dir.path()).expect("open NativeFs");
        let limits = SandboxLimits::default();
        let names = discover_manifest_secret_names(&files, None, limits.max_message_bytes)
            .await
            .expect("secrets.yaml resolves production environment");
        assert_eq!(
            names,
            vec!["API_KEY".to_string(), "SIGNING_KEY".to_string()]
        );
    });
}

#[test]
fn fails_closed_when_both_secrets_toml_and_secrets_yaml_exist() {
    let _pool = foundation_core::valtron::initialize_pool(69, Some(2));
    block_on_future(async move {
        let dir = tempfile::tempdir().expect("create tempdir");
        std::fs::write(dir.path().join("Sandboxfile"), "FROM ewe/Cloudflare:0.5.0\n")
            .expect("write Sandboxfile");
        std::fs::write(
            dir.path().join("secrets.toml"),
            "[prod]\nvault = \"v1\"\nA = \"s/a\"\n",
        )
        .expect("write secrets.toml");
        std::fs::write(
            dir.path().join("secrets.yaml"),
            "prod:\n  vault: \"v1\"\n  A: \"s/a\"\n",
        )
        .expect("write secrets.yaml");

        let files = NativeFs::new(dir.path()).expect("open NativeFs");
        let limits = SandboxLimits::default();
        let error = discover_manifest_secret_names(&files, None, limits.max_message_bytes)
            .await
            .expect_err("ambiguous manifest must fail closed");
        let message = error.to_string();
        assert!(
            message.contains("secrets.toml") && message.contains("secrets.yaml"),
            "unexpected error: {message}"
        );
    });
}

#[test]
fn fails_closed_when_required_manifest_secret_is_missing_from_env() {
    let _pool = foundation_core::valtron::initialize_pool(69, Some(2));
    block_on_future(async move {
        let dir = tempfile::tempdir().expect("create tempdir");
        std::fs::write(dir.path().join("Sandboxfile"), "FROM ewe/Cloudflare:0.5.0\n")
            .expect("write Sandboxfile");
        std::fs::write(
            dir.path().join("secrets.toml"),
            r#"[prod]
vault = "auth-prod"
REQUIRED_ONE = "auth/required_one"
REQUIRED_TWO = "auth/required_two"
"#,
        )
        .expect("write secrets.toml");

        let files = NativeFs::new(dir.path()).expect("open NativeFs");
        let limits = SandboxLimits::default();
        let discovered = discover_manifest_secret_names(&files, None, limits.max_message_bytes)
            .await
            .expect("discover secrets.toml");

        let error = prepare_worker_options_with_lookup(discovered, false, Vec::new(), |name| {
            (name == "REQUIRED_ONE").then(|| "present-value".to_string())
        })
        .err()
        .expect("missing secret must fail closed");
        let message = error.to_string();
        assert!(
            message.contains("REQUIRED_TWO"),
            "error must name missing key REQUIRED_TWO: {message}"
        );
        assert!(
            !message.contains("present-value"),
            "error must never expose secret values: {message}"
        );
    });

    // Verify end-to-end through the real `ewe_sandbox deploy` CLI binary.
    let dir = tempfile::tempdir().expect("create tempdir");
    std::fs::write(dir.path().join("Sandboxfile"), "FROM ewe/Cloudflare:0.5.0\n")
        .expect("write Sandboxfile");
    std::fs::write(
        dir.path().join("secrets.toml"),
        "[prod]\nvault = \"auth-prod\"\nMISSING_CLI_SECRET = \"auth/missing_cli_secret\"\n",
    )
    .expect("write secrets.toml");

    let output = std::process::Command::new(env!("CARGO_BIN_EXE_agent_sandbox"))
        .current_dir(dir.path())
        .args(["deploy", "--name", "auth-core", "."])
        .env_remove("MISSING_CLI_SECRET")
        .output()
        .expect("run ewe_sandbox deploy");
    assert!(!output.status.success(), "CLI deploy must fail closed");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("MISSING_CLI_SECRET"),
        "CLI stderr must name the missing secret key: {stderr}"
    );
}
