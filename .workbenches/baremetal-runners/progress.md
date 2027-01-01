# Progress

## Completed on `baremetal-runners` (PR #3105)

- `foundation_sshkit`: `CliBackend`, optional `ssh2`, and pure-Rust sans-I/O `SunsetBackend` (`4e67a55ab9`, `387a67f417`, zero `tokio`, zero `openssl-sys`).
- `foundation_deployment_baremetal` and `ewe_sandbox baremetal`: anti-lockout dual-port SSH migration (`22 -> 5600`), UFW/nftables lockdown, auto-`sudo`, structured summary + `--detailed`, clean `--help` (`d5fba937bb`, `840f0bb02e`, `447f0e164f`).
- Live GCP Spot VM proof (`35.209.59.195:5600`): dual-port migration `22 -> 5600`, `51820/udp`, `/dev/kvm`, `/dev/net/tun`, Docker 29.1.3, and online `ewe-linux-1` / `ewe-kvm-1` `systemd` runners.
- Sandbox guides reorganized into `hosts/`, `local/`, `release/`, `cloudflare/` with 0 broken links across 257 links (`d251620fee` + new WIF/runner guide).
- `foundation_installer` and `ewe_sandbox deploy systemd`: native Linux `systemd` service deploy target (`2f71a4ee64`, `ce30acb94c`).
- Merged `origin/master` cleanly and fixed incoming `foundation_boringtun` `x25519-dalek` 3.0.0 build break (`a1d126aabf`).
- Added `ensure-runner` GCP WIF auto-start and `ubuntu-latest` fallback to `sandbox-e2e.yaml` and `check.yaml` plus `hosts/how-to-run-github-actions-runners-on-baremetal.md`.

## Next Action

1. Watch PR #3105 checks run live via `ensure-runner` on `ewe-linux-1` and `ewe-kvm-1`.
2. Provision OneProvider `PAR-919422` when delivered (`2027-01-06`).
