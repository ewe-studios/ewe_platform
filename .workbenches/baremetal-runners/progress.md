# Progress

## Active Unit

- Workbench `baremetal-runners` initialized in `.worktrees/baremetal-runners` on branch `baremetal-runners`.
- `ewe_sandbox baremetal` subcommand, 4 integration tests, and operator guide moved off `master` into `.worktrees/baremetal-runners`.
- All 4 verification checks passed (`baremetal_cli_tests`, `clippy --all-targets -- -D warnings`, `slave-cli` check, and `openssl-sys` absence check).
- Live GCP Spot VM testbed (`oluwafemi_ewetumo@35.208.96.112`) verified with `/dev/kvm`, `/dev/net/tun`, 8 `vmx` flags, passwordless SSH key login, and passwordless `sudo`.

## Next Action

1. Commit and push the initial workbench records and `ewe_sandbox baremetal` changes to branch `baremetal-runners`.
2. Run live `ewe_sandbox baremetal verify` and `provision` against `oluwafemi_ewetumo@35.208.96.112`.
3. Reorganize `backends/foundation_sandbox/docs/guides/` into subdirectories, then implement `SunsetBackend` in `foundation_sshkit` and `systemd` deploy in `ewe_sandbox`.
