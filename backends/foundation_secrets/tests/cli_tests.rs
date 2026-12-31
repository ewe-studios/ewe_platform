//! Integration tests for the `foundation-secrets` `clap` command-line interface.

#![cfg(not(target_family = "wasm"))]

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::sync::Arc;

use base64::Engine as _;
use clap::Parser as _;
use foundation_context::Ctx;
use foundation_db::TursoStorage;
use foundation_secrets::cli::{
    Cli, CliManifestFormat, Command as CliCommand, ExportFormat, ImportFormat, ManifestCommand,
    VaultCommand,
};
use foundation_secrets::{
    mint_token, AuditStreamConfig, KekSealer, KeySealer, ManifestFormat, MemoryAuditStream,
    MemorySecretVaultStore, MemoryTokenPolicyStore, ScopeAccess, SecretManifest, SecretValue,
    SecretVaultManager, SecretsServiceHandler, SqlSecretVaultStore, SqlTokenPolicyStore,
    TokenPolicyConfig, TokenPolicyStore as _, VaultName,
};
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_foundation-secrets");

fn test_kek_b64(seed_byte: u8) -> String {
    let key = [seed_byte; 32];
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(key)
}

fn run_bin(args: &[&str], cwd: &Path, envs: &[(&str, &str)], stdin_bytes: Option<&[u8]>) -> Output {
    let mut cmd = Command::new(BIN);
    cmd.args(args)
        .current_dir(cwd)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (key, value) in envs {
        cmd.env(key, value);
    }
    if stdin_bytes.is_some() {
        cmd.stdin(Stdio::piped());
    } else {
        cmd.stdin(Stdio::null());
    }
    let mut child = cmd.spawn().expect("spawn foundation-secrets binary");
    if let Some(bytes) = stdin_bytes {
        let mut child_stdin = child.stdin.take().expect("piped stdin");
        child_stdin.write_all(bytes).expect("write stdin bytes");
        drop(child_stdin);
    }
    child
        .wait_with_output()
        .expect("wait for foundation-secrets binary")
}

#[test]
fn clap_parser_accepts_manifest_run_and_export_subcommands() {
    let parsed = Cli::try_parse_from([
        "foundation-secrets",
        "manifest",
        "check",
        "--manifest",
        "secrets.toml",
        "--env",
        "prod",
        "--format",
        "toml",
    ])
    .expect("parse manifest check");
    match parsed.command {
        CliCommand::Manifest(args) => match args.command {
            ManifestCommand::Check(check) => {
                assert_eq!(check.manifest, Path::new("secrets.toml"));
                assert_eq!(check.env, "prod");
                assert_eq!(check.format, Some(CliManifestFormat::Toml));
            }
        },
        other => panic!("unexpected command: {other:?}"),
    }

    let parsed = Cli::try_parse_from([
        "foundation-secrets",
        "run",
        "--manifest",
        "secrets.yaml",
        "--env",
        "prod",
        "--db",
        "/tmp/vault.db",
        "--kek-env",
        "MY_KEK",
        "--token-env",
        "MY_TOKEN",
        "--no-redact",
        "--",
        "/bin/sh",
        "-c",
        "echo ok",
    ])
    .expect("parse run");
    match parsed.command {
        CliCommand::Run(run) => {
            assert_eq!(run.manifest, Path::new("secrets.yaml"));
            assert_eq!(run.env, "prod");
            assert_eq!(run.db.as_deref(), Some(Path::new("/tmp/vault.db")));
            assert!(run.url.is_none());
            assert_eq!(run.kek.kek_env.as_deref(), Some("MY_KEK"));
            assert!(run.kek.kek_file.is_none());
            assert_eq!(run.remote_auth.token_env.as_deref(), Some("MY_TOKEN"));
            assert!(run.no_redact);
            assert_eq!(run.command, vec!["/bin/sh", "-c", "echo ok"]);
        }
        other => panic!("unexpected command: {other:?}"),
    }

    let parsed = Cli::try_parse_from([
        "foundation-secrets",
        "export",
        "--manifest",
        "secrets.toml",
        "--env",
        "prod",
        "--db",
        "/tmp/vault.db",
        "--kek-file",
        "/run/secrets/kek",
        "--format",
        "wrangler-bulk",
    ])
    .expect("parse export");
    match parsed.command {
        CliCommand::Export(export) => {
            assert_eq!(export.format, ExportFormat::WranglerBulk);
            assert_eq!(
                export.kek.kek_file.as_deref(),
                Some(Path::new("/run/secrets/kek"))
            );
        }
        other => panic!("unexpected command: {other:?}"),
    }
}

#[test]
#[allow(clippy::too_many_lines)]
fn clap_parser_accepts_vault_subcommands() {
    let parsed = Cli::try_parse_from([
        "foundation-secrets",
        "vault",
        "create",
        "--db",
        "/tmp/vault.db",
        "--vault",
        "acme-prod",
        "--environment",
        "prod",
        "--kek-id",
        "kek-v1",
    ])
    .expect("parse vault create");
    assert!(matches!(
        parsed.command,
        CliCommand::Vault(v) if matches!(v.command, VaultCommand::Create(_))
    ));

    let parsed = Cli::try_parse_from([
        "foundation-secrets",
        "vault",
        "list",
        "--db",
        "/tmp/vault.db",
    ])
    .expect("parse vault list");
    assert!(matches!(
        parsed.command,
        CliCommand::Vault(v) if matches!(v.command, VaultCommand::List(_))
    ));

    let parsed = Cli::try_parse_from([
        "foundation-secrets",
        "vault",
        "put",
        "--db",
        "/tmp/vault.db",
        "--vault",
        "acme-prod",
        "--scope",
        "prod",
        "--name",
        "database_url",
        "--value-stdin",
        "--tag",
        "database",
        "--tag",
        "critical",
        "--kek-id",
        "kek-v1",
        "--kek-env",
        "MY_KEK",
    ])
    .expect("parse vault put");
    match parsed.command {
        CliCommand::Vault(v) => match v.command {
            VaultCommand::Put(put) => {
                assert!(put.value_source.value_stdin);
                assert_eq!(put.tags, vec!["database", "critical"]);
                assert_eq!(put.kek_id.as_deref(), Some("kek-v1"));
            }
            other => panic!("unexpected vault subcommand: {other:?}"),
        },
        other => panic!("unexpected command: {other:?}"),
    }

    let parsed = Cli::try_parse_from([
        "foundation-secrets",
        "vault",
        "delete",
        "--db",
        "/tmp/vault.db",
        "--vault",
        "acme-prod",
        "--scope",
        "prod",
        "--name",
        "database_url",
    ])
    .expect("parse vault delete");
    assert!(matches!(
        parsed.command,
        CliCommand::Vault(v) if matches!(v.command, VaultCommand::Delete(_))
    ));

    let parsed = Cli::try_parse_from([
        "foundation-secrets",
        "vault",
        "list-secrets",
        "--db",
        "/tmp/vault.db",
        "--vault",
        "acme-prod",
        "--scope",
        "prod",
        "--tag",
        "database",
    ])
    .expect("parse vault list-secrets");
    assert!(matches!(
        parsed.command,
        CliCommand::Vault(v) if matches!(v.command, VaultCommand::ListSecrets(_))
    ));

    let parsed = Cli::try_parse_from([
        "foundation-secrets",
        "vault",
        "audit",
        "--db",
        "/tmp/vault.db",
        "--vault",
        "acme-prod",
        "--limit",
        "25",
    ])
    .expect("parse vault audit");
    match parsed.command {
        CliCommand::Vault(v) => match v.command {
            VaultCommand::Audit(audit) => {
                assert_eq!(audit.vault, "acme-prod");
                assert_eq!(audit.limit, Some(25));
            }
            other => panic!("unexpected vault subcommand: {other:?}"),
        },
        other => panic!("unexpected command: {other:?}"),
    }
}

#[test]
fn clap_parser_rejects_missing_and_conflicting_flags() {
    // Conflicting KEK sources on run.
    assert!(Cli::try_parse_from([
        "foundation-secrets",
        "run",
        "--manifest",
        "secrets.toml",
        "--env",
        "prod",
        "--db",
        "vault.db",
        "--kek-env",
        "A",
        "--kek-file",
        "key.bin",
        "--",
        "true",
    ])
    .is_err());

    // Missing child command on run.
    assert!(Cli::try_parse_from([
        "foundation-secrets",
        "run",
        "--manifest",
        "secrets.toml",
        "--env",
        "prod",
        "--db",
        "vault.db",
    ])
    .is_err());

    // Missing value source on vault put.
    assert!(Cli::try_parse_from([
        "foundation-secrets",
        "vault",
        "put",
        "--db",
        "vault.db",
        "--vault",
        "acme-prod",
        "--scope",
        "prod",
        "--name",
        "db_url",
        "--kek-id",
        "kek-v1",
    ])
    .is_err());

    // Conflicting value sources on vault put.
    assert!(Cli::try_parse_from([
        "foundation-secrets",
        "vault",
        "put",
        "--db",
        "vault.db",
        "--vault",
        "acme-prod",
        "--scope",
        "prod",
        "--name",
        "db_url",
        "--value-stdin",
        "--value-env",
        "RAW_SECRET",
        "--kek-id",
        "kek-v1",
    ])
    .is_err());

    // Missing --kek-id on vault create.
    assert!(Cli::try_parse_from([
        "foundation-secrets",
        "vault",
        "create",
        "--db",
        "vault.db",
        "--vault",
        "acme-prod",
    ])
    .is_err());

    // Invalid export format.
    assert!(Cli::try_parse_from([
        "foundation-secrets",
        "export",
        "--manifest",
        "secrets.toml",
        "--env",
        "prod",
        "--db",
        "vault.db",
        "--format",
        "dotenv",
    ])
    .is_err());

    // Missing --env on manifest check.
    assert!(Cli::try_parse_from([
        "foundation-secrets",
        "manifest",
        "check",
        "--manifest",
        "secrets.toml",
    ])
    .is_err());
}

#[test]
#[allow(clippy::too_many_lines)]
fn end_to_end_cli_vault_manifest_export_run_and_audit() {
    let dir = TempDir::new().expect("create temp dir");
    let work_dir = dir.path().join("work");
    std::fs::create_dir_all(&work_dir).expect("create clean working dir");

    let db_path = dir.path().join("secrets.db");
    let db_arg = db_path.to_str().expect("utf-8 db path");
    let kek_b64 = test_kek_b64(42);

    let db_secret = "postgres://prod_user:Sup3rS3cretP@ss9876@db.internal:5432/acme";
    let api_secret = "sk_live_alpha_9182736455_secret_token";

    // 1. Create prod vault with environment lock.
    let create_out = run_bin(
        &[
            "vault",
            "create",
            "--db",
            db_arg,
            "--vault",
            "acme-prod",
            "--environment",
            "prod",
            "--kek-id",
            "kek-v1",
        ],
        &work_dir,
        &[],
        None,
    );
    assert!(
        create_out.status.success(),
        "vault create failed: {}",
        String::from_utf8_lossy(&create_out.stderr)
    );
    let create_stdout = String::from_utf8_lossy(&create_out.stdout);
    assert!(create_stdout.contains("acme-prod"));
    assert!(create_stdout.contains("secret_vault_acme_prod"));
    assert!(create_stdout.contains("environment=prod"));
    assert!(create_stdout.contains("active_kek_id=kek-v1"));

    // 2. List registered vaults.
    let list_out = run_bin(&["vault", "list", "--db", db_arg], &work_dir, &[], None);
    assert!(list_out.status.success());
    let list_stdout = String::from_utf8_lossy(&list_out.stdout);
    assert!(list_stdout.contains("acme-prod"));
    assert!(list_stdout.contains("environment=prod"));
    assert!(list_stdout.contains("active_kek_id=kek-v1"));

    // 3. Put secret via stdin and verify zero plaintext printed.
    let put_db_out = run_bin(
        &[
            "vault",
            "put",
            "--db",
            db_arg,
            "--vault",
            "acme-prod",
            "--scope",
            "prod",
            "--name",
            "database_url",
            "--value-stdin",
            "--tag",
            "database",
            "--tag",
            "critical",
            "--kek-id",
            "kek-v1",
            "--kek-env",
            "TEST_VAULT_KEK",
        ],
        &work_dir,
        &[("TEST_VAULT_KEK", &kek_b64)],
        Some(format!("{db_secret}\n").as_bytes()),
    );
    assert!(
        put_db_out.status.success(),
        "vault put stdin failed: {}",
        String::from_utf8_lossy(&put_db_out.stderr)
    );
    let put_db_stdout = String::from_utf8_lossy(&put_db_out.stdout);
    let put_db_stderr = String::from_utf8_lossy(&put_db_out.stderr);
    assert!(!put_db_stdout.contains(db_secret));
    assert!(!put_db_stderr.contains(db_secret));
    assert!(put_db_stdout.contains("acme-prod/prod/database_url"));
    assert!(put_db_stdout.contains("version=1"));

    // 4. Put second secret via environment variable.
    let put_api_out = run_bin(
        &[
            "vault",
            "put",
            "--db",
            db_arg,
            "--vault",
            "acme-prod",
            "--scope",
            "shared",
            "--name",
            "api_key",
            "--value-env",
            "INPUT_API_SECRET",
            "--tag",
            "payments",
            "--kek-id",
            "kek-v1",
            "--kek-env",
            "TEST_VAULT_KEK",
        ],
        &work_dir,
        &[
            ("TEST_VAULT_KEK", &kek_b64),
            ("INPUT_API_SECRET", api_secret),
        ],
        None,
    );
    assert!(
        put_api_out.status.success(),
        "vault put env failed: {}",
        String::from_utf8_lossy(&put_api_out.stderr)
    );
    assert!(!String::from_utf8_lossy(&put_api_out.stdout).contains(api_secret));

    // 5. List secrets metadata only (never plaintext values).
    let list_sec_out = run_bin(
        &[
            "vault",
            "list-secrets",
            "--db",
            db_arg,
            "--vault",
            "acme-prod",
            "--scope",
            "prod",
            "--tag",
            "database",
        ],
        &work_dir,
        &[],
        None,
    );
    assert!(list_sec_out.status.success());
    let list_sec_stdout = String::from_utf8_lossy(&list_sec_out.stdout);
    assert!(list_sec_stdout.contains("prod/database_url"));
    assert!(list_sec_stdout.contains("version=1"));
    assert!(!list_sec_stdout.contains(db_secret));

    // 6. Write valid TOML manifest, invalid missing-vault manifest, and wrong-env manifest.
    let manifest_path = dir.path().join("secrets.toml");
    std::fs::write(
        &manifest_path,
        r#"
[shared]
API_KEY = "shared/api_key"

[prod]
vault = "acme-prod"
DATABASE_URL = "prod/database_url"

[dev]
vault = "acme-prod"
DATABASE_URL = "prod/database_url"
"#,
    )
    .expect("write secrets.toml");
    let manifest_arg = manifest_path.to_str().expect("utf-8 manifest path");

    let missing_vault_path = dir.path().join("missing_vault.toml");
    std::fs::write(
        &missing_vault_path,
        r#"
[prod]
DATABASE_URL = "prod/database_url"
"#,
    )
    .expect("write missing_vault.toml");
    let missing_vault_arg = missing_vault_path
        .to_str()
        .expect("utf-8 missing vault path");

    // 7. `manifest check` succeeds on valid manifest and fails closed when vault is missing.
    let check_ok = run_bin(
        &[
            "manifest",
            "check",
            "--manifest",
            manifest_arg,
            "--env",
            "prod",
        ],
        &work_dir,
        &[],
        None,
    );
    assert!(
        check_ok.status.success(),
        "manifest check failed: {}",
        String::from_utf8_lossy(&check_ok.stderr)
    );
    let check_stdout = String::from_utf8_lossy(&check_ok.stdout);
    assert!(check_stdout.contains("vault: acme-prod"));
    assert!(check_stdout.contains("environment: prod"));
    assert!(check_stdout.contains("DATABASE_URL -> prod/database_url"));
    assert!(check_stdout.contains("API_KEY -> shared/api_key"));
    assert!(!check_stdout.contains(db_secret));

    let check_missing = run_bin(
        &[
            "manifest",
            "check",
            "--manifest",
            missing_vault_arg,
            "--env",
            "prod",
        ],
        &work_dir,
        &[],
        None,
    );
    assert!(!check_missing.status.success());
    assert!(String::from_utf8_lossy(&check_missing.stderr).contains("missing vault name"));

    // 8. `export --format wrangler-bulk` emits exact JSON for wrangler stdin.
    let export_ok = run_bin(
        &[
            "export",
            "--manifest",
            manifest_arg,
            "--env",
            "prod",
            "--db",
            db_arg,
            "--kek-env",
            "TEST_VAULT_KEK",
            "--format",
            "wrangler-bulk",
        ],
        &work_dir,
        &[("TEST_VAULT_KEK", &kek_b64)],
        None,
    );
    assert!(
        export_ok.status.success(),
        "export wrangler-bulk failed: {}",
        String::from_utf8_lossy(&export_ok.stderr)
    );
    let exported: BTreeMap<String, String> =
        serde_json::from_slice(&export_ok.stdout).expect("valid wrangler bulk JSON");
    assert_eq!(
        exported.get("DATABASE_URL").map(String::as_str),
        Some(db_secret)
    );
    assert_eq!(
        exported.get("API_KEY").map(String::as_str),
        Some(api_secret)
    );
    assert_eq!(exported.len(), 2);

    // 9. `export --env dev` against `acme-prod` (locked to `prod`) fails closed!
    let export_wrong_env = run_bin(
        &[
            "export",
            "--manifest",
            manifest_arg,
            "--env",
            "dev",
            "--db",
            db_arg,
            "--kek-env",
            "TEST_VAULT_KEK",
            "--format",
            "wrangler-bulk",
        ],
        &work_dir,
        &[("TEST_VAULT_KEK", &kek_b64)],
        None,
    );
    assert!(!export_wrong_env.status.success());
    assert_eq!(export_wrong_env.stdout, b"");
    let wrong_env_stderr = String::from_utf8_lossy(&export_wrong_env.stderr);
    assert!(wrong_env_stderr.contains("environment mismatch"));

    // 10. `run` injects secrets into child memory, strips KEK env var, scrubs stdout and stderr,
    //     creates zero `.env` files, and propagates exit codes.
    #[cfg(unix)]
    {
        let expected_len = db_secret.len().to_string();
        let script = format!(
            "test \"${{#DATABASE_URL}}\" -eq {expected_len} && \
             test -z \"${{TEST_VAULT_KEK:-}}\" && \
             echo \"KEY=$DATABASE_URL\" && \
             echo \"ERR=$API_KEY\" >&2"
        );
        let run_out = run_bin(
            &[
                "run",
                "--manifest",
                manifest_arg,
                "--env",
                "prod",
                "--db",
                db_arg,
                "--kek-env",
                "TEST_VAULT_KEK",
                "--",
                "/bin/sh",
                "-c",
                &script,
            ],
            &work_dir,
            &[("TEST_VAULT_KEK", &kek_b64)],
            None,
        );
        assert!(
            run_out.status.success(),
            "run command failed: stdout={} stderr={}",
            String::from_utf8_lossy(&run_out.stdout),
            String::from_utf8_lossy(&run_out.stderr)
        );
        let run_stdout = String::from_utf8_lossy(&run_out.stdout);
        let run_stderr = String::from_utf8_lossy(&run_out.stderr);
        assert_eq!(run_stdout.trim(), "KEY=[REDACTED]");
        assert_eq!(run_stderr.trim(), "ERR=[REDACTED]");
        assert!(!run_stdout.contains(db_secret));
        assert!(!run_stderr.contains(api_secret));

        // Verify zero files (especially no `.env` files) were written into the working directory.
        let entries: Vec<_> = std::fs::read_dir(&work_dir)
            .expect("read working directory")
            .collect();
        assert!(
            entries.is_empty(),
            "expected zero files in work_dir, found: {entries:?}"
        );

        // Verify child exit code propagation.
        let exit_code_out = run_bin(
            &[
                "run",
                "--manifest",
                manifest_arg,
                "--env",
                "prod",
                "--db",
                db_arg,
                "--kek-env",
                "TEST_VAULT_KEK",
                "--",
                "/bin/sh",
                "-c",
                "exit 7",
            ],
            &work_dir,
            &[("TEST_VAULT_KEK", &kek_b64)],
            None,
        );
        assert_eq!(exit_code_out.status.code(), Some(7));

        // Verify `--no-redact` disables redaction when explicitly requested.
        let raw_out = run_bin(
            &[
                "run",
                "--manifest",
                manifest_arg,
                "--env",
                "prod",
                "--db",
                db_arg,
                "--kek-env",
                "TEST_VAULT_KEK",
                "--no-redact",
                "--",
                "/bin/sh",
                "-c",
                "echo \"KEY=$DATABASE_URL\"",
            ],
            &work_dir,
            &[("TEST_VAULT_KEK", &kek_b64)],
            None,
        );
        assert!(raw_out.status.success());
        assert_eq!(
            String::from_utf8_lossy(&raw_out.stdout).trim(),
            format!("KEY={db_secret}")
        );
    }

    // 11. Verify `--kek-file` works identically for export.
    let kek_file_path = dir.path().join("kek.key");
    std::fs::write(&kek_file_path, kek_b64.as_bytes()).expect("write kek file");
    let kek_file_arg = kek_file_path.to_str().expect("utf-8 kek file path");
    let file_export = run_bin(
        &[
            "export",
            "--manifest",
            manifest_arg,
            "--env",
            "prod",
            "--db",
            db_arg,
            "--kek-file",
            kek_file_arg,
            "--format",
            "json",
        ],
        &work_dir,
        &[],
        None,
    );
    assert!(
        file_export.status.success(),
        "export via --kek-file failed: {}",
        String::from_utf8_lossy(&file_export.stderr)
    );
    let file_exported: BTreeMap<String, String> =
        serde_json::from_slice(&file_export.stdout).expect("valid JSON");
    assert_eq!(
        file_exported.get("DATABASE_URL").map(String::as_str),
        Some(db_secret)
    );

    // 12. Delete secret and verify fail-closed resolution on missing mapped secret.
    let del_out = run_bin(
        &[
            "vault",
            "delete",
            "--db",
            db_arg,
            "--vault",
            "acme-prod",
            "--scope",
            "prod",
            "--name",
            "database_url",
        ],
        &work_dir,
        &[],
        None,
    );
    assert!(del_out.status.success());
    assert!(String::from_utf8_lossy(&del_out.stdout).contains("deleted"));

    let missing_secret_export = run_bin(
        &[
            "export",
            "--manifest",
            manifest_arg,
            "--env",
            "prod",
            "--db",
            db_arg,
            "--kek-file",
            kek_file_arg,
            "--format",
            "wrangler-bulk",
        ],
        &work_dir,
        &[],
        None,
    );
    assert!(!missing_secret_export.status.success());
    assert!(
        String::from_utf8_lossy(&missing_secret_export.stderr).contains("missing mapped secret")
    );

    // 13. `vault audit` returns recorded audit events for `acme-prod`.
    let audit_out = run_bin(
        &[
            "vault",
            "audit",
            "--db",
            db_arg,
            "--vault",
            "acme-prod",
            "--limit",
            "50",
        ],
        &work_dir,
        &[],
        None,
    );
    assert!(
        audit_out.status.success(),
        "vault audit failed: {}",
        String::from_utf8_lossy(&audit_out.stderr)
    );
    let audit_stdout = String::from_utf8_lossy(&audit_out.stdout);
    assert!(audit_stdout.contains("action=vault.create"));
    assert!(audit_stdout.contains("action=secret.put"));
    assert!(audit_stdout.contains("action=secret.list"));
    assert!(audit_stdout.contains("action=secret.get"));
    assert!(audit_stdout.contains("action=secret.delete"));
    assert!(!audit_stdout.contains(db_secret));
    assert!(!audit_stdout.contains(api_secret));
}

#[test]
#[allow(clippy::too_many_lines)]
fn cli_token_env_enforces_scope_allowlist_and_strips_token_from_child() {
    let dir = TempDir::new().expect("create temp dir");
    let work_dir = dir.path().join("work");
    std::fs::create_dir_all(&work_dir).expect("create work dir");

    let db_path = dir.path().join("tokens.db");
    let db_arg = db_path.to_str().expect("utf-8 db path");
    let kek_b64 = test_kek_b64(77);

    let create_out = run_bin(
        &[
            "vault",
            "create",
            "--db",
            db_arg,
            "--vault",
            "acme-prod",
            "--environment",
            "prod",
            "--kek-id",
            "kek-v1",
        ],
        &work_dir,
        &[],
        None,
    );
    assert!(create_out.status.success());

    let put_out = run_bin(
        &[
            "vault",
            "put",
            "--db",
            db_arg,
            "--vault",
            "acme-prod",
            "--scope",
            "prod",
            "--name",
            "database_url",
            "--value-stdin",
            "--kek-id",
            "kek-v1",
            "--kek-env",
            "TEST_KEK",
        ],
        &work_dir,
        &[("TEST_KEK", &kek_b64)],
        Some(b"postgres://scoped-secret-value"),
    );
    assert!(put_out.status.success());

    // Mint one token allowed for `prod` and one token restricted to `other` only.
    let (allowed_token, denied_token) = futures_lite::future::block_on(async {
        let ctx = Ctx::host();
        let db = Arc::new(
            TursoStorage::open(db_arg, ctx.clone())
                .await
                .expect("open db"),
        );
        let vault_store = SqlSecretVaultStore::new(Arc::clone(&db));
        vault_store.init_schema().await.expect("init schema");
        let policy = SqlTokenPolicyStore::new(db);
        let vault = VaultName::new("acme-prod").expect("vault name");

        let allowed = mint_token(
            vault.clone(),
            "svc-prod",
            ScopeAccess::Selected(BTreeSet::from(["prod".to_string()])),
            &TokenPolicyConfig::default(),
            &ctx,
        )
        .expect("mint allowed token");
        policy
            .create_token(&allowed.record)
            .await
            .expect("store allowed token");

        let denied = mint_token(
            vault,
            "svc-other",
            ScopeAccess::Selected(BTreeSet::from(["other".to_string()])),
            &TokenPolicyConfig::default(),
            &ctx,
        )
        .expect("mint denied token");
        policy
            .create_token(&denied.record)
            .await
            .expect("store denied token");

        (
            allowed.raw_token.expose().to_string(),
            denied.raw_token.expose().to_string(),
        )
    });

    let manifest_path = dir.path().join("secrets.yaml");
    std::fs::write(
        &manifest_path,
        "prod:\n  vault: acme-prod\n  DATABASE_URL: prod/database_url\n",
    )
    .expect("write yaml manifest");
    let manifest_arg = manifest_path.to_str().expect("utf-8 manifest path");

    // Denied token fails closed with forbidden error.
    let denied_export = run_bin(
        &[
            "export",
            "--manifest",
            manifest_arg,
            "--env",
            "prod",
            "--db",
            db_arg,
            "--kek-env",
            "TEST_KEK",
            "--token-env",
            "VAULT_TOKEN",
            "--format",
            "json",
        ],
        &work_dir,
        &[("TEST_KEK", &kek_b64), ("VAULT_TOKEN", &denied_token)],
        None,
    );
    assert!(!denied_export.status.success());
    assert!(String::from_utf8_lossy(&denied_export.stderr).contains("forbidden"));

    // Allowed token succeeds and strips both KEK and token env vars before spawning child.
    #[cfg(unix)]
    {
        let run_ok = run_bin(
            &[
                "run",
                "--manifest",
                manifest_arg,
                "--env",
                "prod",
                "--db",
                db_arg,
                "--kek-env",
                "TEST_KEK",
                "--token-env",
                "VAULT_TOKEN",
                "--",
                "/bin/sh",
                "-c",
                "test -n \"$DATABASE_URL\" && test -z \"${TEST_KEK:-}\" && test -z \"${VAULT_TOKEN:-}\" && echo \"DB=$DATABASE_URL\"",
            ],
            &work_dir,
            &[("TEST_KEK", &kek_b64), ("VAULT_TOKEN", &allowed_token)],
            None,
        );
        assert!(
            run_ok.status.success(),
            "scoped run failed: {}",
            String::from_utf8_lossy(&run_ok.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&run_ok.stdout).trim(),
            "DB=[REDACTED]"
        );
    }
}

#[test]
#[allow(clippy::too_many_lines)]
fn clap_parser_accepts_import_env_remote_url_get_copy_bulk_and_cf_access_flags() {
    let parsed = Cli::try_parse_from([
        "foundation-secrets",
        "import-env",
        "--file",
        "/tmp/.userenv",
        "--format",
        "env",
        "--vault",
        "ewe-studios-dev",
        "--scope",
        "env",
        "--environment",
        "dev",
        "--emit-manifest",
        "/tmp/secrets.toml",
        "--url",
        "https://secrets.example.com",
        "--owner-token-env",
        "OWNER_TOKEN",
        "--cf-access-client-id",
        "client-id-123",
        "--cf-access-client-secret",
        "client-secret-456",
        "--cf-access-jwt",
        "jwt-assertion-789",
    ])
    .expect("parse import-env with --url and CF Access flags");
    match parsed.command {
        CliCommand::ImportEnv(args) => {
            assert_eq!(args.file, Path::new("/tmp/.userenv"));
            assert_eq!(args.format, Some(ImportFormat::Env));
            assert_eq!(args.vault, "ewe-studios-dev");
            assert_eq!(args.scope, "env");
            assert_eq!(args.environment.as_deref(), Some("dev"));
            assert_eq!(
                args.emit_manifest.as_deref(),
                Some(Path::new("/tmp/secrets.toml"))
            );
            assert_eq!(args.url.as_deref(), Some("https://secrets.example.com"));
            assert!(args.db.is_none());
            assert_eq!(
                args.remote_auth.owner_token_env.as_deref(),
                Some("OWNER_TOKEN")
            );
            assert_eq!(
                args.remote_auth.cf_access.cf_access_client_id.as_deref(),
                Some("client-id-123")
            );
            assert_eq!(
                args.remote_auth
                    .cf_access
                    .cf_access_client_secret
                    .as_deref(),
                Some("client-secret-456")
            );
            assert_eq!(
                args.remote_auth.cf_access.cf_access_jwt.as_deref(),
                Some("jwt-assertion-789")
            );
        }
        other => panic!("unexpected command: {other:?}"),
    }

    let parsed = Cli::try_parse_from([
        "foundation-secrets",
        "vault",
        "create",
        "--url",
        "https://secrets.example.com",
        "--owner-token-env",
        "OWNER_TOKEN",
        "--vault",
        "ewe-studios-prod",
        "--environment",
        "prod",
    ])
    .expect("parse remote vault create");
    assert!(matches!(
        parsed.command,
        CliCommand::Vault(v) if matches!(v.command, VaultCommand::Create(_))
    ));

    let parsed = Cli::try_parse_from([
        "foundation-secrets",
        "vault",
        "get",
        "--url",
        "https://secrets.example.com",
        "--token",
        "scoped-token",
        "--vault",
        "ewe-studios-prod",
        "--scope",
        "prod",
        "--name",
        "DATABASE_URL",
        "--json",
    ])
    .expect("parse remote vault get");
    match parsed.command {
        CliCommand::Vault(v) => match v.command {
            VaultCommand::Get(get) => {
                assert_eq!(get.vault, "ewe-studios-prod");
                assert_eq!(get.scope, "prod");
                assert_eq!(get.name, "DATABASE_URL");
                assert!(get.json);
                assert_eq!(get.remote_auth.token.as_deref(), Some("scoped-token"));
            }
            other => panic!("unexpected vault subcommand: {other:?}"),
        },
        other => panic!("unexpected command: {other:?}"),
    }

    let parsed = Cli::try_parse_from([
        "foundation-secrets",
        "vault",
        "copy",
        "--url",
        "https://secrets.example.com",
        "--owner-token-env",
        "OWNER_TOKEN",
        "--from-vault",
        "shared-templates",
        "--to-vault",
        "ewe-studios-prod",
        "--from-scope",
        "shared",
        "--to-scope",
        "prod",
        "--name",
        "API_KEY",
        "--name",
        "SENTRY_DSN",
        "--overwrite",
    ])
    .expect("parse remote vault copy");
    match parsed.command {
        CliCommand::Vault(v) => match v.command {
            VaultCommand::Copy(copy) => {
                assert_eq!(copy.from_vault, "shared-templates");
                assert_eq!(copy.to_vault, "ewe-studios-prod");
                assert_eq!(copy.selection.names, vec!["API_KEY", "SENTRY_DSN"]);
                assert!(!copy.selection.all_in_scope);
                assert!(copy.overwrite);
            }
            other => panic!("unexpected vault subcommand: {other:?}"),
        },
        other => panic!("unexpected command: {other:?}"),
    }

    let parsed = Cli::try_parse_from([
        "foundation-secrets",
        "export",
        "--manifest",
        "secrets.toml",
        "--env",
        "prod",
        "--url",
        "https://secrets.example.com",
        "--owner-token-env",
        "OWNER_TOKEN",
        "--format",
        "wrangler-bulk",
    ])
    .expect("parse remote export");
    assert!(matches!(parsed.command, CliCommand::Export(_)));

    let parsed = Cli::try_parse_from([
        "foundation-secrets",
        "run",
        "--manifest",
        "secrets.toml",
        "--env",
        "prod",
        "--url",
        "https://secrets.example.com",
        "--owner-token-env",
        "OWNER_TOKEN",
        "--",
        "true",
    ])
    .expect("parse remote run");
    assert!(matches!(parsed.command, CliCommand::Run(_)));

    // Conflicting --db and --url must fail parsing.
    assert!(Cli::try_parse_from([
        "foundation-secrets",
        "import-env",
        "--file",
        ".userenv",
        "--vault",
        "ewe-studios-dev",
        "--db",
        "vault.db",
        "--url",
        "https://secrets.example.com",
    ])
    .is_err());

    // vault copy requires either --name or --all-in-scope, never both.
    assert!(Cli::try_parse_from([
        "foundation-secrets",
        "vault",
        "copy",
        "--db",
        "vault.db",
        "--from-vault",
        "src",
        "--to-vault",
        "dst",
    ])
    .is_err());
    assert!(Cli::try_parse_from([
        "foundation-secrets",
        "vault",
        "copy",
        "--db",
        "vault.db",
        "--from-vault",
        "src",
        "--to-vault",
        "dst",
        "--name",
        "API_KEY",
        "--all-in-scope",
    ])
    .is_err());
}

#[test]
#[allow(clippy::too_many_lines)]
fn import_env_is_read_only_emits_secret_free_manifest_and_runs_with_redaction() {
    let dir = TempDir::new().expect("create temp dir");
    let work_dir = dir.path().join("work");
    std::fs::create_dir_all(&work_dir).expect("create work dir");

    let db_path = dir.path().join("import.db");
    let db_arg = db_path.to_str().expect("utf-8 db path");
    let kek_b64 = test_kek_b64(91);

    let create_out = run_bin(
        &[
            "vault",
            "create",
            "--db",
            db_arg,
            "--vault",
            "ewe-studios-dev",
            "--environment",
            "dev",
            "--kek-id",
            "kek-dev-v1",
        ],
        &work_dir,
        &[],
        None,
    );
    assert!(
        create_out.status.success(),
        "vault create failed: {}",
        String::from_utf8_lossy(&create_out.stderr)
    );

    let secret_db = "postgres://dev_user:P@ss#Word=9911@localhost:5432/ewe";
    let secret_api = "sk_dev_quoted_value_44556677";
    let secret_single = "single_quoted_literal_$HOME_value";
    let fixture_content = format!(
        "# Local developer environment fixture\n\
         \n\
         DATABASE_URL={secret_db}\n\
         export API_KEY=\"{secret_api}\"\n\
         export SINGLE_VAL='{secret_single}'\n"
    );
    let userenv_path = dir.path().join(".userenv");
    std::fs::write(&userenv_path, &fixture_content).expect("write .userenv fixture");
    let userenv_arg = userenv_path.to_str().expect("utf-8 userenv path");

    let emitted_manifest_path = dir.path().join("emitted_secrets.toml");
    let emitted_manifest_arg = emitted_manifest_path
        .to_str()
        .expect("utf-8 emitted manifest path");

    let import_out = run_bin(
        &[
            "import-env",
            "--file",
            userenv_arg,
            "--vault",
            "ewe-studios-dev",
            "--scope",
            "env",
            "--environment",
            "dev",
            "--emit-manifest",
            emitted_manifest_arg,
            "--tag",
            "imported",
            "--db",
            db_arg,
            "--kek-env",
            "TEST_IMPORT_KEK",
        ],
        &work_dir,
        &[("TEST_IMPORT_KEK", &kek_b64)],
        None,
    );
    assert!(
        import_out.status.success(),
        "import-env failed: {}",
        String::from_utf8_lossy(&import_out.stderr)
    );

    // Source `.userenv` must remain completely untouched byte-for-byte.
    let after_fixture = std::fs::read_to_string(&userenv_path).expect("re-read .userenv");
    assert_eq!(after_fixture, fixture_content);

    // Output must list count and key names only — NEVER secret plaintext!
    let import_stdout = String::from_utf8_lossy(&import_out.stdout);
    let import_stderr = String::from_utf8_lossy(&import_out.stderr);
    assert!(import_stdout.contains("imported 3 secrets into ewe-studios-dev/env"));
    assert!(import_stdout.contains("API_KEY"));
    assert!(import_stdout.contains("DATABASE_URL"));
    assert!(import_stdout.contains("SINGLE_VAL"));
    for secret in [secret_db, secret_api, secret_single] {
        assert!(!import_stdout.contains(secret));
        assert!(!import_stderr.contains(secret));
    }

    // Emitted manifest must be secret-free and parseable.
    let manifest_text =
        std::fs::read_to_string(&emitted_manifest_path).expect("read emitted secrets.toml");
    assert!(manifest_text.contains("vault = \"ewe-studios-dev\""));
    assert!(manifest_text.contains("DATABASE_URL = \"env/DATABASE_URL\""));
    assert!(manifest_text.contains("API_KEY = \"env/API_KEY\""));
    for secret in [secret_db, secret_api, secret_single] {
        assert!(!manifest_text.contains(secret));
    }

    // Run child process using the emitted manifest and verify exact injection + redaction.
    #[cfg(unix)]
    {
        let script = format!(
            "test \"$DATABASE_URL\" = '{secret_db}' && \
             test \"$API_KEY\" = '{secret_api}' && \
             test \"$SINGLE_VAL\" = '{secret_single}' && \
             echo \"OUT=$DATABASE_URL|$API_KEY\" && \
             echo \"ERR=$SINGLE_VAL\" >&2"
        );
        let run_out = run_bin(
            &[
                "run",
                "--manifest",
                emitted_manifest_arg,
                "--env",
                "dev",
                "--db",
                db_arg,
                "--kek-env",
                "TEST_IMPORT_KEK",
                "--",
                "/bin/sh",
                "-c",
                &script,
            ],
            &work_dir,
            &[("TEST_IMPORT_KEK", &kek_b64)],
            None,
        );
        assert!(
            run_out.status.success(),
            "run with emitted manifest failed: stdout={} stderr={}",
            String::from_utf8_lossy(&run_out.stdout),
            String::from_utf8_lossy(&run_out.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&run_out.stdout).trim(),
            "OUT=[REDACTED]|[REDACTED]"
        );
        assert_eq!(
            String::from_utf8_lossy(&run_out.stderr).trim(),
            "ERR=[REDACTED]"
        );
    }
}

#[test]
#[allow(clippy::too_many_lines)]
fn vault_get_copy_and_bulk_put_preserve_isolation_locally() {
    let dir = TempDir::new().expect("create temp dir");
    let work_dir = dir.path().join("work");
    std::fs::create_dir_all(&work_dir).expect("create work dir");

    let db_path = dir.path().join("copy.db");
    let db_arg = db_path.to_str().expect("utf-8 db path");
    let kek_b64 = test_kek_b64(55);

    for (vault, env_lock, kek_id) in [
        ("shared-templates", "shared", "kek-v1"),
        ("ewe-studios-prod", "prod", "kek-v1"),
    ] {
        let out = run_bin(
            &[
                "vault",
                "create",
                "--db",
                db_arg,
                "--vault",
                vault,
                "--environment",
                env_lock,
                "--kek-id",
                kek_id,
            ],
            &work_dir,
            &[],
            None,
        );
        assert!(out.status.success());
    }

    let bulk_json_path = dir.path().join("templates.json");
    let bulk_json = serde_json::json!({
        "API_KEY": "sk_template_alpha_112233",
        "SENTRY_DSN": "https://sentry.internal/42",
        "TEMPLATE_ONLY": "do-not-copy-this-secret"
    })
    .to_string();
    std::fs::write(&bulk_json_path, &bulk_json).expect("write bulk json");
    let bulk_json_arg = bulk_json_path.to_str().expect("utf-8 json path");

    // 1. Bulk upload JSON file into shared-templates/shared.
    let bulk_out = run_bin(
        &[
            "vault",
            "bulk-put",
            "--db",
            db_arg,
            "--vault",
            "shared-templates",
            "--scope",
            "shared",
            "--file",
            bulk_json_arg,
            "--tag",
            "template",
            "--kek-env",
            "TEST_COPY_KEK",
        ],
        &work_dir,
        &[("TEST_COPY_KEK", &kek_b64)],
        None,
    );
    assert!(
        bulk_out.status.success(),
        "bulk-put failed: {}",
        String::from_utf8_lossy(&bulk_out.stderr)
    );
    let bulk_stdout = String::from_utf8_lossy(&bulk_out.stdout);
    assert!(bulk_stdout.contains("stored 3 secrets in shared-templates/shared"));
    assert!(!bulk_stdout.contains("sk_template_alpha_112233"));
    assert_eq!(
        std::fs::read_to_string(&bulk_json_path).expect("re-read bulk json"),
        bulk_json
    );

    // 2. `vault get` returns ONLY the single requested secret (plain and --json).
    let get_plain = run_bin(
        &[
            "vault",
            "get",
            "--db",
            db_arg,
            "--vault",
            "shared-templates",
            "--scope",
            "shared",
            "--name",
            "API_KEY",
            "--kek-env",
            "TEST_COPY_KEK",
        ],
        &work_dir,
        &[("TEST_COPY_KEK", &kek_b64)],
        None,
    );
    assert!(get_plain.status.success());
    let plain_stdout = String::from_utf8_lossy(&get_plain.stdout);
    assert_eq!(plain_stdout.trim(), "sk_template_alpha_112233");
    assert!(!plain_stdout.contains("TEMPLATE_ONLY"));
    assert!(!plain_stdout.contains("sentry.internal"));

    let get_json = run_bin(
        &[
            "vault",
            "get",
            "--db",
            db_arg,
            "--vault",
            "shared-templates",
            "--scope",
            "shared",
            "--name",
            "SENTRY_DSN",
            "--json",
            "--kek-env",
            "TEST_COPY_KEK",
        ],
        &work_dir,
        &[("TEST_COPY_KEK", &kek_b64)],
        None,
    );
    assert!(get_json.status.success());
    let parsed_get: serde_json::Value =
        serde_json::from_slice(&get_json.stdout).expect("valid vault get json");
    assert_eq!(parsed_get["vault"], "shared-templates");
    assert_eq!(parsed_get["scope"], "shared");
    assert_eq!(parsed_get["name"], "SENTRY_DSN");
    assert_eq!(parsed_get["value"], "https://sentry.internal/42");

    // 3. Copy ONLY selected keys (`API_KEY`, `SENTRY_DSN`) into `ewe-studios-prod/prod`.
    let copy_out = run_bin(
        &[
            "vault",
            "copy",
            "--db",
            db_arg,
            "--from-vault",
            "shared-templates",
            "--to-vault",
            "ewe-studios-prod",
            "--from-scope",
            "shared",
            "--to-scope",
            "prod",
            "--name",
            "API_KEY",
            "--name",
            "SENTRY_DSN",
            "--kek-env",
            "TEST_COPY_KEK",
        ],
        &work_dir,
        &[("TEST_COPY_KEK", &kek_b64)],
        None,
    );
    assert!(
        copy_out.status.success(),
        "vault copy failed: {}",
        String::from_utf8_lossy(&copy_out.stderr)
    );
    let copy_stdout = String::from_utf8_lossy(&copy_out.stdout);
    assert!(copy_stdout.contains("copied 2 secrets"));
    assert!(!copy_stdout.contains("sk_template_alpha_112233"));

    // Destination has copied keys with matching values, and does NOT have TEMPLATE_ONLY.
    let dst_get = run_bin(
        &[
            "vault",
            "get",
            "--db",
            db_arg,
            "--vault",
            "ewe-studios-prod",
            "--scope",
            "prod",
            "--name",
            "API_KEY",
            "--kek-env",
            "TEST_COPY_KEK",
        ],
        &work_dir,
        &[("TEST_COPY_KEK", &kek_b64)],
        None,
    );
    assert!(dst_get.status.success());
    assert_eq!(
        String::from_utf8_lossy(&dst_get.stdout).trim(),
        "sk_template_alpha_112233"
    );

    let dst_missing = run_bin(
        &[
            "vault",
            "get",
            "--db",
            db_arg,
            "--vault",
            "ewe-studios-prod",
            "--scope",
            "prod",
            "--name",
            "TEMPLATE_ONLY",
            "--kek-env",
            "TEST_COPY_KEK",
        ],
        &work_dir,
        &[("TEST_COPY_KEK", &kek_b64)],
        None,
    );
    assert!(!dst_missing.status.success());

    // Source vault remains completely untouched.
    let src_still_there = run_bin(
        &[
            "vault",
            "get",
            "--db",
            db_arg,
            "--vault",
            "shared-templates",
            "--scope",
            "shared",
            "--name",
            "TEMPLATE_ONLY",
            "--kek-env",
            "TEST_COPY_KEK",
        ],
        &work_dir,
        &[("TEST_COPY_KEK", &kek_b64)],
        None,
    );
    assert!(src_still_there.status.success());
    assert_eq!(
        String::from_utf8_lossy(&src_still_there.stdout).trim(),
        "do-not-copy-this-secret"
    );

    // Repeating copy without --overwrite fails closed; repeating with --overwrite succeeds.
    let copy_conflict = run_bin(
        &[
            "vault",
            "copy",
            "--db",
            db_arg,
            "--from-vault",
            "shared-templates",
            "--to-vault",
            "ewe-studios-prod",
            "--from-scope",
            "shared",
            "--to-scope",
            "prod",
            "--name",
            "API_KEY",
            "--kek-env",
            "TEST_COPY_KEK",
        ],
        &work_dir,
        &[("TEST_COPY_KEK", &kek_b64)],
        None,
    );
    assert!(!copy_conflict.status.success());
    assert!(String::from_utf8_lossy(&copy_conflict.stderr).contains("already exists"));

    let copy_overwrite = run_bin(
        &[
            "vault",
            "copy",
            "--db",
            db_arg,
            "--from-vault",
            "shared-templates",
            "--to-vault",
            "ewe-studios-prod",
            "--from-scope",
            "shared",
            "--to-scope",
            "prod",
            "--all-in-scope",
            "--overwrite",
            "--kek-env",
            "TEST_COPY_KEK",
        ],
        &work_dir,
        &[("TEST_COPY_KEK", &kek_b64)],
        None,
    );
    assert!(copy_overwrite.status.success());
    assert!(String::from_utf8_lossy(&copy_overwrite.stdout).contains("copied 3 secrets"));
}

#[derive(Debug, Clone)]
struct RecordedHttpRequest {
    method: String,
    path: String,
    headers: BTreeMap<String, String>,
}

struct LoopbackSecretsServer {
    base_url: String,
    recorded: Arc<std::sync::Mutex<Vec<RecordedHttpRequest>>>,
    shutdown: Arc<std::sync::atomic::AtomicBool>,
    handle: std::thread::JoinHandle<()>,
}

#[allow(clippy::too_many_lines)]
fn spawn_loopback_secrets_server(owner_token: &str) -> LoopbackSecretsServer {
    use std::io::{BufRead as _, BufReader, Read as _};
    use std::net::TcpListener;
    use std::sync::atomic::{AtomicBool, Ordering};

    let ctx = Ctx::host();
    let env_bundle = (*ctx.require_env().expect("host env")).clone();
    let store = Arc::new(MemorySecretVaultStore::new());
    let audit = Arc::new(MemoryAuditStream::new(AuditStreamConfig::default()));
    let policy = Arc::new(MemoryTokenPolicyStore::new());
    let manager = SecretVaultManager::new(store, audit, ctx.clone());

    for (vault_raw, kek_id, byte) in [
        ("shared-templates", "kek-shared-v1", 11u8),
        ("ewe-studios-prod", "kek-prod-v1", 22u8),
    ] {
        let sealer: Arc<dyn KeySealer> =
            Arc::new(KekSealer::new(kek_id, [byte; 32], env_bundle.clone()));
        manager
            .register_vault_sealer(
                VaultName::new(vault_raw).expect("vault"),
                sealer,
                Vec::new(),
            )
            .expect("register sealer");
    }

    let handler = Arc::new(SecretsServiceHandler::new(
        Arc::new(manager),
        policy,
        &SecretValue::new(owner_token),
        TokenPolicyConfig::default(),
        AuditStreamConfig::default(),
    ));

    let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback server");
    let addr = listener.local_addr().expect("local addr");
    listener.set_nonblocking(true).expect("set nonblocking");

    let recorded = Arc::new(std::sync::Mutex::new(Vec::<RecordedHttpRequest>::new()));
    let shutdown = Arc::new(AtomicBool::new(false));
    let recorded_clone = Arc::clone(&recorded);
    let shutdown_clone = Arc::clone(&shutdown);

    let thread = std::thread::spawn(move || {
        while !shutdown_clone.load(Ordering::Acquire) {
            let Ok((stream, _)) = listener.accept() else {
                std::thread::sleep(std::time::Duration::from_millis(5));
                continue;
            };
            let _ = stream.set_nonblocking(false);
            let mut reader = BufReader::new(stream.try_clone().expect("clone stream"));
            let mut request_line = String::new();
            if reader.read_line(&mut request_line).is_err() || request_line.trim().is_empty() {
                continue;
            }
            let mut parts = request_line.split_whitespace();
            let method = parts.next().unwrap_or("GET").to_string();
            let path = parts.next().unwrap_or("/").to_string();

            let mut headers = BTreeMap::new();
            let mut content_length = 0usize;
            loop {
                let mut line = String::new();
                if reader.read_line(&mut line).is_err() {
                    break;
                }
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    break;
                }
                if let Some((k, v)) = trimmed.split_once(':') {
                    let key_lower = k.trim().to_ascii_lowercase();
                    let val = v.trim().to_string();
                    if key_lower == "content-length" {
                        content_length = val.parse::<usize>().unwrap_or(0);
                    }
                    headers.insert(key_lower, val);
                }
            }

            let mut body = vec![0u8; content_length];
            if content_length > 0 {
                let _ = reader.read_exact(&mut body);
            }

            recorded_clone
                .lock()
                .expect("record lock")
                .push(RecordedHttpRequest {
                    method: method.clone(),
                    path: path.clone(),
                    headers: headers.clone(),
                });

            let auth = headers.get("authorization").map(String::as_str);

            // Handle `/internal/vaults/:vault/secrets/bulk` cleanly in addition to standard routes.
            let resp = futures_lite::future::block_on(async {
                let segments: Vec<&str> = path
                    .split_once('?')
                    .map_or(path.as_str(), |(p, _)| p)
                    .trim_matches('/')
                    .split('/')
                    .filter(|s| !s.is_empty())
                    .collect();
                if let ("POST", ["internal", "vaults", vault_raw, "secrets", "bulk"]) =
                    (method.as_str(), segments.as_slice())
                {
                    let payload: serde_json::Value =
                        serde_json::from_slice(&body).unwrap_or_else(|_| serde_json::json!({}));
                    let scope = payload["scope"].as_str().unwrap_or("env");
                    let tags = payload["tags"].clone();
                    let mut stored = Vec::new();
                    if let Some(map) = payload["secrets"].as_object() {
                        for (k, v) in map {
                            let put_path =
                                format!("/internal/vaults/{vault_raw}/secrets/{scope}/{k}");
                            let put_body =
                                serde_json::json!({ "value": v, "tags": tags }).to_string();
                            let r = handler
                                .dispatch("PUT", &put_path, auth, put_body.as_bytes(), &ctx)
                                .await;
                            if r.status != 200 {
                                return r;
                            }
                            stored.push(r.body["meta"].clone());
                        }
                    }
                    return foundation_secrets::ServiceResponse::new(
                        200,
                        serde_json::json!({ "vault": vault_raw, "count": stored.len(), "stored": stored }),
                    );
                }
                handler.dispatch(&method, &path, auth, &body, &ctx).await
            });

            let resp_body = serde_json::to_string(&resp.body).unwrap_or_else(|_| "{}".to_string());
            let mut writer = stream;
            let raw = format!(
                "HTTP/1.1 {} OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                resp.status,
                resp_body.len(),
                resp_body
            );
            let _ = writer.write_all(raw.as_bytes());
            let _ = writer.flush();
        }
    });

    LoopbackSecretsServer {
        base_url: format!("http://{addr}"),
        recorded,
        shutdown,
        handle: thread,
    }
}

#[test]
#[allow(clippy::too_many_lines)]
fn remote_http_cli_supports_vault_crud_bulk_copy_resolve_and_cf_access_headers() {
    use std::sync::atomic::Ordering;

    let owner_token = "loopback-owner-secret-token";
    let cf_client_id = "cf-service-client-id-123.access";
    let cf_client_secret = "cf-service-client-secret-999-never-log";
    let cf_jwt = "eyJhbGciOiJSUzI1NiJ9.cf-access-jwt-never-log.sig";

    let LoopbackSecretsServer {
        base_url,
        recorded,
        shutdown,
        handle,
    } = spawn_loopback_secrets_server(owner_token);
    let dir = TempDir::new().expect("create temp dir");
    let work_dir = dir.path().join("work");
    std::fs::create_dir_all(&work_dir).expect("create work dir");

    let common_envs = [
        ("REMOTE_OWNER_TOKEN", owner_token),
        ("CF_ACCESS_CLIENT_ID", cf_client_id),
        ("CF_ACCESS_CLIENT_SECRET", cf_client_secret),
        ("CF_ACCESS_JWT", cf_jwt),
    ];

    // 1. Create two remote vaults over HTTP with Cloudflare Access headers from env.
    for (vault, env_lock, kek_id) in [
        ("shared-templates", "shared", "kek-shared-v1"),
        ("ewe-studios-prod", "prod", "kek-prod-v1"),
    ] {
        let out = run_bin(
            &[
                "vault",
                "create",
                "--url",
                &base_url,
                "--owner-token-env",
                "REMOTE_OWNER_TOKEN",
                "--vault",
                vault,
                "--environment",
                env_lock,
                "--kek-id",
                kek_id,
            ],
            &work_dir,
            &common_envs,
            None,
        );
        assert!(
            out.status.success(),
            "remote vault create failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(!String::from_utf8_lossy(&out.stdout).contains(cf_client_secret));
        assert!(!String::from_utf8_lossy(&out.stdout).contains(cf_jwt));
    }

    // 2. Bulk upload `.userenv` read-only over HTTP (`import-env --url`).
    let userenv_path = dir.path().join("remote.userenv");
    let userenv_text =
        "API_KEY=remote_api_secret_7788\nexport DB_URL=\"postgres://remote.internal/prod\"\n";
    std::fs::write(&userenv_path, userenv_text).expect("write remote.userenv");
    let userenv_arg = userenv_path.to_str().expect("utf-8 path");

    let import_out = run_bin(
        &[
            "import-env",
            "--file",
            userenv_arg,
            "--vault",
            "shared-templates",
            "--scope",
            "shared",
            "--url",
            &base_url,
            "--owner-token-env",
            "REMOTE_OWNER_TOKEN",
        ],
        &work_dir,
        &common_envs,
        None,
    );
    assert!(
        import_out.status.success(),
        "remote import-env failed: {}",
        String::from_utf8_lossy(&import_out.stderr)
    );
    let import_stdout = String::from_utf8_lossy(&import_out.stdout);
    assert!(import_stdout.contains("imported 2 secrets into shared-templates/shared"));
    assert!(!import_stdout.contains("remote_api_secret_7788"));
    assert!(!import_stdout.contains("postgres://remote.internal/prod"));
    assert_eq!(
        std::fs::read_to_string(&userenv_path).expect("re-read remote.userenv"),
        userenv_text
    );

    // 3. Copy selected key over HTTP from `shared-templates/shared` to `ewe-studios-prod/prod`.
    let copy_out = run_bin(
        &[
            "vault",
            "copy",
            "--url",
            &base_url,
            "--owner-token-env",
            "REMOTE_OWNER_TOKEN",
            "--from-vault",
            "shared-templates",
            "--to-vault",
            "ewe-studios-prod",
            "--from-scope",
            "shared",
            "--to-scope",
            "prod",
            "--name",
            "API_KEY",
            "--name",
            "DB_URL",
        ],
        &work_dir,
        &common_envs,
        None,
    );
    assert!(
        copy_out.status.success(),
        "remote vault copy failed: {}",
        String::from_utf8_lossy(&copy_out.stderr)
    );
    assert!(!String::from_utf8_lossy(&copy_out.stdout).contains("remote_api_secret_7788"));

    // 4. `vault get` over HTTP returns exact secret value.
    let get_out = run_bin(
        &[
            "vault",
            "get",
            "--url",
            &base_url,
            "--owner-token-env",
            "REMOTE_OWNER_TOKEN",
            "--vault",
            "ewe-studios-prod",
            "--scope",
            "prod",
            "--name",
            "API_KEY",
        ],
        &work_dir,
        &common_envs,
        None,
    );
    assert!(get_out.status.success());
    assert_eq!(
        String::from_utf8_lossy(&get_out.stdout).trim(),
        "remote_api_secret_7788"
    );

    // 5. `export` and `run` over HTTP resolve manifest, redact child output, and strip CF Access / token envs.
    let manifest_path = dir.path().join("remote_secrets.toml");
    std::fs::write(
        &manifest_path,
        "[prod]\nvault = \"ewe-studios-prod\"\nAPI_KEY = \"prod/API_KEY\"\nDB_URL = \"prod/DB_URL\"\n",
    )
    .expect("write remote manifest");
    let manifest_arg = manifest_path.to_str().expect("utf-8 manifest path");

    let export_out = run_bin(
        &[
            "export",
            "--manifest",
            manifest_arg,
            "--env",
            "prod",
            "--url",
            &base_url,
            "--owner-token-env",
            "REMOTE_OWNER_TOKEN",
            "--format",
            "json",
        ],
        &work_dir,
        &common_envs,
        None,
    );
    assert!(
        export_out.status.success(),
        "remote export failed: {}",
        String::from_utf8_lossy(&export_out.stderr)
    );
    let exported: BTreeMap<String, String> =
        serde_json::from_slice(&export_out.stdout).expect("valid export json");
    assert_eq!(
        exported.get("API_KEY").map(String::as_str),
        Some("remote_api_secret_7788")
    );
    assert_eq!(
        exported.get("DB_URL").map(String::as_str),
        Some("postgres://remote.internal/prod")
    );

    #[cfg(unix)]
    {
        let run_out = run_bin(
            &[
                "run",
                "--manifest",
                manifest_arg,
                "--env",
                "prod",
                "--url",
                &base_url,
                "--owner-token-env",
                "REMOTE_OWNER_TOKEN",
                "--",
                "/bin/sh",
                "-c",
                "test \"$API_KEY\" = 'remote_api_secret_7788' && \
                 test -z \"${REMOTE_OWNER_TOKEN:-}\" && \
                 test -z \"${CF_ACCESS_CLIENT_SECRET:-}\" && \
                 test -z \"${CF_ACCESS_JWT:-}\" && \
                 echo \"VAL=$API_KEY\"",
            ],
            &work_dir,
            &common_envs,
            None,
        );
        assert!(
            run_out.status.success(),
            "remote run failed: stdout={} stderr={}",
            String::from_utf8_lossy(&run_out.stdout),
            String::from_utf8_lossy(&run_out.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&run_out.stdout).trim(),
            "VAL=[REDACTED]"
        );
    }

    // 6. `vault audit` over HTTP returns recorded audit events without leaking secrets.
    let audit_out = run_bin(
        &[
            "vault",
            "audit",
            "--url",
            &base_url,
            "--owner-token-env",
            "REMOTE_OWNER_TOKEN",
            "--vault",
            "ewe-studios-prod",
            "--limit",
            "50",
        ],
        &work_dir,
        &common_envs,
        None,
    );
    assert!(audit_out.status.success());
    let audit_stdout = String::from_utf8_lossy(&audit_out.stdout);
    assert!(audit_stdout.contains("action=secret.resolve"));
    assert!(!audit_stdout.contains("remote_api_secret_7788"));
    assert!(!audit_stdout.contains(cf_client_secret));
    assert!(!audit_stdout.contains(cf_jwt));

    // Verify every recorded HTTP request carried the three Cloudflare Access headers.
    let reqs = recorded.lock().expect("recorded lock").clone();
    assert!(!reqs.is_empty());
    for req in &reqs {
        assert_eq!(
            req.headers.get("cf-access-client-id").map(String::as_str),
            Some(cf_client_id),
            "missing CF-Access-Client-Id on {} {}",
            req.method,
            req.path
        );
        assert_eq!(
            req.headers
                .get("cf-access-client-secret")
                .map(String::as_str),
            Some(cf_client_secret),
            "missing CF-Access-Client-Secret on {} {}",
            req.method,
            req.path
        );
        assert_eq!(
            req.headers
                .get("cf-access-jwt-assertion")
                .map(String::as_str),
            Some(cf_jwt),
            "missing Cf-Access-Jwt-Assertion on {} {}",
            req.method,
            req.path
        );
    }

    shutdown.store(true, Ordering::Release);
    handle.join().expect("join loopback server");
}

#[test]
#[allow(clippy::too_many_lines)]
fn import_env_shared_vault_emits_valid_toml_and_yaml_manifests_without_environment() {
    let dir = TempDir::new().expect("create temp dir");
    let work_dir = dir.path().join("work");
    std::fs::create_dir_all(&work_dir).expect("create work dir");

    let db_path = dir.path().join("shared_import.db");
    let db_arg = db_path.to_str().expect("utf-8 db path");
    let kek_b64 = test_kek_b64(73);

    let create_out = run_bin(
        &[
            "vault",
            "create",
            "--db",
            db_arg,
            "--vault",
            "smoke-shared",
            "--environment",
            "shared",
            "--kek-id",
            "kek-shared-v1",
        ],
        &work_dir,
        &[],
        None,
    );
    assert!(
        create_out.status.success(),
        "vault create failed: {}",
        String::from_utf8_lossy(&create_out.stderr)
    );

    let secret_db = "postgres://shared_user:Sh@redP@ss123@db.internal:5432/shared";
    let secret_api = "sk_shared_secret_99887766";
    let env_path = dir.path().join("shared.env");
    let env_content = format!("DATABASE_URL={secret_db}\nAPI_KEY={secret_api}\n");
    std::fs::write(&env_path, &env_content).expect("write shared.env");
    let env_arg = env_path.to_str().expect("utf-8 env path");

    let toml_path = dir.path().join("secrets.toml");
    let toml_arg = toml_path.to_str().expect("utf-8 toml path");
    let yaml_path = dir.path().join("secrets.yaml");
    let yaml_arg = yaml_path.to_str().expect("utf-8 yaml path");

    for (manifest_arg, fmt) in [
        (toml_arg, ManifestFormat::Toml),
        (yaml_arg, ManifestFormat::Yaml),
    ] {
        let import_out = run_bin(
            &[
                "import-env",
                "--file",
                env_arg,
                "--vault",
                "smoke-shared",
                "--scope",
                "shared",
                "--emit-manifest",
                manifest_arg,
                "--db",
                db_arg,
                "--kek-env",
                "TEST_SHARED_KEK",
            ],
            &work_dir,
            &[("TEST_SHARED_KEK", &kek_b64)],
            None,
        );
        assert!(
            import_out.status.success(),
            "import-env ({fmt:?}) failed: {}",
            String::from_utf8_lossy(&import_out.stderr)
        );
        let import_stdout = String::from_utf8_lossy(&import_out.stdout);
        assert!(!import_stdout.contains(secret_db));
        assert!(!import_stdout.contains(secret_api));

        let manifest_text = std::fs::read_to_string(manifest_arg).expect("read emitted manifest");
        assert!(!manifest_text.contains(secret_db));
        assert!(!manifest_text.contains(secret_api));

        match fmt {
            ManifestFormat::Toml => {
                assert!(manifest_text.contains("vault = \"smoke-shared\""));
                assert!(manifest_text.contains("[shared]"));
                assert!(manifest_text.contains("API_KEY = \"shared/API_KEY\""));
                assert!(manifest_text.contains("DATABASE_URL = \"shared/DATABASE_URL\""));
            }
            ManifestFormat::Yaml => {
                assert!(manifest_text.contains("vault: \"smoke-shared\""));
                assert!(manifest_text.contains("shared:"));
                assert!(manifest_text.contains("  API_KEY: \"shared/API_KEY\""));
                assert!(manifest_text.contains("  DATABASE_URL: \"shared/DATABASE_URL\""));
            }
        }

        let parsed = SecretManifest::parse_str(&manifest_text, fmt)
            .expect("emitted shared manifest must parse");
        assert_eq!(
            parsed.default_vault.as_ref().map(VaultName::as_str),
            Some("smoke-shared")
        );
        assert_eq!(parsed.shared.len(), 2);
        assert!(parsed.environments.is_empty());

        let plan = parsed
            .resolve_for_env("shared")
            .expect("shared manifest must resolve");
        assert_eq!(plan.vault.as_str(), "smoke-shared");
        assert_eq!(plan.env_name, "shared");

        let check_out = run_bin(
            &[
                "manifest",
                "check",
                "--manifest",
                manifest_arg,
                "--env",
                "shared",
            ],
            &work_dir,
            &[],
            None,
        );
        assert!(
            check_out.status.success(),
            "manifest check ({fmt:?}) failed: {}",
            String::from_utf8_lossy(&check_out.stderr)
        );
        let check_stdout = String::from_utf8_lossy(&check_out.stdout);
        assert!(check_stdout.contains("vault: smoke-shared"));
        assert!(check_stdout.contains("environment: shared"));
        assert!(check_stdout.contains("API_KEY -> shared/API_KEY"));
        assert!(check_stdout.contains("DATABASE_URL -> shared/DATABASE_URL"));
        assert!(!check_stdout.contains(secret_db));
        assert!(!check_stdout.contains(secret_api));
    }
}
