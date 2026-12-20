# android_sync

Worktree: .worktrees/foundation_ui

Workbench: foundation_ui_platforms

## Assignment

Mac. Regenerate Android bindings and verify the Android sync check for the failed Android examples job.

## 1 · verifying

I built native-task from ee0f0bff3 in .artefacts/ci2663/android. I am checking Android bindings before regeneration.

## 2 · completed

I reproduced the DrawingCommand.kt failure on ee0f0bff3. I regenerated nine Kotlin files in the private archive. The patch passes git apply --check. The sync check and Android behaviour check pass. Gradle compiled both modules and passed all 25 core tests. I used a local wrapper to resolve the registry link for uniffi_bindgen. The coordinator owns delivery.

Evidence: .artefacts/ci2663/android.patch, android-before3.log, android-after3.log, android-gradle.log
