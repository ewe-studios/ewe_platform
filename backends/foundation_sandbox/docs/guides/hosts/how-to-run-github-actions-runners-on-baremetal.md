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

Run these five steps from the **operator machine**. Replace `PROJECT_ID`, `PROJECT_NUMBER`, `VM_NAME`, and `VM_ZONE` with your GCP values.

```sh
export PROJECT_ID="your-gcp-project-id"
export PROJECT_NUMBER="$(gcloud projects describe "$PROJECT_ID" --format='value(projectNumber)')"
export VM_NAME="ewe-baremetal-runner"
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
  --attribute-mapping="google.subject=assertion.sub,attribute.repository_owner=assertion.repository_owner,attribute.repository=assertion.repository" \
  --attribute-condition="assertion.repository_owner == 'ewe-studios'"
```

### Step 3: Create the `gh-runner-starter` service account

Create a dedicated service account and grant `roles/compute.instanceAdmin.v1` so workflows can inspect and start the runner Virtual Machine (VM):

```sh
gcloud iam service-accounts create "gh-runner-starter" \
  --project="$PROJECT_ID" \
  --display-name="GitHub Actions Runner Starter"

gcloud projects add-iam-policy-binding "$PROJECT_ID" \
  --member="serviceAccount:gh-runner-starter@${PROJECT_ID}.iam.gserviceaccount.com" \
  --role="roles/compute.instanceAdmin.v1"
```

### Step 4: Bind the organization principal to the service account

Grant Identity and Access Management (IAM) impersonation permission to the `ewe-studios` pool principal set:

```sh
gcloud iam service-accounts add-iam-policy-binding \
  "gh-runner-starter@${PROJECT_ID}.iam.gserviceaccount.com" \
  --project="$PROJECT_ID" \
  --role="roles/iam.workloadIdentityUser" \
  --member="principalSet://iam.googleapis.com/projects/${PROJECT_NUMBER}/locations/global/workloadIdentityPools/github-actions/attribute.repository_owner/ewe-studios"
```

### Step 5: Set the four GitHub organization variables

Store the provider path, service account email, VM name, and zone as organization variables visible to all repositories:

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

## Deploy `ewe-linux-1` and `ewe-kvm-1` as systemd services

Register two runner directories on the host: `ewe-linux-1` with label `ewe-linux` and `ewe-kvm-1` with label `ewe-kvm`.
Then deploy both runners as managed `systemd` units with `ewe_sandbox deploy systemd`.

### Prepare runner environment files on the target host

On the **target host**, create private `0600` environment files for both runners:

```sh
sudo install -d -m 0700 /etc/ewe
sudo install -m 0600 /dev/null /etc/ewe/ewe-linux-1.env
sudo install -m 0600 /dev/null /etc/ewe/ewe-kvm-1.env
```

### Deploy `ewe-linux-1` (`ewe-linux`)

Run this command from the **operator machine**. Replace `runner-host` with your registered host alias.

```sh
ewe_sandbox deploy systemd \
  --host runner-host \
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

### Deploy `ewe-kvm-1` (`ewe-kvm`)

Run this command from the **operator machine**:

```sh
ewe_sandbox deploy systemd \
  --host runner-host \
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

### Register and verify `online / idle` status

On the **target host**, configure each runner once under `/opt/ewe/ewe-linux-1/current` (`--labels ewe-linux`) and `/opt/ewe/ewe-kvm-1/current` (`--labels ewe-kvm`).
Restart both services and confirm they are active:

```sh
sudo systemctl restart ewe-ewe-linux-1.service ewe-ewe-kvm-1.service
systemctl status ewe-ewe-linux-1.service ewe-ewe-kvm-1.service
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

Both `.github/workflows/check.yaml` and `.github/workflows/sandbox-e2e.yaml` start with a fast `ensure-runner` job on `ubuntu-latest`.

The `ensure-runner` job follows this decision flow:

1. Check that `GCP_WIF_PROVIDER`, `GCP_RUNNER_SA`, `GCP_RUNNER_VM`, and `GCP_RUNNER_ZONE` are non-empty.
2. Exchange the GitHub OIDC token for short-lived GCP credentials with `google-github-actions/auth@v2`.
3. Query the GCP Spot VM status with `gcloud compute instances describe`.
4. If the status is `RUNNING`, output `["self-hosted","linux","x64","ewe-linux"]` and `["self-hosted","linux","x64","ewe-kvm"]`.
5. If the status is `TERMINATED` or `STOPPED`, run `gcloud compute instances start` and wait `25` seconds for the `systemd` runners to connect.
6. If `gcloud compute instances start` fails because of a GCP Spot stockout, or if WIF variables are unset, keep the default `["ubuntu-latest"]` outputs.

Downstream Linux jobs depend on `ensure-runner` and read `fromJSON(needs.ensure-runner.outputs.linux_runner)` or `fromJSON(needs.ensure-runner.outputs.kvm_runner)`.
GitHub-hosted jobs (`image`, `image-cuda`, `macos`, `macos-test`, `windows`, and `windows-test`) remain on GitHub-hosted runners.

## Verification evidence

- **Live host:** Ubuntu 24.04 GCP bare-metal runner host at `35.209.59.195:5600` (Transmission Control Protocol (TCP) port `5600`).
- **Host provisioning:** `ewe_sandbox baremetal provision` migrated SSH to port `5600`, disabled password login, enabled UFW, verified `/dev/kvm` and `/dev/net/tun`, and activated Docker Engine.
- **Runner units:** `ewe-ewe-linux-1.service` and `ewe-ewe-kvm-1.service` ran on `35.209.59.195:5600` and reported `online` and `idle` in GitHub.
- **Workflow validation:** `.github/workflows/sandbox-e2e.yaml` and `.github/workflows/check.yaml` passed YAML syntax validation with `ensure-runner` outputs wired to all self-hosted Linux and KVM jobs.

## Cleanup

To stop and remove both runners on the **target host** (`35.209.59.195:5600`):

```sh
sudo systemctl disable --now ewe-ewe-linux-1.service ewe-ewe-kvm-1.service
sudo rm -f /etc/systemd/system/ewe-ewe-linux-1.service /etc/systemd/system/ewe-ewe-kvm-1.service
sudo systemctl daemon-reload
sudo rm -rf /opt/ewe/ewe-linux-1 /opt/ewe/ewe-kvm-1 /etc/ewe/ewe-linux-1.env /etc/ewe/ewe-kvm-1.env
```

To remove the organization variables from the **operator machine**:

```sh
gh variable delete GCP_WIF_PROVIDER --org ewe-studios
gh variable delete GCP_RUNNER_SA --org ewe-studios
gh variable delete GCP_RUNNER_VM --org ewe-studios
gh variable delete GCP_RUNNER_ZONE --org ewe-studios
```
