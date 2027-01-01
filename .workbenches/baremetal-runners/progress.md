# Progress

## Completed on `baremetal-runners`

- `foundation_sshkit`: `CliBackend`, optional `ssh2` (`4e67a55ab9`), and pure-Rust sans-I/O `SunsetBackend` (`387a67f417`, zero `tokio`, zero `openssl-sys`).
- `foundation_deployment_baremetal`: anti-lockout SSH bootstrap, `sshd` hardening, UFW/nftables lockdown, prerequisites, structured summary + `--detailed`, auto-`sudo`, dual-port SSH migration (`d5fba937bb`, `447f0e164f`).
- Live proof on GCP Spot VM (`35.209.59.195`): dual-port migration `22 -> 5600`, `51820/udp`, `/dev/kvm`, `/dev/net/tun`, Docker 29.1.3, PASS.
- `backends/foundation_sandbox/docs/guides/`: all 31 guides reorganized into `hosts/`, `local/`, `release/`, `cloudflare/` with 0 broken links (`d251620fee`).
- `foundation_installer`: `SystemdDeploy` extended with `working_dir`, `supplementary_groups`, `kill_mode`, `create_home`, `environment_file` (`2f71a4ee64`, 56 tests passing).
- `foundation_sandbox`: `ewe_sandbox deploy systemd` native `systemd` service deployment, safe `.tar.gz` unpack, fake-runner integration tests (3 passing), Clippy clean, and operator guide `hosts/how-to-deploy-a-systemd-service.md`.

## Next Action

1. Create `ci-linux` and `ci-kvm` GitHub environments.
2. Deploy GitHub Actions runner (`ewe-linux-1` / `ewe-kvm-1`) live onto `35.209.59.195` (port `5600`) and verify `sandbox-e2e.yaml` / `check.yaml`.
3. Provision OneProvider `PAR-919422` when delivered (`2027-01-06`) using the exact same `ewe_sandbox baremetal` and `deploy systemd` commands.
