# Progress

## Active Unit

- `SunsetBackend` committed and pushed to `origin/baremetal-runners` (`387a67f417`, 26 tests, zero `tokio`, zero `openssl-sys`).
- `baremetal-polish` and `baremetal-dual-port-fix` completed (12 `foundation_deployment_baremetal` tests, 5 `foundation_sandbox` CLI tests, Clippy `-D warnings` passing):
  - Structured report summary on stdout plus `--detailed` full output.
  - Auto-`sudo -n` for non-root users.
  - Clean `ewe_sandbox baremetal --help` without leaked global flags.
  - Dual-port anti-lockout SSH port migration (`0.0.0.0:<port>` and `[::]:<port>` for both old and new ports before dropping the old port).

## Next Action

1. Re-test `ewe_sandbox baremetal provision --target-ssh-port 5600 --detailed` live once `ewe-github-runner-spot` is restored from snapshot.
2. Group `backends/foundation_sandbox/docs/guides/` into subdirectories (`hosts/`, `local/`, `release/`, `cloudflare/`) and update all links plus `how-to-provision-a-baremetal-host.md`.
3. Add native `systemd` service deploy target to `ewe_sandbox` (reusing `foundation_installer::SystemdDeploy`) for GitHub Actions runners.
