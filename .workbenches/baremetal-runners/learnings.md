# Learnings

## Index

- `ssh2` vs `aws-lc-sys` symbol clash and `russh` `tokio` lock-in
- Pre-commit hook Python environment via `mise`
- GCP Spot VM `sudo` and Ghostty `terminfo`

## Notes

### `ssh2` vs `aws-lc-sys` and `russh`

- `boring` / `boring-sys` are already absent from `Cargo.lock`, but `foundation_auth/mtls` pulls `aws-lc-sys` while `ssh2` hardcodes `openssl-sys` on Unix.
- `russh` v0.66 remains locked to `tokio`, which conflicts with `valtron` and was previously removed in Spec 53.
- Gating `ssh2` behind an optional feature in `foundation_sshkit` and adding `CliBackend` removes `openssl-sys` from `foundation_deployment_baremetal` and `foundation_sandbox`.
- `sunset` v0.6.0 is a pure-Rust sans-Input/Output (I/O) SSH 2.0 crate with zero `tokio` and zero OpenSSL, suitable for the next backend in `foundation_sshkit`.

### Pre-Commit Hook Python Environment

- `.git/hooks/pre-commit` invokes `.workbenches/scenario_gate.py --index`, which imports `tree_sitter` and `tree_sitter_rust`.
- On this Mac, those packages live in the `mise`-managed Python environment; running git commit via `/Users/darkvoid/.local/bin/mise exec -- git commit ...` resolves them cleanly.

### GCP Spot VM Testbed (`35.208.96.112`)

- GCP Intel `n2-standard-4` with `--enable-nested-virtualization` exposes `/dev/kvm`, `/dev/net/tun`, and 8 `vmx` flags on Ubuntu 24.04.
- Custom SSH users without `google-sudoers` membership require a `/etc/sudoers.d/` `NOPASSWD:ALL` rule for non-interactive provisioning.
- Ubuntu 24.04 lacks `xterm-ghostty` terminfo; pushing it via `infocmp -x xterm-ghostty | ssh <host> -- tic -x -` resolves terminal errors.

### Ubuntu 24.04 `ssh.socket` Dual-Port Migration

- On Ubuntu 24.04, replacing `ListenStream=22` with `ListenStream=5600` in one step risks losing both ports if the new port fails to bind or accept connections.
- Always write both `connect_port` and `target_ssh_port` with explicit `ListenStream=0.0.0.0:<port>` and `ListenStream=[::]:<port>` lines, restart `ssh.socket` and `ssh.service`, verify key login on `target_ssh_port`, and drop `connect_port` only afterward.
