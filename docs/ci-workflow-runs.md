# Continuous Integration Workflow Runs

This guide explains how to start, watch, and cancel Continuous Integration (CI) runs for `ewe-studios/ewe_platform`.

## Glossary

| Term | Meaning |
| --- | --- |
| CI | Continuous Integration. Automated checks that build and test workspace packages. |
| CLI | Command-Line Interface. A text tool that runs commands in a terminal. |
| Runner | A host machine that executes CI workflow jobs. |
| UI | User Interface. The visual web pages in a browser. |

## Prerequisites

You need the GitHub Command-Line Interface (CLI) tool `gh` for terminal commands.

You also need write access or Actions access to the `ewe-studios/ewe_platform` repository.

1. Check your GitHub authentication status in a terminal.

   ```sh
   gh auth status
   ```

2. Confirm that `gh` shows an active login with repository access.

3. Sign in with `gh auth login` if you do not have an active session.

## Trigger a Continuous Integration run in the GitHub Web User Interface (UI)

Manual workflow runs use `.github/workflows/check.yaml`.

The workflow name is **Audit: Checks & Tests**.

A manual run tests the packages that you select across Linux, macOS, and Windows.

1. Open the `ewe-studios/ewe_platform` repository in a web browser.

2. Select the **Actions** tab.

3. Select **Audit: Checks & Tests** in the workflow list.

4. Select **Run workflow**.

5. Select the target branch in the **Use workflow from** menu.

6. Enter `all` or comma-separated package names in the **Packages to test** field.

7. Select **Run workflow** to start the CI run.

## Trigger a Continuous Integration run with the GitHub CLI

Use `gh workflow run` to start **Audit: Checks & Tests** (`check.yaml`) from a terminal.

The `packages` input accepts `all` or a comma-separated list of package names.

### Full workspace run

This command tests all workspace packages across Linux, macOS, and Windows.

```sh
gh workflow run check.yaml --ref <branch> -f packages=all
```

Replace `<branch>` with your target branch name.

### Specific packages run

This command tests only the packages that you name.

```sh
gh workflow run check.yaml --ref <branch> -f packages="pkg_a,pkg_b"
```

Replace `<branch>` with your branch name and `pkg_a,pkg_b` with your package names.

## Watch runs and check self-hosted bare-metal runner status

Use these `gh` commands to list workflow runs, inspect logs, and check runner availability.

### List recent manual runs

This command shows the five most recent manual runs of `check.yaml`.

```sh
gh run list --workflow check.yaml --event workflow_dispatch --limit 5
```

### List active runs

This command shows up to 15 runs that currently execute in the repository.

```sh
gh run list --status in_progress --limit 15
```

### Check self-hosted bare-metal runner status

This command prints each registered runner name, online status, and busy state.

```sh
gh api repos/ewe-studios/ewe_platform/actions/runners --jq '.runners[] | [.name, .status, (if .busy then "busy" else "idle" end)] | @tsv'
```

### View or watch a specific run

Replace `<run-id>` with the numeric run identifier from `gh run list`.

This command shows a summary of the jobs and steps for one run.

```sh
gh run view <run-id>
```

This command streams live job progress until the run finishes.

```sh
gh run watch <run-id>
```

## Cancel a workflow run

Use this command to stop an active or queued workflow run.

```sh
gh run cancel <run-id>
```

Replace `<run-id>` with the numeric run identifier that you want to stop.
