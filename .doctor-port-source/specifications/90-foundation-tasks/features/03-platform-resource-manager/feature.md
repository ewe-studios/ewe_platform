# Feature 3. Package application resources

The owner approves this feature. Generated applications and Todo use the resource manager. Feature 2 owns installation in existing packages.

## Terms

A resource is a file that the application reads by a stable relative name.
A resource set lists files, directories, generated outputs, and the targets that use them.
A staging directory holds generated packaging inputs. Each target owns its staging directory.

## Existing design

The platform demo calls one function from its Cargo build script.
The old generator discovers sibling applications, builds browser modules, and writes public files and generated Rust modules.
The generated mobile asset type accepts a root from the host session.
The session checks for a development public directory and otherwise uses its packaged root.
Keep the stable logical names and the single build hook.
Use explicit resource inputs and return errors for failed reads, writes, and packaging steps.

## Proposed interface

Store application declarations in a package-relative `resources.toml`. Build providers can also supply generated inputs by logical name.
Use the Feature 2 installer to add the hook to existing applications. Include it in new application templates.
The proposed Cargo build script call is `foundation_resources::build::stage_from_cargo()?`.
The package declares resources once. Target adapters supply packaging destinations and runtime readers.
Expose a host resource service through the application context. Open a resource by name and return a readable stream or a typed error.
Keep the build helper synchronous. Inject the host reader for runtime tests.

## Shared runtime interface

Use one asynchronous operation on all three hosts: `resources.open(name).await`.
Return a resource with a byte stream. Keep read failures visible after the stream opens.
A logical name is a validated relative path such as `art/train.png`.
The host entry point installs the reader in the application context. Application code uses the same call on every host.
The browser reader resolves names against the configured public base address and checks the response status before streaming.
The Apple reader resolves names inside the installed resource bundle. The Android reader uses the application asset manager.
Report invalid names, missing resources, missing host configuration, and read failures through typed errors.
Use an injected reader for shared tests. Run the same lookup and error cases against each host adapter.

```mermaid
flowchart LR
    Declarations[Resource set] --> Hook[Cargo build hook]
    Generated[Generated files] --> Hook
    Hook --> Web[Public tree]
    Hook --> Apple[Bundle resource folder]
    Hook --> Android[Packaged assets directory]
    Web --> Embed[Server asset derive]
```

Each output preserves the same resource name.

| Target | Build destination | Consumer |
|---|---|---|
| Web development | Sibling public directory for the server executable | Static handler reads files from disk. |
| Web release | Staged public tree before macro expansion | The server asset derive embeds the tree. |
| Apple mobile | Generated folder registered once in the application target resource build phase | The host opens the name in the application bundle. |
| Android | Generated asset directory registered once in the application variant | The host opens the name with the Android asset manager. |

For example, declare `art/train.png` once. Serve it at `/art/train.png` on the web.
Open `art/train.png` through the native resource service on both phones.
Allow target restrictions for files such as the browser bootstrap module.

## Build contract

### Explicit application build script revision (approved)

The application build script owns resource preparation. A bundler prepares one target's copy of the resources.
`foundation_resources::ResourceBundler` reads `resources.toml` once per build script invocation.
The application registers generated inputs before it calls any target bundler.
The manifest declares the default target selection and each target's resource destination.
The parent bundler overlays the resource environment settings once per invocation.
Explicit setters in the build script override the corresponding resolved fields.
Each child inherits its target's resolved settings and reads the same resource declarations.
The new builder never infers a resource target from the Cargo target operating system or host operating system.
If selection remains unspecified, report the missing selection. An unknown target produces a configuration error.

Keep the existing environment names. An omitted variable preserves the corresponding manifest field.

| Input | Effect for this build |
|---|---|
| `EWE_RESOURCE_TARGET=android` | Select only the Android bundler. |
| `EWE_RESOURCE_TARGET=apple` | Select the Apple mobile bundler. Preserve this spelling for existing Xcode projects. |
| `EWE_RESOURCE_DEST` | Replace the selected target's destination with the supplied path. |
| `EWE_RESOURCE_PAYLOAD` | Set the payload folder in the selected target's staging directory. |

Apply a destination or payload override only to its selected target.
Report an ambiguous override if multiple targets are selected and the caller gives one unqualified destination or payload.
Track the manifest and supported environment variables as Cargo build inputs.

Each selected platform exposes its own builder. The build script configures that builder directly and calls its build method.

```rust
let mut resources = ResourceBundler::from_manifest("resources.toml")?;
resources.merge_resource_env()?;
resources.generated("app-version.txt", env!("CARGO_PKG_VERSION"))?;
resources.generated("theme.css", theme::todo_theme().to_css())?;
let request = resources.selected_targets()?;

if request.web() {
    let web_builder = resources.web()?;
    let web_builder = web_builder
        .with_browser(std::path::Path::new("web/app.js"))
        .with_page(std::path::Path::new("web/index.html"))
        .with_module_path("module.wasm")
        .with_connect()
        .with_resources()
        .with_companion("mathalley-web", "mathalley");
    web_builder.build()?;
}
if request.android() {
    let android_builder = resources.android()?;
    android_builder.build()?;
}
if request.ios() {
    let ios_builder = resources.ios()?;
    ios_builder.build()?;
}
if request.desktop() {
    let desktop_builder = resources.desktop()?;
    desktop_builder.build()?;
}
```

1. Select one or more targets from the resolved configuration. Call their build steps explicitly in the script.
2. Put JavaScript compilation, page generation, and the Mathalley web module in the web step.
3. Write standard destination settings into generated manifests. Keep outputs separate by application, target, profile, and Android variant.
4. Support destination overrides in the target section of the manifest. Give an explicit build script override precedence.
5. Return the prepared output path. Use it for native packaging and runtime configuration when the location changes.
6. Allow a custom bundler to consume the same resource set and generated inputs from the script.
7. Let the native task prepare resources first, then start Gradle or Xcode with the prepared input.
8. Give direct Gradle and Xcode builds one preparation command when required. Let the build script perform all staging.
9. Keep native packaging outside that preparation command. Prevent recursive tool calls and duplicate preparation.
10. Update Todo and the application templates. Preserve existing public builder calls for other consumers during migration.
11. Keep live-server desktop mode explicit. Verify the desktop bundler with a packaged desktop resource fixture.

```mermaid
flowchart LR
    Invocation[Build request] --> Script[Application build.rs]
    Manifest[resources.toml] --> Bundler[ResourceBundler]
    Overrides[Build invocation environment] --> Bundler
    Script --> Bundler
    Bundler --> Web[Web public files]
    Bundler --> Android[Android assets]
    Bundler --> Apple[iOS bundle resources]
    Bundler --> Desktop[Desktop resources]
    Android --> Gradle[Gradle packages app]
    Apple --> Xcode[Xcode packages app]
```

The build script selects the outputs. Native packaging consumes completed directories.

Verify the default and overridden destinations for all four targets.
Run a manifest-only build and verify its declared targets on a different host operating system.
Run Gradle and Xcode with their existing target, destination, and payload settings.
Verify that each native invocation stages only its selected target.
Check precedence for each field with a manifest value, an environment value, and a build script override.
Build web before and after each mobile target. Check that web files retain their contents.
Test separate Android variants, simultaneous target builds, failed generation, and stale managed files.
Open a known resource from each packaged target. Verify direct Gradle and Xcode builds and the framework task entry points.
Verify that an unchanged second build reuses its prepared outputs.
This revision changes build behavior and has no screen changes.

### Registry dependencies and canonical starter templates

The owner approves the local registry implementation and verification.
Public publication requires separate approval.

Generated Cargo manifests declare ordinary crates.io versions.
Remove the framework Git revisions and tags from the generated manifests.
Use one version table shared by the platform and mobile generators.
Retain each manifest's features and default feature settings.
Keep Maven and Swift release pins separate from Rust crate versions.

| Generated templates | Direct framework crate versions |
|---|---|
| Shared application, browser, and mobile resource provider | `foundation_resources 0.1.4` |
| Mobile Rust core | `foundation_context 0.0.5`, `foundation_errstacks 0.0.4`, `foundation_ui_native 0.1.5`, `foundation_ui_runtime 0.0.8`, `foundation_ui_wire 0.0.7` |
| Static HTML and web applications | `foundation_core 0.0.24`, `foundation_http 0.0.17`, `foundation_macros 0.0.26`, `foundation_nostd 0.0.10`, `foundation_resources 0.1.4` |
| API application | `foundation_core 0.0.24`, `foundation_toolings 0.0.12` |
| Additional web dependencies | `foundation_config 0.1.3`, `foundation_toolings 0.0.12` |

These values identify the local release candidates.

The public dependency graph requires new versions for packages whose current source differs from their published archives.
Use the dependencies in this table before packaging dependent crates. [Issue 1356](https://github.com/ewe-studios/ewe_platform/issues/1356)

| Package | Candidate version |
| --- | --- |
| `foundation_cloudflare_types` | `0.1.4` |
| `foundation_codegen` | `0.2.4` |
| `foundation_connectrpc_codegen` | `0.0.7` |
| `foundation_context` | `0.0.5` |
| `foundation_core` | `0.0.24` |
| `foundation_macros` | `0.0.26` |
| `foundation_nativeapis` | `0.0.17` |
| `foundation_packager` | `0.1.8` |
| `foundation_reactor` | `0.0.6` |
| `foundation_theme` | `0.0.5` |
| `foundation_toolings` | `0.0.12` |
| `foundation_vfs` | `0.0.2` |

The theme package retains the current shared styling utilities.
The macro and code generator packages use the updated theme dependency chain.
Verify the exact packaged manifests before selecting public versions.
Some existing registry versions have different dependencies from the workspace.
Publish changed source under a new version when an existing version has different contents.

1. Keep the canonical starter tree in `backends/foundation_ui_project/templates`.
2. Include this tree in the generator Cargo archive with the existing package rules.
3. Verify the existing embedding from that archive in a project outside the repository.
4. Render app names, identifiers, and app-specific text from the generation inputs.
5. Give each mobile starter its own server endpoint settings and document the expected protocol.
6. Verify a generated app with its own server or a configured endpoint, outside the repository.
7. Package the exact source closure into a local Cargo registry on the external disk.
8. Process normal and build dependencies first. Audit optional and test dependencies before packaging.
9. Install the packaged generator from the local registry and generate fresh applications.
10. Resolve the generated dependencies in an empty Cargo cache using the local registry.
11. Verify the registry identities and checksums. Check that no framework dependency uses Git or a workspace path.
12. Build and package the native and browser applications. Compare their resource bytes.
13. Verify the app names and endpoint instructions. Exclude references to Todo, Mathalley, and repository cloning.

The local registry supplies test archives through Cargo configuration.
The generated manifests keep their standard crates.io dependency declarations.
The fixture uses the exact browser archive locked by Feature 4.
Public browser installation remains tracked by [the browser release issue](https://github.com/ewe-studios/ewe_platform/issues/1315).

The first registry audit finds 21 absent exact versions in the 34-crate normal and build source closure.
The package order starts with the foundational crates, including `foundation_compact` and `foundation_macros`.
Package protocol and runtime crates before `foundation_wasm_ui`, `foundation_resources`, and `foundation_ui_native`.
Use the workspace publishing graph to verify the full order.
Verify the packaged generator crate `foundation_ui_project 0.1.0` independently.

```mermaid
flowchart LR
    T[Canonical starter files] --> P[Packaged generator]
    P --> A[Generated application]
    V[Shared crate versions] --> A
    R[Local Cargo registry] --> B[Independent application build]
    A --> B
```

The application manifest selects crate versions. Cargo supplies their archives.

### Existing examples and test dependencies

The next two dependency changes require owner approval before implementation.
They do not change the registry dependencies of a generated application.

The example for Zed’s GPUI library calls `gpui_platform::application`.
Crates.io has Zed's `gpui 0.2.2`. That release predates the separate platform crate.
Crates.io has no `gpui_platform` package. Keep the exact upstream Zed source.

1. Package the example's locked Zed revision as a small local source bundle.
2. Include the 20 locked Zed packages and their required source assets and license files.
3. Audit the 19 locked packages from the five other Git sources in the example lockfile.
4. Preserve their pinned source in the bundle where a matching registry release is unavailable.
5. Use local paths for the bundled packages and registry versions for the other packages.
6. Verify the example against the bundle on Linux, macOS, and Windows.
7. Compare its enabled features and package graph with the existing lockfile.

The HTTP differential tests use the upstream Durable Streams client from `packages/client-rust`.
Registry versions `0.1.2` through `0.1.5` contain the server.
These versions lack the client types that the tests use. Keep the independent reference client.

1. Copy the exact client source at the revision in the workspace lockfile.
   Include its manifest and library source. Exclude its tracked build output.
   The client source is 131,243 bytes. Its tracked build output exceeds 109 megabytes.
2. Preserve the upstream license files and record the source revision with the package.
3. Use the local package only in the HTTP development dependencies.
4. Verify both differential test targets and the Linux Durable conformance job.
5. Check that the normal HTTP package archive and its downstream resolution still work.
6. Inspect the example and workspace resolution for Git dependencies in these two paths.

### Existing staging guarantees

1. Resolve inputs against the declaring package or a registered generator output.
2. Reject missing inputs, duplicate names, path escapes, and conflicting names on case-insensitive platforms.
3. Track declared directories, files, generator outputs, and relevant environment values for Cargo rebuilds.
4. Let the Cargo build hook invoke required cross-target producers before staging. Reuse those producers in framework tasks.
5. Register target-specific packaging inputs through the template or installer. Define build ordering for ordinary Xcode and Gradle builds.
6. Isolate concurrent builds by application, output target, and profile. Share a complete staged tree only after successful production.
7. Remove stale managed files after a rename or deletion. Preserve all user-owned files.
8. Package Apple simulator and device resources once per application. Keep Android resources independent of native processor variants.
9. Surface build errors with the resource name and destination. Never publish a partial resource set.

## Verification

1. Generate one application with a shared resource, a browser-only resource, and one generated resource.
2. Build through Cargo, Xcode, and Gradle with no manual file copy or project edit.
3. Fetch the shared resource from the web server. Read it from an installed Apple and Android application. Compare the bytes.
4. Inspect both mobile packages for the expected logical paths and the absence of browser-only files.
5. Move the development executable and its public tree. Edit a staged file and verify the next request reads it.
6. Run the release server alone outside the checkout. Fetch the embedded file using the same address.
7. Change, rename, and delete source files. Verify incremental rebuilds, stale file removal, and recovery after a failed build.
8. Run concurrent mobile builds and verify package contents. Test custom target directories and profiles.
9. Use the Todo application as the first consumer under Specification 69 Feature 27.

[Specification 91](../../../91-windows-resource-staging/requirements.md) owns native Windows staging verification. It resumes when a Windows virtual machine becomes available.

## Generated browser module handoff

The resource manifest is a build input. The producer declares the generated file and its stable logical name.
For Todo, the browser target produces the module. The JavaScript bundler produces scripts.
The server build hook calls the resource stager after both producers finish.
Stage the Todo module under the web target as `public/module.wasm`. Track the generated artifact for subsequent builds.
Use the same staged bytes for development file serving and release embedding.
The runtime asset handler resolves `/module.wasm` without reading the manifest or searching Cargo directories.
See [Todo packaging checks](../../../completed/69-foundation-ui-v2/features/27-single-todo-package/feature.md#proposed-revision-build-the-deployable-todo-directory).

Expose one public packaging hook for application build scripts. It composes asset producers and the stager for the active target.
Keep application-specific service generation explicit. Providers own Cargo input tracking and conditional writes.

## Consumer contract for the packaging hook

The framework supplies a public Rust function with documented arguments and defaults.
The caller supplies application inputs that differ from those defaults. Resolve package-relative inputs inside the framework.
Accept existing resource declarations without requiring the caller to list their files again.
Return build failures to Cargo with the input name and failed operation.
Verify the contract with an external consumer. Its build script invokes the public hook and propagates its result.
Require the same consumer script to package development and release assets through the supported build entry points.

The hook builds missing application, Connect browser transport, and resource artifacts on demand.
Providers isolate cross-target Cargo outputs and suppress server packaging when compiling the browser target.
External consumers need no shell script, prepared browser directory, or separate task invocation before Cargo builds the server.

Stage only the selected application `bundle.js` as public JavaScript. Keep intermediate runtime and binding scripts outside the public and embedded resource trees.

## Static handler for a packaged resource set

The application declares one resource type and passes its instance to one framework static handler.

The approved registration is:

```rust
router.mount(StaticFileHandler::from_resources(PackagedResources))?;
```

Mount one fallback route after the application routes. Resolve each requested path through the provider at request time.
Verify that adding another asset leaves the route count unchanged.
The server requires no generated filename list to register routes.
The resource type supplies lookup for declared names and binary contents. The framework selects live files or embedded bytes.
Keep the build-generated file index inside the provider. The caller supplies no index file, environment variable, or lookup callback.
The framework owns the default index document, media types, missing-resource responses, and development directory resolution.
Select embedding from the consuming application's build mode, including when the procedural macro uses a different profile.
Application code needs no conditional compilation or forced embedding attribute for this standard setup.
Verify a binary WebAssembly response, the index at the root, an unknown name, and a live development file edit.
Use a package instance in an external consumer test. Check the same registration statement in both profiles.
