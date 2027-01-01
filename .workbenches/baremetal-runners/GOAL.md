# Bare-Metal Provisioning and Self-Hosted Runners Goal

## North Star

Provision, harden, and operate self-hosted bare-metal Linux servers through `foundation_deployment_baremetal` and `ewe_sandbox`, then deploy GitHub Actions Continuous Integration (CI) runners as native `systemd` services.

## Glossary

- **Continuous Integration (CI):** Automated build and test workflows in GitHub Actions.
- **Google Cloud Platform (GCP):** Cloud provider hosting the temporary Intel N2 Spot Virtual Machine (VM) testbed (`35.208.96.112`).
- **Kernel-based Virtual Machine (KVM):** Linux kernel interface (`/dev/kvm`) used by Firecracker, `libkrun`, and Quick Emulator (QEMU).
- **Secure Shell (SSH):** Encrypted remote login and command protocol.
- **Uncomplicated Firewall (UFW):** Ubuntu firewall management tool.

## Settled Architectural Decisions

- All SSH transport code stays in `foundation_sshkit`.
- `foundation_sshkit` provides `CliBackend` (now) and pure-Rust `SunsetBackend` (next) while gating `ssh2` behind an optional feature to avoid OpenSSL / `aws-lc-sys` symbol collisions.
- `foundation_deployment_baremetal` owns reusable anti-lockout SSH bootstrap, `sshd` hardening, firewall lockdown, Linux prerequisites, and host verification via `foundation_tasks`, with zero CI logic.
- `ewe_sandbox baremetal` orchestrates bare-metal provisioning inside the existing `ewe_sandbox` host operator binary, keeping `ewe_sandbox_slave` clean.
- `ewe_sandbox` gains a native `systemd` service deployment target (reusing `foundation_installer::SystemdDeploy`) to deploy direct `systemd` GitHub Actions runner slots (`ewe-linux-1` and `ewe-kvm-1`).
- Windows CI stays on GitHub-hosted `windows-2025` runners, macOS CI stays on `macos-26`, and Docker image builds/pushes run either on GitHub-hosted runners or the unmetered OneProvider bare-metal server (`PAR-919422`, delivery expected `2027-01-06`).
- Repository fork Pull Request (PR) approval policy is set to `all_external_contributors`.
