# Progress

## Completed on `baremetal-runners` (PR #3105 merged, PR #3112 open)

- `foundation_sshkit`: `CliBackend`, optional `ssh2`, and pure-Rust sans-I/O `SunsetBackend` hardened for abrupt disconnects, POSIX upload verification, hashed `known_hosts`, `--` option separators, bounded output, and zeroized keys (58 `--all-features` tests, 30 `sunset` tests, 33 `cli` tests, zero `tokio` or `openssl-sys`).
- `foundation_deployment_baremetal`: `00-ewe-hardening.conf` precedence, `nftables` forward allow and atomic temp validation, backup and restore rollback, IPv6 probe, password redaction, and CIDR and `apt` validation. Enabled the 21-package Linux build toolchain (including `lld`, `clang`, `git-lfs`, `ninja-build`, and `python3-venv`) and Docker plugins (`docker-compose-v2`, `docker-buildx`) by default, with `--no-build-toolchain` opt-out (20 tests, Clippy clean).
- `foundation_installer` and `foundation_sandbox`: `run_systemctl` exit checks, previous unit and version backup and rollback, PAX and long-path tarballs, quoted `WorkingDirectory=` and `EnvironmentFile=`, strict `kill_mode`, shared archive normalization, and unified `ewe_sandbox baremetal` dispatch (57 + 10 tests, Clippy clean, `slave-cli` clean).
- Workflows and guides: added `scripts/ci/ensure-linux-tools.sh` to install missing Linux runner tools (`rustup`, `clang`, `ld.lld`, `protoc`, `cmake`, `pkg-config`, `musl-gcc`, `docker-compose-v2`) automatically. Wired the script into `check.yaml` and `sandbox-e2e.yaml`. Migrated 8 remaining Linux workflows (`kms-local.yaml`, `kms-gcp-local.yaml`, `live-kms.yaml`, `platform-docker-tests.yml`, `native-ui-release.yml` Android jobs, `browser-runtime-release.yaml`, `release-plz.yaml`, `sandbox-operator-dependencies.yaml`) to `ensure-runner` with `ubuntu-latest` fallback. Updated `how-to-run-github-actions-runners-on-baremetal.md`.
- Live GCP Spot VM (`ewe-github-runner-spot`): installed `rustup`, `clang`, `lld 18.1.3`, `protoc`, `cmake`, `musl-tools`, `docker-compose-v2 2.40.3`, `docker-buildx 0.30.1`, `git-lfs`, `ninja-build`, and `python3-venv`. Both `ewe-linux-1` and `ewe-kvm-1` are online.

## Next Action

1. Verify live PR #3112 GitHub Actions checks on `ewe-linux-1` and `ewe-kvm-1`.
2. Provision OneProvider `PAR-919422` when delivered (`2027-01-06`) and retire the temporary GCP Spot VM.
