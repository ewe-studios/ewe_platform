---
feature: "native-package-releases"
description: "Release Swift and Kotlin libraries from ewe_platform. Test starter applications against the published packages."
status: "complete"
depends_on: ["13", "14", "15", "16", "17", "21", "22"]
---

# Feature 19. Native package releases and starter applications

## Monorepo layout and example applications

The monorepo contains both libraries and four todo apps. The release workflow uses the same source commit for both packages.

1. Build the [iOS library](../21-mobile-ios-package/feature.md) from `mobile/ios/`.
   Build the [Android library](../22-mobile-android-package/feature.md) from `mobile/android/`.
   Keep the consumer apps under `examples/`. Verify the import before removing any old checkout.
2. Update build scripts, release inputs, fixture checks, workflows and READMEs to use these paths from a clean checkout.
   Build all native artifacts from the same monorepo commit. Keep the server and shared actions under `examples/ui_todo/`.
3. Keep package installation available to external applications. Publish the Android modules from the monorepo to Maven Central.
   Expose the Swift package through a root `Package.swift` in `ewe_platform`. Reference the staged Apple archive by URL and checksum.
   Record the source commit and verify both starters without access to the source checkout.
4. Use a native navigation title and toolbar Add button in the iOS todo screen.
   Use a segmented filter, inset list rows, completion controls, swipe to delete with confirmation, and a count below the rows.
   Use a sheet with a labeled title field, Cancel and Add. Support Dynamic Type, VoiceOver and dark mode.
   Bind each control to its rendered node and existing Rust action. Keep one task list and one action registry.
   Map presentation roles through the Swift renderer. Identify controls by role, independent of labels and generated node numbers.
5. Run Swift package tests and Android tests. Build both starter applications using the new paths.
   Exercise both todo apps on each platform. Run Todo On Device with the server stopped.
   Compare screenshots with the design and check large text. Run the Android todo smoke test for shared frame changes.

The [current simulator screenshot](design/todo-before.png) shows the compact controls and detached count.
The [proposed iPhone layout](design/todo-proposal.html) shows the toolbar, filters, task rows and count.

## Glossary

| Term | Meaning |
|---|---|
| Monorepo | The ewe_platform repository that owns the Rust core, wire schema and release workflow. |
| Swift Package Manager (SwiftPM) | The tool that resolves the iOS library from its tagged source repository. |
| XCFramework | An Apple bundle that contains native libraries for devices and simulators. |
| Android Archive (AAR) | An Android library archive that can include resources and compiled native libraries. |
| Maven coordinate | The group, artifact name and version that identify a published module. |
| Digest | A checksum that identifies the exact bytes of a file. |

## Story and ownership

An application developer starts from an iOS or Android template. One remote package dependency supplies the renderer and native runtime.
The developer can build the app without a Rust installation or a checkout of any library source.

| Path in ewe_platform | Contents |
|---|---|
| `mobile/ios/` | Reusable Swift controls, renderer, bindings and tests |
| `mobile/android/` | Reusable Compose controls, renderer, bindings and tests |
| `examples/ui_todo/{ios,android}/` | Independent `todo_server/` and `todo_on_device/` apps with application-specific bindings |
| `examples/mobile_starter/{ios,android}/` | Package-only consumers |
| `examples/ui_todo/` | Shared Rust actions, native bridge and example server |
| `Package.swift` | Public package entry point with target paths into the mobile/ios tree |

Feature 13 generates bindings into a specified build directory. Package builds take the generated bindings and native libraries from the same Rust revision.
The packaged bindings, test fixtures and application sources have separate build inputs. Applications receive only runtime dependencies.
A local source override is an explicit maintainer option. A new app uses published dependencies by default.

## Release contract

Use one semantic version for the Rust native artifacts, Swift package, Kotlin modules and starter references.
Track native releases independently of the monorepo's existing binary and crate tags.

| Destination | Release identity and contents |
|---|---|
| Monorepo GitHub Release | Tag `native-ui-vX.Y.Z`. Attach the zipped XCFramework, Android publication archives and a checksummed release manifest. |
| Monorepo Swift package | Tag `X.Y.Z` on the checksum-bearing release commit. The root manifest exposes `EweUI` and references the GitHub Release archive. |
| Swift Package Index | Submit the monorepo package URL after its first semantic version tag. |
| Maven Central | Publish the core, binding and renderer modules under a verified namespace. The renderer declares both dependencies for consumers. |

The native release manifest records the monorepo build revision, the schema version, the tool versions, the Maven coordinates and each artifact digest.
Record the final Swift tag revision in the manifest after creating its checksum-bearing package manifest.
Keep the native source revision used for compilation separately if the final Swift commit updates only release metadata.

```mermaid
flowchart LR
  Rust["Rust revision and schema"] --> Apple["iOS device and simulator build"]
  Rust --> Android["Android native build"]
  Swift["Swift library sources"] --> Apple
  Kotlin["Kotlin library sources"] --> Android
  Apple --> GH["Monorepo GitHub Release"]
  Android --> GH
  GH --> SPM["Tagged Swift package"]
  Android --> Central["Maven Central"]
  SPM --> IOS["Clean iOS template"]
  Central --> App["Clean Android template"]
```

Each template builds from a published version of the same native release.

## Monorepo candidate

The preparation command staged version `0.1.0` from commit `8c5243b26` in `target/native-ui/mobile-release-preview/`.
Its manifest records the source revision, Swift checksum commit and both archive digests.
Public installation requires a signed release and a verified Maven namespace.

## Earlier local candidate

Version `0.1.0` builds from the three revisions in the release record.
The Swift starter consumes `EweUI`. The Kotlin starter resolves `io.github.ewe-studios:ewe-ui:0.1.0` from staging.
The release workflow verifies both applications and checks their visible response to a remote action.
Build a new candidate from the monorepo before publication.
[Release procedure](../../../../../scripts/ui_native/release/README.md)

## Build and publication

1. Add `release/native-ui.toml` to the monorepo. Record the version, monorepo address, build revision, module names and target architectures.
2. Build from one clean monorepo checkout. Use the pinned tools from feature 17.
3. Build the Swift wrapper and the Rust library for an iOS device and the supported simulator architectures. Assemble the XCFramework and compute its archive checksum.
4. Publish the Kotlin core as a Java archive. Publish binding and renderer modules as AAR files. Include native libraries for ARM64 and x86-64 in the binding.
5. Generate Maven module metadata and project descriptors with transitive dependencies. Attach sources, documentation, signatures and required checksums.
6. Stage the Maven deployment and a draft GitHub Release. Validate package contents and run the template tests against temporary release endpoints.
7. Use a protected release job to publish the GitHub assets, monorepo release tags, and Maven deployment. Keep publication behind the release environment approval.
8. Resolve the published version in each clean template. Record the final revisions, artifact digests and install coordinates on the GitHub Release.
9. Submit the monorepo Swift package to Swift Package Index once. Index processing can finish after SwiftPM installation is available.

The workflow accepts a native release tag or a manual preview. The existing `v*` binary release workflow keeps its own triggers.
Preview jobs build and verify artifacts without repository write permissions. Release jobs serialize attempts for the same version.
On retry, compare each remote tag, digest and Maven deployment state with the saved release inputs.
Resume missing steps when the inputs match. Stop on a different digest or revision. Fix a published defect in a new version.
Advance the default template version only after both public installs pass.

### Publication identity

Use the registrar GitHub App credentials that the Rust crate release workflow uses.
After the native task build, mint an installation token for only the current repository.
Request Contents write permission. GitHub requires push access to see draft releases.
Pass the token to the signing task so retries can download an existing signed asset.
After the signed artifact upload, mint a fresh token for the publication task.
Each token expires after one hour. The publication task allows 30 minutes for Maven Central polling by default.
Keep the workflow token read-only. Stop if the installation token cannot be created.
Keep the signed candidate for a retry if the token expires after a partial publication.
Apply this change only to a new source revision. Preview that revision and obtain owner approval before tagging it.
The existing design screenshots describe the same starter screens. The publication identity does not change those screens.
[Native workflow](../../../../../.github/workflows/native-ui-release.yml) · [Rust crate release workflow](../../../../../.github/workflows/release-plz.yaml) · [Draft release visibility](https://docs.github.com/en/rest/releases/releases#list-releases)

## Template contract

The iOS starter adds the Swift package by repository URL and exact version. It imports `EweUI`.
The Android starter uses `google()` and `mavenCentral()` and declares one renderer coordinate. These identifiers illustrate the proposed names.

```swift
.package(url: "https://github.com/ewe-studios/ewe_platform.git", exact: "1.0.0")
```

```kotlin
implementation("io.github.ewe-studios:ewe-ui:1.0.0")
```

Use the actual approved version and verified Maven namespace in the released templates.
Each starter renders a screen and calls one Rust-backed action. Keep application setup independent of generator scripts and local source paths.

## README task

- [x] Update the README for the release tools and for each native package and starter.
  Show how to build a preview and how to install an exact version in each starter.
  Include package generation and the fixture checks that apply to each package.

The [updated iPhone screen](design/todo-after.png) shows the native list and toolbar.
The [dark appearance screenshot](design/todo-dark-large-text.png) shows the same screen with accessibility text sizes.

## Local verification

The package-only starters ran on an iPhone 18 Pro simulator and an Android 36 emulator.
Each starter showed zero todos. A second client added a todo. Refresh then displayed one.
The clean starter builds used local release artifacts. Public dependency resolution requires the first release.

## Verification and completion

| Scenario | Evidence required |
|---|---|
| Prepare a candidate | The native sources resolve to one monorepo build commit. Both builds use the same native core and schema. |
| Inspect the artifacts | The XCFramework contains device and simulator variants. The Android archives contain the declared native libraries and dependency metadata. |
| Consume Swift | In a clean directory, resolve the public URL with Xcode, build for a device, and run the starter on a simulator. |
| Consume Kotlin | With empty Gradle caches, build the starter from Maven Central. Run its native action on an emulator. |
| Detect a hidden local dependency | Run the template jobs with only the starter present. Reject local paths, composite builds and copied library directories. |
| Recover from partial publication | Interrupt after publishing one destination. A retry completes the other destinations and preserves published files. |
| Detect a conflict | Supply a different source revision for an existing release. The job fails before replacing an artifact or moving a tag. |
| Update a starter | Change only the package version. Both starters resolve the replacement and pass the same runtime checks. |
| Use the release app identity | The protected job uses current repository tokens with Contents write. Token creation failure stops publication. |
| Follow the README instructions | Build a preview and both starter examples from the documented commands. Run the documented generation and fixture checks. |

- [x] The release, package and starter README examples and validation commands pass.
  The local candidate and the hosted public runs verify their respective inputs.
  [Hosted public verification](https://github.com/ewe-studios/ewe_platform/actions/runs/46265566561)

The native task command provides the release entry points. The commands use the release configuration and candidate record.

```sh
native-task task run native:release:prepare --config release/native-ui.toml --output dist/native-ui
native-task task run native:release:verify --candidate dist/native-ui --templates both
native-task task run native:release:publish --candidate /path/to/signed-candidate --resume
```

The prepare command builds a candidate and records its inputs. The verify command tests the consumer applications.
The publish command verifies the candidate digest before each public write. A manual preview runs the first two commands.
The first release requires repository write access, a verified Maven namespace, signing credentials and Central publishing credentials.

SwiftPM supports checksummed binary targets. Swift Package Index accepts public repositories with a root manifest and a semantic release tag.
[Apple binary distribution](https://developer.apple.com/documentation/xcode/distributing-binary-frameworks-as-swift-packages) · [Swift Package Index submission](https://swiftpackageindex.com/add-a-package)

Android documents Maven publication for libraries. Maven Central defines the required publication files and metadata.
[Android library publication](https://developer.android.com/build/publish-library/upload-library) · [Maven Central requirements](https://central.sonatype.org/publish/requirements/)


## Crate archive prerequisite

The migration fixture uses a path-only development dependency on the database crate.
Cargo removes this dependency from the published macro package.
Run the workspace cycle check, the locked migration fixture, and the macro archive check.
[Publication cycle issue](https://github.com/ewe-studios/ewe_platform/issues/1196)

## Resume the approved 0.1.2 draft

Use the signed artifact from the approved tag run. Keep the Git tag and candidate files fixed.
The publisher uses a draft-aware lookup. It checks existing asset digests and the Central upload marker before transfer.
The recovery workflow pins one source revision, run, artifact, and artifact digest.
On master, dispatch **Recover approved Native UI 0.1.2**. The protected release environment must approve the job.
The workflow uses the existing release identity and Central credentials.
It verifies the signed files with the pinned public certificate. Only the normal sign job uses the private key.
After publication, two jobs use the approved source to verify public package resolution and run both starters.

Verify that a tag endpoint that returns 404 can coexist with a draft that the release list returns.
Verify that absence and other lookup failures retain their existing behavior.
Verify that the recovery job rejects changed source, artifact, and candidate metadata before publication.
[Issue 1267](https://github.com/ewe-studios/ewe_platform/issues/1267)

## Register public starter checks in the native framework

The native framework owns both public starter commands and their execution.
The repository runner and the standalone native runner use the same release task set.
This change affects command registration and execution. It has no screen design changes.

- Register `native:release:test-ios-starter` and `native:release:test-android-starter` in `foundation_ui_native::tasks::release_set`.
- Preserve command names, arguments, exit results, and existing Todo aliases.
- Remove duplicate starter registrations and command forwarding through the Todo task executable.
- Reuse shared device operations. Keep starter assertions and application fixtures with their respective examples.
- Keep application-specific compatibility commands separate from framework release registration.
- Test the framework registry directly and check both runner entry points for duplicate or missing commands.
- Run the existing starter fixtures. Verify that the release commands can run without the Todo task manifest.

### Proposed mobile library location

Move the Android and Apple library source trees from `mobile/` to `backends/mobile/`.
The generator reads its embedded starter templates from `backends/foundation_ui_project/templates/`.
The release checks use the applications in `examples/mobile_starter/`.
This directory change has no screen design changes.

1. Assign one worker after the current release worker commits its changes to the affected files.
2. Move the tracked library sources and tests. Exclude local build output.
3. Update the root Swift manifest, Gradle paths, release tasks, build scripts, and active documentation.
4. Check package archive contents, package names, version declarations, and the paths that select tests in continuous integration.
5. Run the Apple library tests and Android library tests from the new locations.
6. Build both starter applications through the existing native release commands.
7. Verify that a clean checkout can build both library packages using the documented commands.

### Swift distribution trial for Xcode

Keep the existing Swift tag and its signed binary unchanged.
Generate a package-only release commit in this repository for the next approved Swift release.
Give that commit a new exact semantic version tag.
Keep Swift development sources on the normal development branch.

1. Export `Package.swift`, the required Swift and bridge sources, and their license files.
2. Reference the versioned release binary by its URL and checksum.
3. Keep the public Swift dependencies. Exclude development tools and all Git submodules.
4. Let the generated Xcode project select the package URL and exact version from its Swift settings.
5. Verify the release tree from an empty cache with default Git settings.
6. Resolve packages with Xcode using default Git settings. Build and launch the generated application.
7. Verify the resolved revision and binary checksum. Run the same checks with the framework command.

The alternative moves development tool submodules behind an explicit bootstrap command.
That option needs a separate review of the development and release build dependencies.

```mermaid
flowchart LR
    Source[Swift and bridge sources] --> Tree[Package-only release commit]
    Framework[Signed framework URL and checksum] --> Tree
    Tree --> Tag[Exact Swift release tag]
    Tag --> App[Generated Xcode project]
```

The release tag selects the package source. Its manifest selects the signed framework.
The owner approves one public prerelease trial in this repository.
The trial tag uses the published 0.1.2 sources, resources, public dependencies, and signed framework.
The generated trial tree has no parent commit, tool submodules, or Git links.
Measure Git object storage, checkout files, and binary download size separately.
Record whether resolution contacts any tool or private repository.
Use the empty `ewe-studios/ewe_ui_mobile` repository only if the same-repository distribution fails.
Owner approval is required for a production tag or a change to the default starter pin.

#### Trial result

Xcode 27.2 resolves `0.1.2-ewe-swift-trial.1` from the public repository with default Git settings.
The resolver starts with empty project directories and disables the shared repository cache.
The exact revision is `6fb09203c52f3aa184a7de1a19ed8f447121be44`.
The package contains 77 tracked files and 740,691 file bytes. The tree has no Git links.
The Swift source and manifest match the published Swift 0.1.2 source revision.
The Git mirror receives a 243,485,960-byte pack with 161,784 objects.
The separate signed binary download is 244,597,827 bytes.
The resolver fetches the public FlatBuffers dependency. It records no tool or private repository fetch.
Xcode builds the starter for iPhone 17 with iOS 27.0. The simulator installs and launches the app.
The example shows its reconnect screen because this trial has no local application server.
The owner accepts the clean command-line resolve, build, and simulator launch as the integration check.
The trial does not exercise the graphical menu path. That path needs no separate acceptance run.
[Trial tag](https://github.com/ewe-studios/ewe_platform/tree/0.1.2-ewe-swift-trial.1)

#### Resolve the existing Swift 0.1.2 package from the shell

Run from the project directory. Use a new package directory for a clean checkout.
Apply these settings only to commands that resolve the existing monorepo package.
Use the same command with `build` in place of `-resolvePackageDependencies` to build.

```bash
package_dir=$(mktemp -d)
env GIT_CONFIG_COUNT=5 \
  GIT_CONFIG_KEY_0=submodule.tools/dawn.update GIT_CONFIG_VALUE_0=none \
  GIT_CONFIG_KEY_1=submodule.tools/emsdk.update GIT_CONFIG_VALUE_1=none \
  GIT_CONFIG_KEY_2=submodule.tools/llama.cpp.update GIT_CONFIG_VALUE_2=none \
  GIT_CONFIG_KEY_3=submodule.tools/whisper.cpp.update GIT_CONFIG_VALUE_3=none \
  GIT_CONFIG_KEY_4=submodule..agents.update GIT_CONFIG_VALUE_4=none \
  xcodebuild -scmProvider system -resolvePackageDependencies \
    -project App.xcodeproj -scheme App \
    -disablePackageRepositoryCache \
    -clonedSourcePackagesDirPath "$package_dir"
```

The Xcode graphical interface starts without these command settings.
The trial package tree tests whether Xcode can resolve without them.

## Verify the public 0.1.2 packages again

The protected recovery publishes the approved candidate and starts the public checks.
To run just those checks, dispatch **Verify public Native UI 0.1.2** on master.
The verification workflow reads the approved artifact and resolves the published packages.
It uses no release credentials.
[Public release](https://github.com/ewe-studios/ewe_platform/releases/tag/native-ui-v0.1.2) · [Recovery run](https://github.com/ewe-studios/ewe_platform/actions/runs/46159654050)
