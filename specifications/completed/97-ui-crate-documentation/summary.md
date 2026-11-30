# Specification 97 handoff

Updated 30 November 2026. This page records the completed work and related issues.

## Workspace and approval

- Repository `ewe-studios/ewe_platform`.
- Worktree `/Volumes/Outside/Dev/ewe_platform/.worktrees/ui-crate-documentation`.
- Branch `docs/spec97-ui-crate-manuals`. [Implementation pull request 1441](https://github.com/ewe-studios/ewe_platform/pull/1441)
- Archived path `specifications/completed/97-ui-crate-documentation`. Read [requirements](requirements.md), [progress](progress.md), and [verification](VERIFICATION.md).
- The owner approved the plan and manuals on 30 November 2026. The owner approved first-use examples, deeper readme links, and removal of separate internals pages.
- The plan merged in [pull request 1438](https://github.com/ewe-studios/ewe_platform/pull/1438).

## Status

- Feature 01 is complete. All 14 packages have a worked operation and a source link. [Direct-use audit](VERIFICATION.md#direct-use-audit)
- Feature 02 is complete with four of four tasks. Both features and all eight delivery tasks are complete.
- The web browser shows `0` and then `1`. Named update, missing receipt recovery, and local task checks pass.
- The Android application on the application programming interface (API) level 36 emulator passes both checkout paths.
  The server screen shows `0` until Refresh shows `1`. The on-device screen shows `0` until Increment shows `1`.
- The iPhone 17 simulator with iOS 27.0 shows `1`. The count becomes `2` after Refresh.
- The on-device iOS starter shows `0` with the Todo server stopped. The count becomes `1` after Increment.
  The simulator build selects LLVM after Cranelift rejects the target. [Issue 1458](https://github.com/ewe-studios/ewe_platform/issues/1458)
- The public registry lacks `foundation_resources` version `0.2.0`. All four public mobile builds stop before packaging.
  The owner accepts the checkout results as final. [Issue 1440](https://github.com/ewe-studios/ewe_platform/issues/1440) tracks crate publication.

## Work owners and evidence

| Worker | Work |
| --- | --- |
| `/root` | Get owner decisions and review the delivery. |
| `/root/crate_docs_spec` | Maintain four manuals, review the 14 packages, update the specification, and push the closeout. |
| `/root/resource_core` | Maintain seven shared crate manuals and verify mobile builds and simulator actions. |
| `/root/resource_apps` | Maintain HTTP, ConnectRPC, and graphics manuals. Verify the component form, hardware compute, and the isolated Todo receipt failure. |

The device files are under `/Volumes/Outside/tmp/ewe-spec97-mobile-local.QKzJ5A`.
The Android results are in `android-remote-refresh.log`, `android-local-device.log`, and the four zero and one screen dumps.
The iOS server result is in `FieldNotesRemote-ios-verified.log`, `FieldNotesRemote-ios-launch.log`, and `FieldNotesRemote-ios-visible.txt`.
The iOS Refresh evidence is in `ios-server-refresh.log` and `ios-server-refresh.xcresult`.
The iOS on-device evidence is in `FieldNotesLocal-ios-llvm.log`, `ios-local-increment.log`, and the matching screen test result.
The initial Cranelift failure is in `FieldNotesLocal-ios-build.log`.
The isolated Todo receipt logs are under `/Volumes/Outside/tmp/ewe-spec97-todo-receipt.wTRpmn`.
The recorded evidence confirms the server build and start after receipt preparation.

## Related follow-up

The checkout exercises pass on all documented starter hosts. [Issue 1440](https://github.com/ewe-studios/ewe_platform/issues/1440) tracks crate publication.
Read the [completion report](REPORT.md) and [implementation pull request](https://github.com/ewe-studios/ewe_platform/pull/1441).

Use the shared Mac Cargo target at `/Volumes/Outside/cargo-target`. Wait for its lock.
Use the `uat` profile for workspace checks. Keep the generated app's build profile where the guide specifies it.
Reuse the verified Swift 0.1.2 release cache if the iOS package download stalls. Do not change the Cargo target.

## Separate work

- The Linux preload audit is merged in [pull request 1437](https://github.com/ewe-studios/ewe_platform/pull/1437).
- The platform introduction is merged in [pull request 1442](https://github.com/ewe-studios/ewe_platform/pull/1442).
- The public resource package release remains open. [Issue 1440](https://github.com/ewe-studios/ewe_platform/issues/1440)
- Keyboard Space behavior in component tabs remains open. The guide uses Enter. [Issue 1450](https://github.com/ewe-studios/ewe_platform/issues/1450)
