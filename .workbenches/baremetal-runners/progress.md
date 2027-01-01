# Progress

## Completed on `baremetal-runners`

- `foundation_sshkit`: `CliBackend`, optional `ssh2`, and pure-Rust sans-I/O `SunsetBackend` (`4e67a55ab9`, `387a67f417`, zero `tokio`, zero `openssl-sys`).
- `foundation_deployment_baremetal` and `ewe_sandbox baremetal`: anti-lockout dual-port SSH migration (`22 -> 5600`), UFW/nftables lockdown, auto-`sudo`, structured summary + `--detailed`, clean `--help` (`d5fba937bb`, `840f0bb02e`, `447f0e164f`).
- Live GCP Spot VM proof (`35.209.59.195:5600`): dual-port migration `22 -> 5600`, `51820/udp`, `/dev/kvm`, `/dev/net/tun`, Docker 29.1.3, PASS.
- Sandbox guides reorganized into `hosts/`, `local/`, `release/`, `cloudflare/` with 0 broken links (`d251620fee`).
- `foundation_installer` and `ewe_sandbox deploy systemd`: native Linux `systemd` service deploy target (`2f71a4ee64`, `ce30acb94c`).
- GitHub environments `ci-linux` and `ci-kvm` created on `ewe-studios/ewe_platform`.
- Live `systemd` runners `ewe-linux-1` (`ewe-linux`) and `ewe-kvm-1` (`ewe-kvm`) active on `35.209.59.195:5600` and reporting `online / idle` on GitHub.
- `.github/workflows/sandbox-e2e.yaml` and `.github/workflows/check.yaml` updated to route Linux jobs to `ci-linux`/`ewe-linux` and `ci-kvm`/`ewe-kvm` while keeping Docker publish, macOS, and Windows on GitHub-hosted runners.

## Next Action

1. Trigger a live `workflow_dispatch` on `sandbox-e2e.yaml` (`--ref baremetal-runners`) to verify end-to-end execution on `ewe-kvm-1` and `ewe-linux-1`.
2. Provision OneProvider `PAR-919422` when delivered (`2027-01-06`) and move `ewe-linux-1` and `ewe-kvm-1` onto it.
