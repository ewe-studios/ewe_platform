# Progress

## Completed on `baremetal-runners` (PR #3105)

- `foundation_sshkit`: `CliBackend`, optional `ssh2`, and pure-Rust sans-I/O `SunsetBackend` hardened for abrupt disconnects, POSIX upload verification, hashed `known_hosts`, `--` option separators, bounded output, and zeroized keys (58 `--all-features` tests, 30 `sunset` tests, 33 `cli` tests, zero `tokio` or `openssl-sys`).
- `foundation_deployment_baremetal`: `00-ewe-hardening.conf` precedence, `nftables` forward allow + atomic temp validation, backup/restore rollback, IPv6 probe, password redaction, CIDR/apt validation, `--with-build-toolchain`, and `--install-rustup-user` (19 tests, Clippy clean).
- `foundation_installer` and `foundation_sandbox`: `run_systemctl` exit checks, previous unit/version backup and rollback, PAX/long-path tarballs, quoted `WorkingDirectory=`/`EnvironmentFile=`, strict `kill_mode`, shared archive normalization, and unified `ewe_sandbox baremetal` dispatch (57 + 10 tests, Clippy clean, `slave-cli` clean).
- Workflows and guides: gated host-mutating `sudo` and disk-cleanup steps to `github-hosted`, added `STAGING` polling to `ensure-runner`, moved `checks-passed` to `ubuntu-latest`, documented least-privilege `eweRunnerStarter` IAM role and `rustup` runner toolchain, scrubbed live IP addresses, and verified 257 guide links with 0 broken links.

## Next Action

1. Watch PR #3105 checks run live on `ewe-linux-1` and `ewe-kvm-1` (now with `rustup`, `protoc`, `clang`, and `musl-tools` active on `ewe-github-runner-spot`).
2. Provision OneProvider `PAR-919422` when delivered (`2027-01-06`).
