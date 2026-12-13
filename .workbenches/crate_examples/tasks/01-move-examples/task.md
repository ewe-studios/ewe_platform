---
id: task-01
status: pending
depends-on: []
blocks: []
checks: [inventory, workspace, packages, automation, gallery]
---

# Place examples inside their crates

## Outcome

Remove the root `examples/` directory and keep each example with its owner.
Continuous integration (CI) runs the same checks from the new locations.
A workspace groups Cargo packages. A manifest defines one package or workspace.

## Why this is not a story

This task changes repository paths. The applications keep their screens, controls and behavior.
Use the existing Gallery screen references for visual checks.

## Dependencies

Finish the Gallery database change before moving its files. Wait for active builds to finish.
No story depends on this move.

## Proposed destinations

Use `backends/<crate>/examples/<name>` unless the table gives a full crate path.
Keep each name. Split the web, template and llama-cpp groups into separate example directories.
Keep the testbed guide with its application.
The inventory includes a tracked Finder metadata file at `examples/template/.DS_Store`.
The proposal removes that metadata file with the root directory.

| Crate | Source below the root example directory |
| --- | --- |
| `foundation_ai_agentrpc` | `agent-rpc-web`, `cf-agent-rpc`, `cloud-run-agent` |
| `foundation_ai` | `cf-agent-loop`, `cf-cloud-provider` |
| `foundation_auth` | `cf-login-app` |
| `foundation_sandbox` | `cf-sandbox-demo`, `cf-sandbox-project`, `firecracker-sandbox-demo`, `sandbox-agent-demo` |
| `foundation_core` | `cf-valtron-counter` |
| `foundation_toolings` | `devbinary` |
| `foundation_ui` | `gpui` |
| `foundation_wasm` | `intro` |
| `infrastructure/llama-cpp` | `llama-cpp/{embeddings,mtmd,reranker,simple}` |
| `foundation_ui_native` | `mobile_starter`, `ui_gallery`, `ui_todo` with its task package |
| `foundation_platform` | `platform_android`, `platform_demo`, `platform_ios` |
| `crates/template-macro` | `template/{hello,multi_template}` |
| `foundation_testbed` | `testbed` with its guide and `tauri-app` |
| `foundation_ui_wire` | `wire_text_update` |
| `foundation_http` | `web/wello` |
| `foundation_wasm_ui` | `web/counter`, `todo` |

The proposed homes for standalone counters and starter applications follow their purpose.
They do not add a dependency on the parent crate.

The diagram shows how tools find each application after the move.

```mermaid
flowchart LR
  A[Root workspace] --> B[Explicit members]
  B --> C[Crate examples directory]
  D[Independent workspace] --> C
  E[Build and release checks] --> F[Manifest list]
  F --> C
```

## Steps

1. Record tracked files, file modes, package names, workspace roots, targets and existing failures before the move.
2. Check for local files and destination collisions. Preserve all unique files.
3. Move each group with its assets, lockfiles, scripts and nested packages.
4. Update root members and exclusions. Repair relative paths and inherited dependencies without merging separate workspaces.
5. Keep existing Cargo example targets. Exclude private scripts and application assets from parent release archives.
6. Replace the Cloudflare directory scan with six explicit manifests. Preserve the separate agent check and affected-package selection.
7. Update build scripts, workflows, release manifests, mobile tooling, deployment files, source includes and active guides.
8. Update sandbox instructions and guide links. Preserve historical specifications.
9. Run each affected build and test from the new path. Compare results against the baseline.
10. Remove the empty root directory. Do not leave a compatibility link.

## Checks

| Check | Command | Expected |
| --- | --- | --- |
| inventory | `git ls-files examples` and `test ! -e examples && test ! -L examples` | No entries or link. Match each application file against its destination. Verify the removal of the listed Finder metadata. |
| workspace | `cargo metadata --locked --format-version 1 --no-deps` | Verify package names and target kinds. Repeat with each independent manifest. |
| packages | `cargo package --list --allow-dirty -p <parent>` | Compare publishable parent contents before and after the move. |
| automation | `cargo test --locked -p foundation_ci` | Check six Cloudflare applications, affected paths and release commands. |
| gallery | `bash backends/foundation_ui_native/examples/ui_gallery/web/build.sh` | Serve both modes. Repeat the headless Gallery acceptance and performance checks. |

## Done when

- Every application file has one destination. The inventory records the removal of the listed Finder metadata.
- Active scripts and guides use the new paths.
- A fresh worker verifies each check. Record unavailable target hosts and keep unverified checks open.
- Update the progress and learning records. Verify the signed commit on the shared branch.

## Risks and rollback

Nested manifests can change Cargo membership. Compare metadata and package lists before delivery.
Revert only the verified move commit to restore paths and build configuration together.
