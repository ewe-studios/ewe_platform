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
  --allow-port 51820/udp
```

`ewe_sandbox` automatically prefixes privileged remote commands with `sudo -n` whenever `--user` is not `root`. You do not need to pass `--use-sudo` for non-root users. Pass `--use-sudo=false` to disable `sudo -n`, or omit `--user` when you connect directly as `root`.
Use `--key /path/to/id_ed25519` when your key is not loaded in `ssh-agent`.
Use `--firewall-backend nftables` to configure Linux netfilter tables (`nftables`) instead of Uncomplicated Firewall (UFW).

### Change the SSH port without lockout

Pass `--target-ssh-port 5600` to move SSH from port `22` to port `5600` during provisioning:

```sh
ewe_sandbox baremetal provision \
  --host 203.0.113.10 \
  --user ubuntu \
  --target-ssh-port 5600 \
  --allow-port 51820/udp
```

Make sure any upstream cloud firewall allows Transmission Control Protocol (TCP) port `5600` before you run this command.

When `--target-ssh-port` differs from `--port`, `ewe_sandbox` runs a dual-port migration in anti-lockout order:

1. Verify key-based SSH login on port `22`.
2. Open port `5600/tcp` in the host firewall while keeping port `22/tcp` open.
3. Write the `sshd` drop-in `/etc/ssh/sshd_config.d/00-ewe-hardening.conf` for ports `22` and `5600`.
   If `ssh.socket` is active, also write `/etc/systemd/system/ssh.socket.d/override.conf` for `0.0.0.0` and `[::]` on both ports.
4. Validate the configuration with `sshd -t` and reload or restart SSH.
5. Verify a fresh key-only SSH login on port `5600` before closing port `22`.
6. Remove port `22` from `sshd` and `ssh.socket`, reload SSH, and remove `22/tcp` from the host firewall.
7. Configure Kernel-based Virtual Machine (KVM) udev rules, verify `/dev/kvm` and `/dev/net/tun`, and install Docker Engine.
8. Run the read-only host audit on port `5600`.

If you omit `--target-ssh-port`, `ewe_sandbox` hardens SSH on `--port` (`22` by default).
It also allows User Datagram Protocol (UDP) port `51820` for WireGuard before it enables default-deny inbound firewall rules.

### Default summary output

By default, `ewe_sandbox baremetal provision` and `ewe_sandbox baremetal verify` print a compact summary report:

```text
Bare-metal Host Report: PASS
  Host: 203.0.113.10
  SSH Port: 5600
  SSH Hardening: PasswordAuthentication=no, PermitRootLogin=prohibit-password
  Firewall: ufw (active) | Allowed ports: 5600/tcp, 51820/udp
  Devices: /dev/kvm=ok, /dev/net/tun=ok
  Docker: active
  Resources: CPU=8 cores, RAM=32768 MiB, Disk=12G/100G (12%)
  Result: PASS
```

The command exits with status `0` when all checks pass.
SSH password authentication is disabled, the firewall is active, and sandbox prerequisites are ready.

### Detailed diagnostic output

Pass `--detailed` to print the step log, full `sshd -T` output, firewall rules, device permissions, and Docker version.
It also prints raw Central Processing Unit (CPU), Random Access Memory (RAM), and disk output in mebibytes (MiB):

```sh
ewe_sandbox baremetal provision \
  --host 203.0.113.10 \
  --user ubuntu \
  --target-ssh-port 5600 \
  --allow-port 51820/udp \
  --detailed
```

```text
Bare-metal Host Report: PASS
  Host: 203.0.113.10
  SSH Port: 5600
  SSH Hardening: PasswordAuthentication=no, PermitRootLogin=prohibit-password
  Firewall: ufw (active) | Allowed ports: 5600/tcp, 51820/udp
  Devices: /dev/kvm=ok, /dev/net/tun=ok
  Docker: active
  Resources: CPU=8 cores, RAM=32768 MiB, Disk=12G/100G (12%)
  Result: PASS

Detailed Diagnostics:
  Steps:
    1. Verified key-only SSH login on port 22
    2. Opened firewall port 5600/tcp while keeping 22/tcp open
    3. Configured SSH to listen on ports 22 and 5600, validated with sshd -t, and reloaded SSH
    4. Verified fresh key-only SSH login on port 5600
    5. Restricted SSH to port 5600 only and closed previous port 22/tcp in firewall
    6. Configured host prerequisites (KVM udev, devices, packages, services)
    7. Completed read-only host audit on port 5600
  Effective sshd -T:
    port 5600
    passwordauthentication no
    permitrootlogin prohibit-password
    kbdinteractiveauthentication no
  Firewall Status / Rules:
    Status: active
    5600/tcp ALLOW Anywhere
    51820/udp ALLOW Anywhere
  Device Permissions:
    crw-rw-rw- 1 root kvm 10, 232 Jan 1 00:00 /dev/kvm
    crw-rw-rw- 1 root root 10, 200 Jan 1 00:00 /dev/net/tun
  Docker Version:
    Docker version 27.3.1, build ce12230
  System Resources:
    cpu=8
    mem_mib=32768
    disk=12G/100G (12%)
```

## Audit the Linux host

Run this read-only check from the **operator machine** at any time:

```sh
ewe_sandbox baremetal verify \
  --host 203.0.113.10 \
  --user ubuntu \
  --port 5600 \
  --target-ssh-port 5600
```

Omit `--port 5600 --target-ssh-port 5600` when the host listens on port `22`.
Add `--detailed` to inspect raw `sshd -T`, firewall, device, Docker, and resource diagnostics.

### Expected result

The command exits with status `0` when SSH hardening, firewall state, `/dev/kvm`, `/dev/net/tun`, and Docker pass.
A non-zero exit status lists each failed check on standard error.

## Google Cloud Platform (GCP) Spot testbed workflow

Use an Intel C2 Spot Virtual Machine (VM) on GCP when a host needs nested KVM virtualization.

### Create the Spot VM and Virtual Private Cloud (VPC) firewall rules

Run these commands from the **operator machine** with the `gcloud` Command-Line Interface (CLI):

```sh
gcloud compute instances create ewe-github-runner-spot \
  --zone=us-central1-a \
  --machine-type=c2-standard-4 \
  --image-family=ubuntu-2404-lts-amd64 \
  --image-project=ubuntu-os-cloud \
  --boot-disk-size=100GB \
  --provisioning-model=SPOT \
  --instance-termination-action=STOP \
  --enable-nested-virtualization \
  --tags=ewe-baremetal-github-runner

gcloud compute firewall-rules create allow-ewe-ssh-5600 \
  --allow=tcp:5600 \
  --target-tags=ewe-baremetal-github-runner

gcloud compute firewall-rules create allow-ewe-wireguard \
  --allow=udp:51820 \
  --target-tags=ewe-baremetal-github-runner
```

The `allow-ewe-ssh-5600` rule opens TCP port `5600` in the GCP VPC before dual-port SSH migration starts.
Use `--machine-type=c2-standard-4` or `c2-standard-8` (Intel C2) with `--enable-nested-virtualization` for hosts that need nested KVM virtualization.

> **Note:** Use `--machine-type=t2d-standard-8` (Advanced Micro Devices (AMD)) for Linux-only build runners that do not need nested KVM.
> This machine type has 8 dedicated physical cores without hyperthreading and 32 gibibytes (GiB) of RAM.
> It runs Rust builds faster at a similar Spot cost.
> Omit `--enable-nested-virtualization` because `t2d` machines do not support nested KVM virtualization.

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
  --machine-type=c2-standard-4 \
  --provisioning-model=SPOT \
  --instance-termination-action=STOP \
  --enable-nested-virtualization \
  --tags=ewe-baremetal-github-runner \
  --create-disk=auto-delete=yes,boot=yes,mode=rw,size=100,source-snapshot=ewe-github-runner-spot-clean
```

Delete the test VMs, firewall rules, and snapshot when testing ends:

```sh
gcloud compute instances delete ewe-github-runner-spot ewe-github-runner-spot-restored --zone=us-central1-a --quiet
gcloud compute firewall-rules delete allow-ewe-ssh-5600 allow-ewe-wireguard --quiet
gcloud compute snapshots delete ewe-github-runner-spot-clean --quiet
```

## Cleanup and rollback

If `sshd -t` fails during provisioning, `ewe_sandbox` removes `/etc/ssh/sshd_config.d/00-ewe-hardening.conf` and `/etc/systemd/system/ssh.socket.d/override.conf` automatically before reload.

To undo changes manually on the **target host**:

```sh
sudo rm -f /etc/ssh/sshd_config.d/00-ewe-hardening.conf
sudo rm -f /etc/systemd/system/ssh.socket.d/override.conf
sudo systemctl daemon-reload
sudo sshd -t && sudo systemctl reload-or-restart ssh
sudo ufw disable
sudo rm -f /etc/udev/rules.d/99-kvm4all.rules
sudo udevadm control --reload-rules
```

## Verification record

- [Bare-metal CLI integration tests](../../../tests/baremetal_cli_tests.rs) verify `TaskRunner` execution for `baremetal verify` and `baremetal provision` (including automatic `sudo -n` for non-root users) with a mock SSH backend, plus `ewe_sandbox --help` and `ewe_sandbox baremetal --help`.
- [Bare-metal crate tests](../../../../foundation_deployment_baremetal/tests/baremetal_tests.rs) verify anti-lockout ordering, dual-port `--target-ssh-port 5600` migration, `sshd -t` rollback, firewall rules, summary vs. `--detailed` formatting, and audit checks.
- Live provisioning against a physical Ubuntu 24.04 host remains pending.
