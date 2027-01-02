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

## Deploy GitHub Actions runners (`linux-runner-1` and `kvm-runner-1`)

Use `ewe_sandbox deploy systemd` to deploy self-hosted GitHub Actions runners on a bare-metal Linux host.
Use short service names without an `ewe-` prefix (`linux-runner-1` and `kvm-runner-1`).
`ewe_sandbox` adds the `ewe-` prefix automatically and renders `ewe-linux-runner-1.service` and `ewe-kvm-runner-1.service`.

`ewe_sandbox deploy systemd` starts each unit immediately and waits until `systemd` reports `active`.
GitHub Actions `run.sh` exits with an error if the `.runner` registration file is absent.
Package a small `start-runner.sh` wrapper with the runner files so the unit configures `.runner` on first start before it runs `run.sh`.

### Prepare private runner environment files

On the **target host**, create private `0600` environment files for each runner:

```sh
sudo install -d -m 0700 /etc/ewe
sudo install -m 0600 /dev/null /etc/ewe/linux-runner-1.env
sudo install -m 0600 /dev/null /etc/ewe/kvm-runner-1.env
```

Write `RUNNER_URL`, `RUNNER_TOKEN`, `RUNNER_NAME`, and `RUNNER_LABELS` into each file on the host so secrets never appear in `systemd` unit files.

### Create the runner bundle with a `start-runner.sh` wrapper

On the **operator machine**, unpack the GitHub Actions runner archive into `./runner-bundle` and add `start-runner.sh`:

```sh
mkdir -p ./runner-bundle
tar -xzf ./actions-runner-linux-x64.tar.gz -C ./runner-bundle
cat <<'EOF' > ./runner-bundle/start-runner.sh
#!/usr/bin/env bash
set -euo pipefail
if [ ! -f .runner ]; then
  ./config.sh --unattended --replace \
    --url "$RUNNER_URL" \
    --token "$RUNNER_TOKEN" \
    --name "$RUNNER_NAME" \
    --labels "$RUNNER_LABELS"
fi
exec ./run.sh
EOF
chmod +x ./runner-bundle/start-runner.sh
```

If you prefer manual registration, run `./config.sh` on the target host in the unpacked directory before you deploy and start the unit.

### Deploy the standard Linux runner (`linux-runner-1`)

Run this command from the **operator machine**:

```sh
ewe_sandbox deploy systemd \
  --host dark-tower \
  --name linux-runner-1 \
  --source ./runner-bundle \
  --exec start-runner.sh \
  --version 2.323.0 \
  --user ewe-runner \
  --group docker \
  --working-dir /opt/ewe/linux-runner-1/current \
  --kill-mode process \
  --create-home \
  --env "PATH=/home/ewe-runner/.cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin" \
  --env-file /etc/ewe/linux-runner-1.env \
  --restart always
```

### Deploy the Kernel-based Virtual Machine (KVM) runner (`kvm-runner-1`)

Run this command from the **operator machine**:

```sh
ewe_sandbox deploy systemd \
  --host dark-tower \
  --name kvm-runner-1 \
  --source ./runner-bundle \
  --exec start-runner.sh \
  --version 2.323.0 \
  --user ewe-runner \
  --group docker \
  --group kvm \
  --working-dir /opt/ewe/kvm-runner-1/current \
  --kill-mode process \
  --create-home \
  --env "PATH=/home/ewe-runner/.cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin" \
  --env-file /etc/ewe/kvm-runner-1.env \
  --restart always
```

## Expected result

Each command prints the deployment identifier and the rendered unit address:

```text
<sandbox-id>
systemd://ewe-kvm-runner-1.service
```

On the **target host**, confirm that both units are active:

```sh
systemctl status ewe-linux-runner-1.service ewe-kvm-runner-1.service
```

## Cleanup

To stop and remove both deployed services on the **target host**:

```sh
sudo systemctl disable --now ewe-linux-runner-1.service ewe-kvm-runner-1.service
sudo rm -f /etc/systemd/system/ewe-linux-runner-1.service /etc/systemd/system/ewe-kvm-runner-1.service
sudo systemctl daemon-reload
sudo rm -rf /opt/ewe/linux-runner-1 /opt/ewe/kvm-runner-1 /etc/ewe/linux-runner-1.env /etc/ewe/kvm-runner-1.env
```

## Verification record

- [Systemd deploy integration tests](../../../tests/systemd_deploy_tests.rs) verify deterministic directory packaging, archive unpack, path-traversal rejection, `ewe-<name>.service` rendering (`WorkingDirectory=`, `SupplementaryGroups=`, `KillMode=`, `EnvironmentFile=`), `useradd --create-home` and `systemctl` commands via a fake `CommandRunner`, and `ewe_sandbox deploy systemd --help`.
- Live deployment to a physical Ubuntu 24.04 host remains pending.
