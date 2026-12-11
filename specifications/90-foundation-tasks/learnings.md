# Specification 90 learnings

## Acceptance evidence scopes

The generated application checks cover three distinct paths.
Fresh public dependency resolution covers the on-device Rust targets.
Earlier simulator and emulator runs prove that the local on-device applications launch and increment.
The fresh public server applications prove that both native hosts reach the configured endpoint.
Use these results for their separate acceptance cases.

The five feature plans have evidence. Specification 96 owns the native Windows process gate.

## Release and guest migration evidence

Cargo metadata confirms that the seven default release packages and two optional CUDA packages have executable targets.
An earlier hosted release failed when its copy step looked for a fixed executable path.
The current archive test uses the executable paths that Cargo reports and checks the archive checksum.

The guest workflow installs its task runner on the host.
The guest uses its preinstalled shell for remote commands.
A fresh local host install exposes both guest task commands outside the repository.
The local SSH fixtures check command and runner behavior. A fresh macOS guest still needs its own check.
The first combined run finds dependency archives and separate metadata files. Rustdoc still reports missing crates.
The later isolated Rustdoc run passes for both crates.
The integration tests pass before Rustdoc starts. [Issue 1394](https://github.com/ewe-studios/ewe_platform/issues/1394)

The old WebAssembly aliases select removed fixtures. The current build and test entries have different outputs.
The publishing task rejects removed package names before it calls Cargo publish.
The Google Cloud wrappers propagate input validation errors before they change files.
Google Discovery uses a distinct expanded path for each operation. Multiple methods can share one resource-name template.
Use the expanded path to identify the operation. Keep the original template for the request.
The unversioned Developer Knowledge input contained a server error. The versioned Discovery endpoint returns the four methods.
[Google Developer Knowledge reference](https://developers.google.com/knowledge/reference/rest)
[Current caller review](migration.md#remaining-caller-changes)

A browser build script compiles WebAssembly in its own Cargo target root.
Moving the child Cargo command into the parent target can make it wait for its parent.
The application task performs browser compilation before the host Cargo invocation.
The host stages a verified receipt after preparation. It holds no browser producer lock.
The local registry makes the renamed module available in debug and release.
An invalid module name leaves the prior dist tree unchanged.
The published Native UI crate exchanges values from context 0.0.4.
Resources from the new workspace use context 0.0.5. Cargo treats those value types as different.
A new resource compatibility series keeps the older native runtime's dependency in its original range.
The native starter selects the context version that matches its runtime.
Cargo NDK 4.1.2 can build a mixed library and fail to copy the shared object.
The wrapper consumes Cargo's artifact messages and its environment report omits the linker inputs.
Read its toolchain environment. Pass the reported Clang path and target flag to the launcher.
Build each Android architecture directly with Cargo.
[Cargo NDK 4.1.2 linker launcher](https://github.com/bbqsrc/cargo-ndk/blob/v4.1.2/src/bin/cargo-ndk.rs)
A shared lock keeps concurrent native preparation from copying another project's named output.
Compare the Android package libraries against Cargo's output for both architectures.
Compare the title inside each native package against the original asset.
These checks cover the normal Gradle and Xcode package commands for the generated on-device starter.
[Shared target proposal](migration.md#proposed-shared-cargo-target-for-application-builds)

The repository Todo task already selects Cargo's library target.
The shared Android command also selects it when it reads Cargo artifact messages.
Preserve the caller's library selection and pass one selector to Cargo for each architecture.
[Android task regression](https://github.com/ewe-studios/ewe_platform/issues/1411)

Write dependency paths as Tom's Obvious, Minimal Language (TOML) strings in the external test fixture.
TOML quoting preserves backslashes and spaces when Cargo reads the fixture.
Keep receipt generation separate from the prepared file copy step.

The Android and iPhone device tasks build the same two Todo host executables.
The default Todo features require the prepared browser files.
Run browser preparation before either host build. Skip preparation when both executable overrides are set.
[Todo device preparation issue](https://github.com/ewe-studios/ewe_platform/issues/1423)

## 2026-11-22

Cargo builds the current command as `ewe_platform`. Its help text uses `platform`.
The release workflow packages each executable target that Cargo reports.
The Makefile also names the current executable directly.
These callers require the compatibility entry. Both executable names can share one source.
[Manifest](../../bin/platform/Cargo.toml) · [Release workflow](../../.github/workflows/release.yaml) · [Makefile](../../Makefile)

The WebAssembly build and bundle commands already delegate to package libraries.
Each library can expose its existing operations through a Rust task set.
[Build adapter](../../bin/platform/src/wasm_bins/mod.rs) · [Bundle adapter](../../bin/platform/src/wasm_bundle/mod.rs)

The deployment package also supplies a standalone command.
Its separate entry demonstrates why a package needs control over runtime setup.
[Deployment entry](../../backends/foundation_deployment_platform/src/bin/testbed.rs)

The command table omitted `gen_api normalize`. The current parser registers it, so both invocation forms retain it.
The old platform handlers already parse each command's arguments. The adapter reuses the same command definition and calls the same leaf.
The build helper records directory dependencies because file dependencies alone cannot detect added files.

An upload can reach Maven Central before the client receives its deployment identifier.
A durable attempt record prevents a retry from starting a second upload.
A matching receipt allows the task to continue.
The fake registry reproduces both cases.

Unix assigns each child to a new process group at launch.
Windows starts the child suspended, assigns its job, and resumes the primary thread.
Both mechanisms let the process backend stop descendants as part of cancellation.

A local attempt record does not survive a fresh continuous integration (CI) runner.
The draft release stores a matching attempt asset before the Central upload.
The fake registry test deletes the local record to verify that the next runner still stops.

Valtron can provide one background worker. It cannot block that worker on one pipe while a second pipe fills.
The replacement uses Valtron to schedule child startup.
The child supervisor owns independent operating system workers for the blocking pipes and the child wait.
The native signal task cancels the command through Valtron.
Review wakeups, sink failure, and completion ordering before integration.

The supervisor sends one exit status. A pending output write can still fail after the child exits.
Read the exit status after all pipe operations complete. This keeps the status available for cleanup after a pipe failure.
An unused input pipe still needs a completion signal. A closed channel alone cannot distinguish success from a worker failure.
The standard process identifier is a number on both Unix and Windows.

A slow output consumer exposes the double read. The regression test fails on the checkpoint after the macro import repair.
Use separate Cargo target directories when comparing worktrees. The build output path for an integration test can match across both worktrees.

Dropping the process future can abandon a silent child. The startup result must also own the right to terminate that child.
The supervisor keeps the Unix group leader until the owner releases the right to send a signal.
The Windows job handle keeps the tree identity after the leader exits.
Darwin rejects a group signal when the group contains only its exited leader.
The runner checks the leader state and group membership before it accepts this case.

The workspace error derive can infer a source from an unnamed field. Explicit source attributes preserve the runner's original error chains.

The native compiler finds the mise compiler cache shim during the platform build.
Select the installed compiler cache with `MISE_SCCACHE_VERSION=0.18.0` when the shim lacks a default.
An external Cargo target moves compile-fail fixtures outside the repository.
Give the temporary package its own migration files so path resolution follows the production contract.

### Check package requirements outside the workspace

Cargo can resolve a newer local crate even when the manifest still permits an older release.
Compare each local dependency requirement with the local package version.
Root workspace metadata omits excluded packages. Read their manifests separately.

## Build and deployment task ownership

Task discovery confirms command availability. It cannot prove migration completeness. Trace each registered handler through its child processes and workflow callers.

The existing single-file wrapper embeds WebAssembly bytes. The browser runtime build resolves imports across JavaScript files. These operations serve different callers.

The platform demo uses a unit-returning build entry. The Todo build entry returns a result and conditionally runs a generator. Installation must preserve both forms.

### Browser runtime output

Removing whitespace alone produced 376,336 bytes. Scope-aware compression and local name shortening restore the previous distribution size.
Keep legal comments from every input and add them to both output scripts.
The parity fixture must reset the current view before replaying its frame. The frame applicator now keeps a cursor map for each view.

The browser parity test compares a 312-byte frame. It passes with the readable script and with the compact script.
Cargo metadata describes individual crates. Build groups need explicit source directories, build recipes, and package references in the continuous integration policy.

### 2026-11-22. Native release verification

Save the publication receipt before a retry can start a second upload.
The offline publication tests distinguish a missing receipt, a recoverable receipt, and an already published release.
Install the clock and timer in the shared host entry point. A dispatched task then receives them through its context.

The legacy platform separates logical resource names from the root supplied by the host.
Mobile builds also need a packaging step. Staging files alone does not place them in the installed application.

The classic entry imports the frame runtime. Todo loads its action module separately. An action-only edit preserves both classic bundle files.

A relocated CMake build tree can retain absolute paths. Regenerate its build directory before testing the platform executable.
The platform build also checks the packaged release record against the canonical one.

A browser response can fail after a successful open. Each streamed resource chunk therefore carries its own result.
Track each source directory as well as its files. Cargo can then detect new directory entries.

Browser stream readers stay on their JavaScript thread.
Native readers need movable streams so application workers can await the same resource operation.

The embedding derive accepts an environment variable followed by a slash and a path.
A build script can supply its staging directory before macro expansion.

Android generated asset registration orders the producer once per variant.
Xcode needs a folder reference and a producer output that refer to the same derived directory.
Select the Arm simulator when the local native framework contains only Arm simulator code.

The existing native core retains the application context. Both native hosts can install a reader after core creation.
A dropped stream must close its native file even when the caller stops before the final chunk.

Generate bindings from the current shared library before building either native host.
The bridge preserves distinct errors for missing files and I/O failures.

A file ownership list cannot identify empty managed directories. Record managed directory names with a trailing slash.
Keep user files during cleanup, even when their parent was a managed directory.

A Cargo test executable can run in a private unit directory. Its parent does not identify the public resource directory.
An embedded server host must supply that directory. A standalone server can resolve its executable path.

Kotlin already uses close for generated handle disposal. Swift treats open as a keyword in callback declarations.
Use openResourceFile and closeFile for the package callbacks.

Use a companion browser module for the resource service. Its JavaScript bindings own the browser fetch context.
The Todo action module keeps its existing host import interface. Both native hosts use the same Rust open operation.
The iPhone test must use the installed application bundle. The test runner has a different bundle.

Cargo compares tracked output timestamps with the start of the previous build.
Writing an equal index on every run keeps the package dirty. Preserve unchanged files and index timestamps.
Reject output directories that contain inputs or lie inside a declared input directory.

A browser resource can fail before or after open. Test both the response status and a stream that fails after its first chunk.
A test for early browser disposal must check that the underlying response body receives cancellation.

The release manifest names a local candidate. There is no public native-ui-v0.1.1 tag at this checkpoint.
Generated native packages use the same release setting as their existing dependencies.
Local verification uses private candidate tags and the prepared native libraries.

A hidden staging index travels with an Xcode folder reference. Put the public payload in a child folder.
A local Swift package mirror can verify an unpublished candidate without publishing a tag or replacing a public package fingerprint.

The Apple resource build selects a payload subdirectory before it copies staged files.
The staging index belongs to the parent directory. The application bundle then contains only declared resources.
The optional server dependency needs a Windows C compiler when Cargo cross-compiles it from macOS.

## 2026-11-24. Windows resource verification

The resource suite checks filesystem behavior by running on the target system.
[Specification 91](../91-windows-resource-staging/requirements.md) records the Windows prerequisites and platform-specific test count.

A package manifest can declare JavaScript modules with a .js extension. The current crate release workflow must explicitly start downstream publication.

## 2026-11-24 master integration

ZIP 9 returns a result when it decodes an archive member name. The verifier propagates that error before it checks the path.
The wire bundle and manifest fixtures each affect two test selections. Each change also selects the package that owns the changed file.

The Todo checkpoint changes two package versions. Standalone example and test workspaces keep their own copies of these versions.
Each lockfile needs a separate dependency check after the merge.

## Feature 2. Cargo build hook installation

Cargo can inherit a renamed build dependency from the workspace.
The installed Rust call must use that local dependency name.
A syntax span locates the opening brace after Unicode comments.
Function attributes inside the brace must precede installed calls.
Write the manifest before the script so a retry can finish a partial installation.

The runtime entry imports a file from the core WebAssembly crate.
Cargo registry directories include version numbers, so the provider prepares that import from the core crate's embedded source.

The standalone script bundler leaves dynamic imports outside its input graph.
Application bundling must preserve lazy evaluation and retain one namespace object for each module.
The application loader caches a module before it evaluates that module's dependencies.

A Cargo build script can compile browser targets when each application uses a separate child target directory.
The browser target skips server packaging. Each browser library selects its own feature and binding format.
Wasm bindings resolve their binary references against the original module location.
The application bundle keeps each module location and resolves it against the public script address.

The resource provider can select its lookup table in the consuming crate.
A debug build dependency can then produce an embedded application without changing the server's registration.

A resource wildcard can share a prefix with an application route.
The router must keep the nearest wildcard candidate while it tries more specific segments.
A browser test that needs a private helper can load its own test script.
Waiting for the native dialog to open makes the following input action reliable.

Manifest fixture changes can affect the contract group and the crate that owns the changed file.
The planner selects the contract group by its declared recipe, so the policy can rename the group.

Docker writes the container identifier before the guest starts.
The task can remove the container after the guest fails or the caller cancels.
The attached Docker start command reports the guest exit status.

Java and Kotlin report versions on standard error. The tool checks both process streams.
A test can substitute the host tools on the executable search path.
Build the check executable before changing this path.

The wire generator must preserve optional field presence, unknown union verification, and native builder compatibility.
A byte comparison against the checked-in files tests these details across all four output languages.

Cargo treated the Wasm crate's missing wildcard path as a changed input on every build.
The service generator also watched a descriptor that it rewrote on each run.
The browser compiler dependency file includes generated Rust and its original protocol inputs.
Track the source inputs and omit files inside the private child target directory.

An archive must build from the target directory Cargo selected, including when its path has spaces.
A development dependency with a path and version can introduce an otherwise hidden publication cycle.
Android license acceptance needs input until the tool closes its pipe. Preserve the child status after closure.

Image plans preserve build argument order for callers and sort arguments for the hash.
The previous and current planners produce identical hashes when the Cargo lockfile bytes match.
File equality for staged output must compare link targets and Unix permissions.
Changing only an executable bit changes the image hash and must update the staged file.
A fresh guest has neither Cargo nor the workspace source. Guest migration requires an independent bootstrap.

Cargo reports the actual executable path for each selected target. This works with a custom target directory and a renamed binary.
A release archive needs fixed metadata and sorted entries to produce the same bytes on repeat builds.
The vendor Android manifest can list the same archive for a version and its current alias.
Accept identical records. Reject records that use one filename with different sizes or checksums.
The Python package selection placed shared planner source under a global directory. The Rust package needs an explicit equivalent rule.
Issue #790 tracks this change and its regression test.

The default Docker driver on this host cannot export a Docker archive. A temporary container-based Buildx builder supports both requested export formats.
For a single-platform image, Buildx can create an index when it promotes a tag.
The promotion task disables index conversion to preserve the tested digest. Issue #791 records the previous behavior.
The native Swift test needs the same task host as the installed command. Its child process provides an independent background job registry.

The previous manual publication loop selected retired packages after a valid package.
Validate the entire selection with offline Cargo metadata before publication. Let Cargo order packages and select the configured registry.
The manual WebAssembly fixture paths and runtime bundle have moved or disappeared. Issue #792 records the unresolved caller contract.
Git can sign fixture tags using the host configuration. Disposable test repositories must select unsigned fixture tags explicitly.

The Google Cloud directory contains 303 files named openapi.json. None declares an OpenAPI version.
302 files declare a Google Discovery version. The canonical generator requires servers and component schemas.
A disposable source tree reproduces the failure with two tracked specifications. It also verifies that both batch callers preserve an existing file.

## Application generation command

AnswerMe uses foundation_repl for terminal interaction. Existing mobile generators each create their own destination. Combined generation needs a shared staging plan.

The Android Todo identifiers come from its Gradle application modules. The current native device tasks repeat those identifiers and invoke repository test scripts.

The existing template generator uses EmbedDirectoryAs with always_embed. Task providers can use the same pattern for script directories in both build profiles.

An external tool requirement can be independent of a script requirement. Rust can invoke the platform tool directly and check its result.
## Feature 4 publication credentials

The publication process can read a literal token assignment without running shell commands from the user environment file.

The npm client reads package metadata again during an authenticated publication.
The public integrity check uses a separate command without publication credentials.
A browser can finish loading an external classic script before the document is ready.
The external consumer waits for browser initialization before sending its first action.

Node.js 24 and 26 produce identical npm tar streams but different compressed bytes.
The pack task recompresses the stream with fixed gzip metadata and the locked Rust compressor.

## Feature 5 external application checks

The generated web build needs two package sources. Cargo resolves Rust dependencies. npm verifies the runtime archive against its lock file.
An isolated registry can serve the release archive with its original integrity value.
A real browser test checks that the JavaScript bindings connect the generated module to its Rust counter.

## Project-local task execution

A project can declare its task interface without running Cargo during help or task discovery.
The shared task registry rejects namespace conflicts before it invokes the local runner.

## Native release inputs and device checks

The available Android 0.1.0 package lacks the resource interfaces used by the generated application.
The older Apple archive also lacks current binding symbols.
Testing the current application requires building the native libraries and bindings from the same source.
An installed command test confirms Android startup failure and cancellation remove the supervised emulator process.

The installed command tree can validate the full guide without a separate list of commands.
Each command's help supplies the child names, usage line, and available options.

Cargo reports an unused build dependency when the shared application owns the resource hook.
The standalone and composed native templates therefore use different build dependency declarations.

A host tool can prepare an Android build on macOS. A script sent to the device needs a separate platform selection.
Keep companion paths relative to the embedded directory. Keep the selected interpreter and its arguments separate.
The task package must declare the directory as a Cargo build input for incremental builds.

Start the process monitor before transferring child ownership. A failed monitor must leave the original process guard available for cleanup.

Validate target selection before checking for a native library. Server applications can also request a target absent from their manifest.

Java 27 writes 17,006 bytes when verifying the generated Android bundle with a test key. Match the complete success line while streaming all output.

Inspect resources inside the installed Apple bundle and built Android archive. A successful compiler exit alone does not check the application title.

Cargo unifies features across dependencies on the same target. Select the JavaScript event loop in the WebAssembly dependency table.

A combined application needs four public inputs for these checks. Verify the Git tag, Maven package, npm package, and Rust resource crate separately.
The npm archive in the generated lock file must match the candidate checksum. An earlier local archive has different bytes.

Wrangler accepts `d1 migrations apply DATABASE --local`. It rejects the earlier execute command.
Configuration output can report whether a token exists without printing its value.

Cargo NDK checks dependency artifacts when its output directory option is set. A dependency can declare a shared library but produce only a Rust library.
Stage the declared application library from each completed target build. Keep the framework library in its Android library package.

Cargo NDK 4.1.2 reads Cargo's artifact messages and does not print the artifact events again.
A caller that asks it for JSON artifacts receives none, even after a successful build.
Ask Cargo NDK for its environment with `cargo ndk-env --json`, then build each Android target with Cargo directly.
Cargo NDK hides its linker inputs from that report. Pass the Clang path, the target flag and the 16 KiB page flag to its linker wrapper.
Issue #1407 records the regression and the fix.

Android can report a successful activity start while another application owns the focused window.
Under load, Android can report a timeout before the requested window appears.
Check the exact activity name until the configured deadline. Treat an application error dialog as a launch failure.

Wrangler lists buckets in the terminal. Its object commands do not list the contents of a bucket.
The storage interface returns a cursor when more objects are available. Preserve each key exactly when writing it.

The Todo Server examples render the item rows and their controls. The generated server starter displays the open item count.
Verify a shared update by adding an item on one device and reading its title on the other device.

Xcode copies headers from each static library archive into one product include directory.
Two archives with a top-level module.modulemap conflict. Supply the application headers through its configured Swift include path.

Linux derivatives list their parent distributions in ID_LIKE. Read the identifier fields as text and check each parent separately.
Quickget takes the Apple release name as a separate argument. The existing command defaults to Sonoma.

A saved process number can later identify an unrelated program. Local Wrangler workers now hold their own instance lock.
Both Cloudflare file system targets require vfs-native together with their storage feature. Cargo rejects an incomplete selection before running tests.

The former NFS pipeline returned the log writer's status. Its final filter also accepted lines marked FAILED.
The new task keeps the child status and checks for test records after saving the log.

An Apple archive groups architectures by platform and target type. The five target architectures occupy three library entries.
Check the library and module map in each entry, then compare the archive digest with Swift Package Manager.

The default Cargo file list omitted four hidden template files from a source export.
An explicit templates/** include rule preserves them. Compare the package list with every file under the template directory.

The existing virtual machine stop command treated Docker exit code 42 as an absent container.
A successful empty container query distinguishes absence from a daemon failure. Issue #817 tracks this change.
The hosted release workflow can push a missing registry image during a manual branch run.
A hosted verification without publication needs an image that is already present or a read-only workflow.

Cargo listed all generator inputs in a clean source export.
In the linked checkout, Cargo collected the input paths and failed while checking repository metadata.
The same failure occurred for foundation_context. Issue #818 records both commands and the successful export check.

Docker returns the full container identifier with the state. Stop and remove that identifier to protect a replacement container.
The host fixture checked both an exited container and a running container. A second stop succeeded after removal.

The old guest runner wait reported completion after a refused connection. Issue #822 records the reproduction.
Each guest probe now returns a distinct status after a successful search finds no process. Transport errors retain their status.

A loopback login can succeed before provisioning finishes. The readiness task checks the guest marker separately.
Keep the original Docker identifier across polls. A replacement container must start a new readiness check.
The Linux connection fixture verifies the portable shell probe. Native guest installation needs a host with hardware acceleration.

The former log collector reported three absent files after a connection failure. Issue #823 records the reproduction.
A guest file probe must distinguish absence from transport failure. Keep the Docker log available when the guest cannot answer.

A child can consume a binary archive directly from an open file descriptor.
Open the file for each run so that a retried command reads from the beginning.

The default Linux image can verify an archive consumer independently of the build directory.
Mount only the finished archive and checksum. Extract the plugin and generate a service in a fresh container.

Guest destination paths use different quoting rules in the two shells. Issue #826 records the apostrophe case.
A temporary guest archive in the Windows user directory permits uploads before the target directory exists.
Download into staging before replacing local files. Preserve unrelated files when the destination directory already exists.

Android reads the launch theme from the manifest before Compose draws. iOS reads its launch declaration before SwiftUI draws.

The project packager copies binary template files unchanged. Android and iOS can share the same source images.

Cargo can place integration executables below the profile's build directory.
The resource provider first checks for files beside the executable.
A Cargo profile marker identifies the shared public directory during integration tests.
The browser bundle needs the script location to resolve binary assets below a website path.
Generated JavaScript can supply this location without adding a public script request.

Temporary files default to owner-only permissions on Unix.
The public asset copy retains this mode. Issue #832 tracks the fix for generated files.
The writer now requests normal file permissions and respects the process creation mask.

The application script location supplies the base for binary assets when a website mounts the application below its root.
A private generated module shares the configured path with Rust packaging and browser startup.
A successful WebAssembly compilation reports the actual binary request to the test server.

Android selects night colors from the qualified resource directory.
Apple selects the dark variant from the asset catalog appearance. A universal launcher requires a square, opaque 1024-pixel image.
The helper scales the source icon and validates all inputs before replacing a native resource set.

The browser can call Connect and stream the icon without loading the game binary.
Chromium records the game request only after the Play action. This distinguishes lazy loading from a cached second request.

The provisioning command must preserve the installer exit status when it also writes a log.
The guest shell enables pipeline failure reporting. A loopback SSH test verified status 37 and guest cleanup.

A generated companion entry can import more JavaScript files below its snippets directory.
The build keeps the complete private JavaScript tree so the independent game test can load those imports.

Xcode's generic simulator destination can request two architectures.
The generated application library contains the host simulator architecture. The generic command selects the same architecture.

## Browser application package verification

The build hook supplies the same path to the resource manifest and the JavaScript loader.
This keeps the packaged file and the browser request in agreement when an application changes the path.

During parallel native builds, one Chromium process exceeded the developer check's 60-second DOM dump timeout.
A second run used the browser debugging protocol to read the page. All three script formats passed the same assertions.

## Guest command execution and runner startup

PowerShell escapes a single quote inside a single-quoted string by doubling it. A POSIX shell closes, escapes, and reopens the quote instead. One quoting rule would break one guest.
An SSH client reports a connection failure as status 255. Map it back to 255 so the caller can separate a connection fault from a guest command fault.
The scheduled caller needs the task runner on PATH. Install it once in the workflow job; the composite actions then use it.

The typed guest transfer, wait, log, and shutdown tasks pass the complete local `foundation_ci` suite.
The suite has 40 integration tests and no doc tests.
Strict Clippy passes for all targets with warnings denied.
The Nushell wrappers call the typed tasks directly for push, pull, wait-runner, logs, and down.
Local fixtures prove binary transfer, failed download preservation, runner status handling, log preservation, and container removal.
The macOS ARM64 host has Docker, Nushell, SSH, and Xcode.
It lacks `/dev/kvm` and a Windows guest, so native guest verification needs another host.

## Feature 05 native startup integration

The shared application build script references the resource build module for all target selections.
The web-only manifest keeps the build feature enabled. Native manifests also enable the mobile launch feature.
Cargo can reuse build scripts for generated packages with the same name and version.
Read the manifest directory from the runtime environment to select the current artwork. Issue #1058 records the failure.
The local integration checks use source packages while the public release inputs remain unavailable. Issue #845 tracks publication.
Inspect the merged manifest and the built property list to confirm native network policy.
A nested key written as an Xcode build setting did not create its property list dictionary.
A held iOS launch shows black for both storyboard probes. The property list declaration shows the image in the same test.
The Apple catalog supplies scale variants for a 144-point image. A full-size source image fills too much of the launch screen.
The Android emulator can return a black guest capture with host graphics. Software graphics capture the displayed launch artwork.
The dark launch test holds the system splash with a temporary callback. It compares the packaged launch resources with the product.
The installed Android Release app rejects its default HTTP address without an exception.
The Android server manifest names one emulator host in both build configurations. All other hosts retain the platform default.


## Spec 90 worktree consolidation

The earlier Android draft prepares both architecture files before it publishes either file.
The later implementation uses isolated Cargo targets and selects the requested library.
The older two-file preparation stays available for later review in [the Android task snapshot](https://github.com/ewe-studios/ewe_platform/blob/81e9993985b6a59f769806904e098d4c35197b13/backends/foundation_ui_native/src/tasks/android.rs).

## Platform resource preparation

Gradle and Xcode already supply a resource target and destination. The build script can use those settings directly.

The build script can change the destination after Gradle or Xcode supplies a path.
A receipt records the final resource directory for the packaging tool.
Android debug and release packages can each use a different prepared directory.
A generated application can use one package for its browser assets and another for its native assets.
Each output needs one package that owns preparation.

A generated browser project checks the runtime archive against the digest in its package lock.
The exact archive requires the original source revision and regular file permissions on the license file.
A local cache can verify the locked browser package before the public registry serves it.

An authenticated npm account can still lack access to the organization's package data.
Check the selected scope and publication permissions separately.
The browser archive can pass the external browser run while public installation still returns 404.
Staging keeps the verified archive for a maintainer's two-factor approval.
The repaired Rust release changes browser source files after the revision that supplies the starter's locked archive.
Record the historical browser source and the archive digest together.
[Publication issue 1315](https://github.com/ewe-studios/ewe_platform/issues/1315)

Test the generated mobile project with the public registry packages through the normal project build.
Compare the packaged resource bytes and verify the rendered reply from a separate endpoint.
The generated Apple project has its own target settings for App Intents extraction.
[Generated target issue 1371](https://github.com/ewe-studios/ewe_platform/issues/1371)

A filesystem provider can expose a new asset to a running server.
The router resolves the new name through the handler that already serves other resources.
Overlapping native builds can share Cargo output roots.
The shared Cargo lock serializes its build checks. The platform receipts select separate payloads for packaging.

## Generated application registry dependencies

The previous compact Git trial used 228 mebibytes of Git objects and 761 mebibytes across two checkouts.
It built the generated native core for Apple and Android and staged the generated browser module.
The owner selects registry dependencies for normal installation.
The registry audit finds existing published versions with different dependency manifests.
A local registry can test coherent archives before selecting public versions.
The packaged generator embeds the same canonical template files used by workspace generation.
An external consumer resolves the generator archive through the local registry.
Rendering the final package name avoids the inferred binary edition diagnostic.

### Keep the local Cargo archive proof independent

A linked checkout can report a missing path during Cargo package file discovery.
Use an ordinary clean checkout for the source archive proof.
The multi-package command with per-library locks can resolve a dependency before its local archive exists.
Package the libraries without embedded locks. Let the fresh consumer resolve and lock the full graph.
Compare its selected package digests with the real archive digests. Check the registry manifest paths.
The local registry keeps public upstream dependencies separate from the local first-party archive set.

An occupied registry version can use older code than the checked-in package with the same version.
Compare the dependency requirements and production source before reusing that version.
The actual public Context archive lacks the clock and random number methods used by the current UI runtime.
The actual public Core archive lacks the task and durable client interfaces used by current NetIO.
Test the mixed graph before publishing dependent packages. [Release issue 1356](https://github.com/ewe-studios/ewe_platform/issues/1356)

### First publication of database and native packages

Cargo includes versioned development dependencies when it resolves a package archive.
The database migration tests use the native package's virtual file system.
The native package depends on the database package for optional production storage.
Use a path-only development dependency so Cargo omits the test edge from the database archive.
The workspace migration tests still use the same native package and virtual file system feature.


### Dependency order for protected-route tests

Cargo resolves development dependencies when it prepares a publish archive.
The ordinary application dependency graph omits those edges.
Publish Authentication 0.0.17 after the Hypertext Transfer Protocol (HTTP) package.
Publish the user interface (UI) runtime after Authentication to preserve the released test dependency.
The two protected-route tests verify session binding and reject invalid sessions before page access.
The root lock still selects a yanked executor version.
Cargo reports that warning during archive verification. [Issue 1365](https://github.com/ewe-studios/ewe_platform/issues/1365)

### Features required by release executables

Cargo metadata lists executable targets even when their required features are disabled.
Enable each selected target’s package-qualified features before building the archive.
The hosted check extracts the archive into a clean directory and exercises all eight executables. [Issue 1403](https://github.com/ewe-studios/ewe_platform/issues/1403)

### Resolve the configured Cargo target before running conformance

The old Durable script references a target variable after its assignment is removed.
The server never starts, so all reference requests fail with a refused connection.
Use Cargo metadata to resolve the configured build directory and build both examples with the same profile.
Check the server process and its response before starting the reference suites. [Issue 1412](https://github.com/ewe-studios/ewe_platform/issues/1412)

## Native version commands in PowerShell

Select-Object can stop a native command pipeline when it reads the first output line.
The exit code can then come from an earlier command.
Keep Select-Object waiting for the version command to finish.
[PowerShell exit-code issue](https://github.com/PowerShell/PowerShell/issues/19848)
