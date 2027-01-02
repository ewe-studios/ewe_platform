# How to run GitHub Actions runners on bare-metal Linux

Use this guide to run self-hosted GitHub Actions runners on a hardened Ubuntu 24.04 bare-metal host with automatic Google Cloud Platform (GCP) startup and `ubuntu-latest` fallback.

## Prerequisites

Prepare two machines before you start:

- **Operator machine (macOS or Linux):** Install the `ewe_sandbox` operator executable, the Google Cloud Command-Line Interface (`gcloud`), and the GitHub Command-Line Interface (`gh`).
- **Target host (Ubuntu 24.04 Linux):** Provision and harden the host with `ewe_sandbox baremetal provision` so Secure Shell (SSH), Uncomplicated Firewall (UFW), Kernel-based Virtual Machine (`/dev/kvm`), network tunnel (`/dev/net/tun`), and Docker Engine are active.

See [How to provision a bare-metal Linux host](how-to-provision-a-baremetal-host.md) for the host hardening steps.
See [How to deploy a native Linux systemd service](how-to-deploy-a-systemd-service.md) for `ewe_sandbox deploy systemd` details.

## Configure organization-scoped GCP Workload Identity Federation

Continuous Integration (CI) workflows use OpenID Connect (OIDC) to authenticate to GCP without static service account keys.
Scope Workload Identity Federation (WIF) to the `ewe-studios` GitHub organization so every repository in the organization shares the same runner starter.

Run these five steps from the **operator machine**. Replace `PROJECT_ID`, `VM_NAME`, and `VM_ZONE` if your GCP values differ.

```sh
export PROJECT_ID="ewestudiosci"
export PROJECT_NUMBER="$(gcloud projects describe "$PROJECT_ID" --format='value(projectNumber)')"
export VM_NAME="ewe-github-runner-spot"
export VM_ZONE="us-central1-a"
```

### Step 1: Create the Workload Identity Pool

Create one pool for GitHub Actions in the target GCP project:

```sh
gcloud iam workload-identity-pools create "github-actions" \
  --project="$PROJECT_ID" \
  --location="global" \
  --display-name="GitHub Actions"
```

### Step 2: Create the GitHub OIDC provider

Add the GitHub OIDC provider and restrict tokens to the `ewe-studios` organization:

```sh
gcloud iam workload-identity-pools providers create-oidc "ewe-studios" \
  --project="$PROJECT_ID" \
  --location="global" \
  --workload-identity-pool="github-actions" \
  --display-name="ewe-studios GitHub Org" \
  --issuer-uri="https://token.actions.githubusercontent.com" \
  --attribute-mapping="google.subject=assertion.sub,attribute.repository_owner=assertion.repository_owner,attribute.repository=assertion.repository,attribute.ref=assertion.ref" \
  --attribute-condition="assertion.repository_owner == 'ewe-studios'"
```

Tighten `--attribute-condition` to trusted repositories and refs when only specific workflows may start the VM.
For example, use `assertion.repository == 'ewe-studios/ewe_platform' && (assertion.ref == 'refs/heads/master' || assertion.ref == 'refs/heads/platform/release')`.

### Step 3: Create the `gh-runner-starter` service account and custom IAM role

Create the `gh-runner-starter` service account and the least-privilege custom Identity and Access Management (IAM) role `eweGithubRunnerStarter`.
Bind the custom role to the service account in the target GCP project:

```sh
gcloud iam service-accounts create "gh-runner-starter" \
  --project="$PROJECT_ID" \
  --display-name="GitHub Actions Runner Starter"

SA_EMAIL="gh-runner-starter@${PROJECT_ID}.iam.gserviceaccount.com"

gcloud iam roles create eweGithubRunnerStarter \
  --project="$PROJECT_ID" \
  --title="Ewe GitHub Runner Starter" \
  --description="Least-privilege role for GitHub Actions to inspect and start self-hosted runner Spot VMs." \
  --permissions="compute.instances.list,compute.instances.get,compute.instances.start,compute.zoneOperations.get" \
  --stage=GA

gcloud projects add-iam-policy-binding "$PROJECT_ID" \
  --member="serviceAccount:${SA_EMAIL}" \
  --role="projects/${PROJECT_ID}/roles/eweGithubRunnerStarter"
```

These four permissions are sufficient because workflows only describe and start stopped Spot Virtual Machines (VMs).
The `compute.zoneOperations.get` permission allows `gcloud compute instances start` to wait until the operation finishes.
This role grants no create, delete, or metadata permissions.

### Step 4: Bind the organization principal to the service account

Grant IAM impersonation permission to the `ewe-studios` pool principal set:

```sh
gcloud iam service-accounts add-iam-policy-binding \
  "gh-runner-starter@${PROJECT_ID}.iam.gserviceaccount.com" \
  --project="$PROJECT_ID" \
  --role="roles/iam.workloadIdentityUser" \
  --member="principalSet://iam.googleapis.com/projects/${PROJECT_NUMBER}/locations/global/workloadIdentityPools/github-actions/attribute.repository_owner/ewe-studios"
```

### Step 5: Set the four GitHub organization variables

Store the provider path, service account email, VM name, and zone as organization variables visible to all repositories.
`GCP_RUNNER_VM` accepts one VM name or a comma-separated list of VM names.
For example, use `ewe-github-runner-spot,ewe-github-runner-spot-2`.

```sh
WIF_PROVIDER="projects/${PROJECT_NUMBER}/locations/global/workloadIdentityPools/github-actions/providers/ewe-studios"
RUNNER_SA="gh-runner-starter@${PROJECT_ID}.iam.gserviceaccount.com"

gh variable set GCP_WIF_PROVIDER --org ewe-studios --visibility all --body "$WIF_PROVIDER"
gh variable set GCP_RUNNER_SA --org ewe-studios --visibility all --body "$RUNNER_SA"
gh variable set GCP_RUNNER_VM --org ewe-studios --visibility all --body "$VM_NAME"
gh variable set GCP_RUNNER_ZONE --org ewe-studios --visibility all --body "$VM_ZONE"
```

Verify that all four variables exist:

```sh
gh variable list --org ewe-studios
```

## Configure GitHub environments and fork Pull Request approval

Protect self-hosted runners from untrusted fork Pull Requests (PRs) before you register any runner.

Run these commands from the **operator machine** for the target repository:

```sh
gh api --method PUT "repos/ewe-studios/ewe_platform/environments/ci-linux"
gh api --method PUT "repos/ewe-studios/ewe_platform/environments/ci-kvm"
```

Tighten fork PR contributor approval so external contributors always require maintainer approval before workflows run:

```sh
gh api --method PUT \
  "repos/ewe-studios/ewe_platform/actions/permissions/fork-pr-contributor-approval" \
  -f approval_policy=all_external_contributors
```

Confirm the active policy through the GitHub Application Programming Interface (API):

```sh
gh api "repos/ewe-studios/ewe_platform/actions/permissions/fork-pr-contributor-approval"
```

The response reports `"approval_policy": "all_external_contributors"`.

## Install host CI build tools and `rustup`

Workflow jobs do not run `sudo apt-get` on self-hosted runners.
Install the base CI build packages and `rustup` on the **target host** before you start the runner services.

### Install base CI build packages

`ewe_sandbox baremetal provision` installs these build packages, `sccache`, and Docker plugins automatically by default.
It also creates the shared `/var/cache/ewe-sccache` cache directory.
To install or refresh them manually on the **target host**, run these commands:

```sh
sudo apt-get update
sudo apt-get install -y --no-install-recommends \
  build-essential clang lld libclang-dev cmake ninja-build pkg-config \
  musl-tools protobuf-compiler libssl-dev git git-lfs python3 python3-venv \
  unzip zip zstd xz-utils rsync iproute2 iptables sccache \
  docker.io docker-compose-v2 docker-buildx
sudo mkdir -p /var/cache/ewe-sccache
sudo chmod 1777 /var/cache/ewe-sccache
```

### Persist unprivileged user namespaces

Ubuntu 24.04 restricts unprivileged user namespaces by default.
Firecracker guest network setup (`sandbox-e2e`) requires unprivileged user namespaces (`unshare -Urn true`).
`ewe_sandbox baremetal provision` writes `/etc/sysctl.d/99-ewe-userns.conf` and applies both system control (`sysctl`) keys by default.
This file persists unprivileged user namespaces across host reboots.

To apply and persist the settings manually on the **target host**, run these commands:

```sh
printf 'kernel.apparmor_restrict_unprivileged_userns = 0\nkernel.unprivileged_userns_clone = 1\n' \
  | sudo tee /etc/sysctl.d/99-ewe-userns.conf >/dev/null
sudo chmod 644 /etc/sysctl.d/99-ewe-userns.conf
sudo sysctl -w kernel.apparmor_restrict_unprivileged_userns=0 || true
sudo sysctl -w kernel.unprivileged_userns_clone=1 || true
```

Verify that unprivileged user namespaces work on the **target host**:

```sh
unshare -Urn true
```

### Install `rustup` for the `ewe-runner` user

Create the `ewe-runner` user (if absent) and install `rustup` into `/home/ewe-runner/.cargo/bin`:

```sh
id -u ewe-runner >/dev/null 2>&1 || sudo useradd --create-home --shell /bin/bash ewe-runner
sudo usermod -aG docker,kvm ewe-runner
sudo -u ewe-runner bash -c 'curl --proto "=https" --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain none'
```

Ensure every runner `systemd` unit exports `/home/ewe-runner/.cargo/bin` on `PATH` and sets the shared `sccache` cache variables:

```ini
Environment="PATH=/home/ewe-runner/.cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"
Environment="RUSTC_WRAPPER=/usr/bin/sccache"
Environment="SCCACHE_DIR=/var/cache/ewe-sccache"
Environment="SCCACHE_CACHE_SIZE=20G"
```

## Deploy `linux-runner-1` and `kvm-runner-1` as systemd services

Use short service names without an `ewe-` prefix (`linux-runner-1` and `kvm-runner-1`).
`ewe_sandbox deploy systemd` adds the `ewe-` prefix automatically and renders `ewe-linux-runner-1.service` and `ewe-kvm-runner-1.service`.

`ewe_sandbox deploy systemd` starts each unit immediately and waits until `systemd` reports `active`.
Because `run.sh` fails if `.runner` does not exist, configure `.runner` before the unit starts or deploy a `start-runner.sh` wrapper that runs `./config.sh --unattended` when `.runner` is absent.

### Prepare runner environment files on the target host

On the **target host**, create private `0600` environment files for both runners:

```sh
sudo install -d -m 0700 /etc/ewe
sudo install -m 0600 /dev/null /etc/ewe/linux-runner-1.env
sudo install -m 0600 /dev/null /etc/ewe/kvm-runner-1.env
```

Write `RUNNER_URL`, `RUNNER_TOKEN`, `RUNNER_NAME`, and `RUNNER_LABELS` into `/etc/ewe/linux-runner-1.env` (`RUNNER_NAME=ewe-linux-1`, `RUNNER_LABELS=ewe-linux`) and `/etc/ewe/kvm-runner-1.env` (`RUNNER_NAME=ewe-kvm-1`, `RUNNER_LABELS=ewe-kvm`).

### Bundle the runner with a `start-runner.sh` wrapper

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

If you prefer manual registration instead of the wrapper, unpack the archive on the target host and run `./config.sh` for each runner before `ewe_sandbox deploy systemd` starts the unit.

### Deploy `linux-runner-1` (`ewe-linux`)

Run this command from the **operator machine**. Replace `runner-host` with your registered host alias.

```sh
ewe_sandbox deploy systemd \
  --host runner-host \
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
  --env "RUSTC_WRAPPER=/usr/bin/sccache" \
  --env "SCCACHE_DIR=/var/cache/ewe-sccache" \
  --env "SCCACHE_CACHE_SIZE=20G" \
  --env-file /etc/ewe/linux-runner-1.env \
  --restart always
```

### Deploy `kvm-runner-1` (`ewe-kvm`)

Run this command from the **operator machine**:

```sh
ewe_sandbox deploy systemd \
  --host runner-host \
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
  --env "RUSTC_WRAPPER=/usr/bin/sccache" \
  --env "SCCACHE_DIR=/var/cache/ewe-sccache" \
  --env "SCCACHE_CACHE_SIZE=20G" \
  --env-file /etc/ewe/kvm-runner-1.env \
  --restart always
```

### Verify `online / idle` status

On the **target host**, confirm both services are active:

```sh
systemctl status ewe-linux-runner-1.service ewe-kvm-runner-1.service
```

From the **operator machine**, confirm both runners report `online` and `idle` in GitHub:

```sh
gh api "repos/ewe-studios/ewe_platform/actions/runners" \
  --jq '.runners[] | [.name, .status, (if .busy then "busy" else "idle" end), (.labels | map(.name) | join(","))] | @tsv'
```

Expected output:

```text
ewe-linux-1	online	idle	self-hosted,Linux,X64,ewe-linux
ewe-kvm-1	online	idle	self-hosted,Linux,X64,ewe-kvm
```

## How `ensure-runner` auto-starts and falls back

Workflows that use self-hosted runners start with a fast `ensure-runner` job on `ubuntu-latest`.

The `ensure-runner` job follows this decision flow:

1. Check that `GCP_WIF_PROVIDER`, `GCP_RUNNER_SA`, `GCP_RUNNER_VM`, and `GCP_RUNNER_ZONE` are non-empty.
2. Exchange the GitHub OIDC token for short-lived GCP credentials with `google-github-actions/auth@v2`.
3. Split `GCP_RUNNER_VM` on commas, trim spaces, and inspect every VM with `gcloud compute instances describe`.
4. If a VM status is `TERMINATED` or `STOPPED`, start that VM with `gcloud compute instances start --quiet`.
5. If a VM status is `STOPPING`, `STAGING`, or `PROVISIONING`, poll its status every `5` seconds for up to `60` seconds.
6. Start the VM if that poll ends in `TERMINATED` or `STOPPED`.
7. If a VM starts, poll up to `60` seconds until at least one VM reaches `RUNNING`.
8. Then wait `15` seconds for `systemd` runner registration.
9. If at least one VM is `RUNNING`, output `["self-hosted","linux","x64","ewe-linux"]` and `["self-hosted","linux","x64","ewe-kvm"]`.
10. If every VM fails to start, polling times out, or WIF variables are unset, keep `["ubuntu-latest"]`.

Downstream Linux jobs depend on `ensure-runner` and read `fromJSON(needs.ensure-runner.outputs.linux_runner)` or `fromJSON(needs.ensure-runner.outputs.kvm_runner)`.
GitHub-hosted jobs (`image`, `image-cuda`, `checks-passed`, `macos`, `macos-test`, `windows`, and `windows-test`) remain on GitHub-hosted runners.

## Verification evidence

- **Live host:** Ubuntu 24.04 GCP bare-metal runner host (documentation example address `203.0.113.10:5600`, Transmission Control Protocol (TCP) port `5600`).
- **Host provisioning:** `ewe_sandbox baremetal provision` migrated SSH to port `5600`, disabled password login, enabled UFW, verified `/dev/kvm` and `/dev/net/tun`, and activated Docker Engine.
- **Runner units:** `ewe-linux-runner-1.service` and `ewe-kvm-runner-1.service` ran on the target host and reported `online` and `idle` in GitHub.
- **Workflow validation:** `.github/workflows/sandbox-e2e.yaml` and `.github/workflows/check.yaml` passed YAML syntax validation with `ensure-runner` outputs wired to all self-hosted Linux and KVM jobs.

## Cleanup

To stop and remove both runners on the **target host** (`203.0.113.10:5600`):

```sh
sudo systemctl disable --now ewe-linux-runner-1.service ewe-kvm-runner-1.service
sudo rm -f /etc/systemd/system/ewe-linux-runner-1.service /etc/systemd/system/ewe-kvm-runner-1.service
sudo systemctl daemon-reload
sudo rm -rf /opt/ewe/linux-runner-1 /opt/ewe/kvm-runner-1 /etc/ewe/linux-runner-1.env /etc/ewe/kvm-runner-1.env
```

To remove the organization variables from the **operator machine**:

```sh
gh variable delete GCP_WIF_PROVIDER --org ewe-studios
gh variable delete GCP_RUNNER_SA --org ewe-studios
gh variable delete GCP_RUNNER_VM --org ewe-studios
gh variable delete GCP_RUNNER_ZONE --org ewe-studios
```
