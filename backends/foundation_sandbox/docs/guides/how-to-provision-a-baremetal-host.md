# How to provision a bare-metal Linux host

Use `ewe_sandbox baremetal` to harden Secure Shell (SSH), configure the host firewall, install sandbox prerequisites, and audit a Linux host.

## Prerequisites

Prepare two machines before you start:

- **Operator machine (macOS or Linux):** Install the `ewe_sandbox` operator executable and the system `ssh` client.
- **Target host (Ubuntu 24.04 Linux):** Enable key-based SSH login for `root` or a non-root account with passwordless `sudo`.

Verify key-based SSH access from the operator machine before you run provisioning.

## Provision the Linux host

Run this command from the **operator machine**. Replace `203.0.113.10` with the target host Internet Protocol (IP) address.

```sh
ewe_sandbox baremetal provision \
  --host 203.0.113.10 \
  --user ubuntu \
  --use-sudo \
  --allow-port 51820/udp
```

Omit `--user ubuntu --use-sudo` when you connect directly as `root`.
Use `--key /path/to/id_ed25519` when your key is not loaded in `ssh-agent`.
Use `--firewall-backend nftables` to configure Linux netfilter tables (`nftables`) instead of Uncomplicated Firewall (UFW).

The command performs these steps in anti-lockout order:

1. Verify key-based SSH login without a password.
2. Write `/etc/ssh/sshd_config.d/99-ewe-hardening.conf`, run `sshd -t`, and reload `sshd`.
3. Allow the SSH Transmission Control Protocol (TCP) port and User Datagram Protocol (UDP) port `51820` for WireGuard.
4. Enable the firewall with default deny on inbound traffic.
5. Configure Kernel-based Virtual Machine (KVM) device rules, verify `/dev/kvm` and `/dev/net/tun`, and install Docker Engine.
6. Run the read-only host audit.

### Expected result

The command exits with status `0`.
SSH password authentication is disabled, the firewall is active, and sandbox prerequisites are ready.

## Audit the Linux host

Run this read-only check from the **operator machine** at any time:

```sh
ewe_sandbox baremetal verify \
  --host 203.0.113.10 \
  --user ubuntu \
  --use-sudo
```

### Expected result

The command exits with status `0` when SSH hardening, firewall state, `/dev/kvm`, `/dev/net/tun`, and Docker pass.
A non-zero exit status lists each failed check on standard error.

## Google Cloud Platform (GCP) Spot testbed workflow

Use an Intel N2 Spot Virtual Machine (VM) on Google Cloud Platform (GCP) to test bare-metal provisioning with nested virtualization.

### Create the Spot VM and firewall rule

Run these commands from the **operator machine** with the `gcloud` Command-Line Interface (CLI):

```sh
gcloud compute instances create ewe-github-runner-spot \
  --zone=us-central1-a \
  --machine-type=n2-standard-8 \
  --image-family=ubuntu-2404-lts-amd64 \
  --image-project=ubuntu-os-cloud \
  --boot-disk-size=100GB \
  --provisioning-model=SPOT \
  --instance-termination-action=STOP \
  --enable-nested-virtualization \
  --tags=ewe-sandbox-testbed

gcloud compute firewall-rules create allow-ewe-wireguard \
  --allow=udp:51820 \
  --target-tags=ewe-sandbox-testbed
```

### Enable passwordless sudo

Connect to the Spot VM over SSH and grant passwordless `sudo` for your login user:

```sh
gcloud compute ssh ewe-github-runner-spot --zone=us-central1-a -- \
  'echo "$USER ALL=(ALL) NOPASSWD:ALL" | sudo tee /etc/sudoers.d/90-ewe-nopasswd >/dev/null && sudo chmod 0440 /etc/sudoers.d/90-ewe-nopasswd'
```

Read the external IP address of the VM and run `ewe_sandbox baremetal provision` against it.

### Snapshot, restore, and clean up the Spot VM

Stop the VM before you take a clean disk snapshot:

```sh
gcloud compute instances stop ewe-github-runner-spot --zone=us-central1-a
gcloud compute snapshots create ewe-github-runner-spot-clean \
  --source-disk=ewe-github-runner-spot \
  --source-disk-zone=us-central1-a
```

Create a fresh Spot VM from the snapshot to repeat tests:

```sh
gcloud compute instances create ewe-github-runner-spot-restored \
  --zone=us-central1-a \
  --machine-type=n2-standard-8 \
  --provisioning-model=SPOT \
  --instance-termination-action=STOP \
  --enable-nested-virtualization \
  --tags=ewe-sandbox-testbed \
  --create-disk=auto-delete=yes,boot=yes,mode=rw,size=100,source-snapshot=ewe-github-runner-spot-clean
```

Delete the test VMs, firewall rule, and snapshot when testing ends:

```sh
gcloud compute instances delete ewe-github-runner-spot ewe-github-runner-spot-restored --zone=us-central1-a --quiet
gcloud compute firewall-rules delete allow-ewe-wireguard --quiet
gcloud compute snapshots delete ewe-github-runner-spot-clean --quiet
```

## Cleanup and rollback

If `sshd -t` fails during provisioning, `ewe_sandbox` removes `/etc/ssh/sshd_config.d/99-ewe-hardening.conf` automatically before reload.

To undo changes manually on the **target host**:

```sh
sudo rm -f /etc/ssh/sshd_config.d/99-ewe-hardening.conf
sudo sshd -t && sudo systemctl reload ssh
sudo ufw disable
sudo rm -f /etc/udev/rules.d/99-kvm4all.rules
sudo udevadm control --reload-rules
```

## Verification record

- [Bare-metal CLI integration tests](../../tests/baremetal_cli_tests.rs) verify `TaskRunner` execution for `baremetal verify` and `baremetal provision` with a mock SSH backend, plus `ewe_sandbox --help` and `ewe_sandbox baremetal --help`.
- [Bare-metal crate tests](../../../foundation_deployment_baremetal/tests/baremetal_tests.rs) verify anti-lockout ordering, `sshd -t` rollback, firewall rules, and audit checks.
- Live provisioning against a physical Ubuntu 24.04 host remains pending.
