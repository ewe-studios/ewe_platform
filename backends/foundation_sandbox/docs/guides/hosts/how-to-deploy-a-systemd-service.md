# How to deploy a native Linux systemd service

Use `ewe_sandbox deploy systemd` to package a local directory or archive and run it as a native Linux `systemd` service on a registered host.

## Prerequisites

Prepare two machines before you start:

- **Operator machine (macOS or Linux):** Install the `ewe_sandbox` operator executable and register the target Linux host.
- **Target host (Ubuntu 24.04 Linux):** Run `ewe_sandbox serve` with `systemd-deploy` enabled (included in `operator-cli`).
- **Private runtime secrets (optional):** Place runtime secrets on the **target host** in a `0600` file, such as `/etc/ewe/runner.env`.
  Never pass secrets in `--env` or unit `Environment=` lines.

## Deploy a systemd service

Run this command from the **operator machine**. Replace `dark-tower` with your registered host name.

```sh
ewe_sandbox deploy systemd \
  --host dark-tower \
  --name my-service \
  --source ./dist/my-service \
  --exec bin/my-service \
  --version 1.0.0 \
  --user myservice \
  --working-dir /opt/ewe/my-service/current \
  --env-file /etc/ewe/my-service.env \
  --restart on-failure
```

`ewe_sandbox` packages `./dist/my-service` into a deterministic `.tar.gz` archive and computes its Secure Hash Algorithm 256 (SHA-256) digest.
The host verifies the archive, unpacks it under `/opt/ewe/<name>/<version>/`, and updates the `/opt/ewe/<name>/current` symbolic link atomically.
The host then renders `/etc/systemd/system/ewe-<name>.service`, runs `systemctl daemon-reload`, starts the unit, and waits until the unit reports `active`.

## Deploy GitHub Actions runners (`ewe-linux-1` and `ewe-kvm-1`)

Use `ewe_sandbox deploy systemd` to deploy self-hosted GitHub Actions runners on a bare-metal Linux host.

### Prepare private runner environment files

On the **target host**, create private `0600` environment files for each runner:

```sh
sudo install -d -m 0700 /etc/ewe
sudo install -m 0600 /dev/null /etc/ewe/ewe-linux-1.env
sudo install -m 0600 /dev/null /etc/ewe/ewe-kvm-1.env
```

Write runner tokens or private variables into those files on the host so secrets never appear in `systemd` unit files.

### Deploy the standard Linux runner (`ewe-linux-1`)

Run this command from the **operator machine**:

```sh
ewe_sandbox deploy systemd \
  --host dark-tower \
  --name ewe-linux-1 \
  --source ./actions-runner-linux-x64.tar.gz \
  --exec run.sh \
  --version 2.323.0 \
  --user runner \
  --group docker \
  --working-dir /opt/ewe/ewe-linux-1/current \
  --kill-mode process \
  --create-home \
  --env-file /etc/ewe/ewe-linux-1.env \
  --restart always
```

### Deploy the Kernel-based Virtual Machine (KVM) runner (`ewe-kvm-1`)

Run this command from the **operator machine**:

```sh
ewe_sandbox deploy systemd \
  --host dark-tower \
  --name ewe-kvm-1 \
  --source ./actions-runner-linux-x64.tar.gz \
  --exec run.sh \
  --version 2.323.0 \
  --user runner \
  --group docker \
  --group kvm \
  --working-dir /opt/ewe/ewe-kvm-1/current \
  --kill-mode process \
  --create-home \
  --env-file /etc/ewe/ewe-kvm-1.env \
  --restart always
```

## Expected result

Each command prints the deployment identifier and the rendered unit address:

```text
<sandbox-id>
systemd://ewe-ewe-kvm-1.service
```

On the **target host**, confirm that the unit is active:

```sh
systemctl status ewe-ewe-linux-1.service ewe-ewe-kvm-1.service
```

## Cleanup

To stop and remove a deployed service on the **target host**:

```sh
sudo systemctl disable --now ewe-ewe-linux-1.service ewe-ewe-kvm-1.service
sudo rm -f /etc/systemd/system/ewe-ewe-linux-1.service /etc/systemd/system/ewe-ewe-kvm-1.service
sudo systemctl daemon-reload
sudo rm -rf /opt/ewe/ewe-linux-1 /opt/ewe/ewe-kvm-1 /etc/ewe/ewe-linux-1.env /etc/ewe/ewe-kvm-1.env
```

## Verification record

- [Systemd deploy integration tests](../../../tests/systemd_deploy_tests.rs) verify deterministic directory packaging, archive unpack, path-traversal rejection, `ewe-<name>.service` rendering (`WorkingDirectory=`, `SupplementaryGroups=`, `KillMode=`, `EnvironmentFile=`), `useradd --create-home` and `systemctl` commands via a fake `CommandRunner`, and `ewe_sandbox deploy systemd --help`.
- Live deployment to a physical Ubuntu 24.04 host remains pending.
