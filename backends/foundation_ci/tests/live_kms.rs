//! Exercise provider selection without a cloud command or a live Cargo test.

#![cfg(unix)]

use std::{fs, os::unix::fs::PermissionsExt, process::Command};

struct Fixture(tempfile::TempDir);

impl Fixture {
    fn new() -> Self {
        let dir = tempfile::tempdir().expect("task test directory");
        let cargo = dir.path().join("cargo");
        fs::write(
            &cargo,
            r#"#!/bin/sh
case "$*" in
  *'testing kms-aws'*) provider=aws; name=aws_live::aws_live_seals_opens_refuses_a_wrong_key_and_cleans_up ;;
  *'testing kms-gcp'*) provider=gcp; name=gcp_live::gcp_live_seals_opens_refuses_a_wrong_key_and_cleans_up ;;
  *) exit 11 ;;
esac
case "$*" in
  *"retry_${provider}_live_cleanup"*) name="${provider}_live::retry_${provider}_live_cleanup"; recovery=yes ;;
esac
case "$*" in
  *"$name"*"--exact"*) ;;
  *) exit 12 ;;
esac
case "$*" in
  *--list*)
    printf 'list %s %s\n' "$provider" "${EWE_KMS_RUN_LIVE:-off}" >> calls
    if [ "${NO_TEST:-}" = "$provider" ]; then
      printf '0 tests, 0 benchmarks\n'
    else
      printf '%s: test\r\n' "$name"
    fi
    ;;
  *)
    if [ "${recovery:-}" = yes ]; then
      [ -z "${EWE_KMS_RUN_LIVE:-}" ] || exit 14
      [ -n "${EWE_KMS_RECOVERY_DIR:-}" ] || exit 15
      case "$*" in *--ignored*) ;; *) exit 16 ;; esac
      printf 'recover %s\n' "$provider" >> calls
      if [ "$provider" = aws ]; then
        printf 'AWS live key service cleanup passed.\n'
      else
        printf 'GCP live key service cleanup passed.\n'
      fi
      exit 0
    fi
    [ -z "${EWE_KMS_RECOVERY_DIR:-}" ] || exit 17
    printf 'run %s %s\n' "$provider" "${EWE_KMS_RUN_LIVE:-off}" >> calls
    [ "${EWE_KMS_RUN_LIVE:-}" = "$provider" ] || exit 13
    if [ "${SKIP_PROOF:-}" = "$provider" ]; then
      printf 'skip: the fixture did not run\n'
    elif [ "$provider" = aws ]; then
      printf 'AWS live key service verification passed.\n'
    else
      printf 'Google Cloud live key service verification passed.\n'
    fi
    ;;
esac
"#,
        )
        .expect("write Cargo double");
        fs::set_permissions(&cargo, fs::Permissions::from_mode(0o755))
            .expect("make Cargo double executable");
        Self(dir)
    }

    fn command(&self, provider: &str) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_foundation-ci"));
        command
            .current_dir(self.0.path())
            .env_clear()
            .env("PATH", self.0.path())
            .env("EWE_KMS_RUN_LIVE", "ambient")
            .args(["live-kms", "--provider", provider]);
        command
    }

    fn calls(&self) -> String {
        let path = self.0.path().join("calls");
        if path.exists() {
            fs::read_to_string(path).expect("read Cargo command record")
        } else {
            String::new()
        }
    }
}

fn aws(command: &mut Command) -> &mut Command {
    command
        .env("AWS_REGION", "mock-aws-region")
        .env("AWS_ACCESS_KEY_ID", "mock-aws-id")
        .env("AWS_SECRET_ACCESS_KEY", "mock-aws-secret")
}

fn gcp(command: &mut Command) -> &mut Command {
    command
        .env("GCP_PROJECT", "mock-google-project")
        .env("GCP_ACCESS_TOKEN", "mock-google-token")
}

#[test]
fn each_provider_can_run_without_the_other_provider_credentials() {
    for provider in ["aws", "gcp"] {
        let fixture = Fixture::new();
        let mut command = fixture.command(provider);
        let selected = if provider == "aws" {
            aws(&mut command)
        } else {
            gcp(&mut command)
        };
        let output = selected.output().expect("run simulated selector");
        assert!(output.status.success(), "{output:?}");
        assert_eq!(
            fixture.calls(),
            format!("list {provider} off\nrun {provider} {provider}\n")
        );
    }
}

#[test]
fn missing_credentials_are_reported_before_cargo_runs() {
    let fixture = Fixture::new();
    let output = aws(&mut fixture.command("both"))
        .env("GCP_ACCESS_TOKEN", "   ")
        .output()
        .expect("run simulated selector");
    assert!(!output.status.success());
    let diagnostic = String::from_utf8_lossy(&output.stderr);
    assert!(diagnostic.contains("Google Cloud test did not run"));
    assert!(!diagnostic.contains("mock-aws-secret"));
    assert!(fixture.calls().is_empty());
}

#[test]
fn both_tests_must_be_listed_before_either_runs() {
    let fixture = Fixture::new();
    let output = gcp(aws(&mut fixture.command("both")))
        .env("NO_TEST", "gcp")
        .output()
        .expect("run simulated selector");
    assert!(!output.status.success());
    let diagnostic = String::from_utf8_lossy(&output.stderr);
    assert!(diagnostic.contains("features did not list"));
    assert!(!diagnostic.contains("mock-google-token"));
    assert_eq!(fixture.calls(), "list aws off\nlist gcp off\n");
}

#[test]
fn an_authorized_test_that_skips_is_a_failure() {
    let fixture = Fixture::new();
    let output = gcp(&mut fixture.command("gcp"))
        .env("SKIP_PROOF", "gcp")
        .output()
        .expect("run simulated selector");
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("no completed live verification"));
    assert_eq!(fixture.calls(), "list gcp off\nrun gcp gcp\n");
}

#[test]
fn a_combined_run_checks_both_names_and_runs_each_test_once() {
    let fixture = Fixture::new();
    let output = gcp(aws(&mut fixture.command("both")))
        .output()
        .expect("run simulated selector");
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        fixture.calls(),
        "list aws off\nlist gcp off\nrun aws aws\nrun gcp gcp\n"
    );
}

#[test]
fn recovery_selects_only_the_ignored_cleanup_and_never_enables_provisioning() {
    let fixture = Fixture::new();
    let original = fixture.0.path().join("ewe-live-gcp-kms-grpc-example");
    let output = gcp(&mut fixture.command("gcp"))
        .env("GCP_KEY_RING", "original-ring")
        .env("GCP_LOCATION", "original-location")
        .arg("--recover")
        .arg(original)
        .output()
        .expect("run simulated recovery selector");
    assert!(output.status.success(), "{output:?}");
    assert_eq!(fixture.calls(), "list gcp off\nrecover gcp\n");
}

#[test]
fn recovery_requires_exactly_one_provider() {
    let fixture = Fixture::new();
    let output = fixture
        .command("both")
        .arg("--recover")
        .arg(fixture.0.path())
        .output()
        .expect("run simulated recovery selector");
    assert!(!output.status.success());
    assert!(fixture.calls().is_empty());
}
