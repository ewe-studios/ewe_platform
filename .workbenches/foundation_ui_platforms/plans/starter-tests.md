# Generate working tests with each application starter

This plan supports [Component Stories](component-explorer.md) and the [existing starter generator](../../../backends/foundation_ui_project/src/application.rs).
The owner approves implementation on 14 December 2026.
The owner requests basic drivers and runnable unit, integration and acceptance samples.
The generator must produce them before we use the starter in the explorer.

## Terms

- A driver performs an action on a running application and reads the result.
- A scenario describes what the person does and sees.
- A host provides the browser or native environment for the application.
- WebAssembly (Wasm) runs compiled Rust in the browser.

## Project layout

Keep the current project declaration and target selection.
Use the shared application package for checks that run without a device.
Register each suite with Cargo. Include only the drivers for selected hosts.

```text
application/
  tests/
    units/mod.rs
    integration/mod.rs
    acceptance/
      mod.rs
      counter.rs
      drivers/mod.rs
      drivers/web.rs
      drivers/ios.rs
      drivers/android.rs
```

The generator writes one scenario. Each selected driver observes its actual host.

```mermaid
flowchart LR
    A[ewe_ui new] --> B[Application and test templates]
    B --> C[Shared counter cases]
    C --> D[Browser driver]
    C --> E[Apple mobile driver]
    C --> F[Android driver]
    D & E & F --> G[Observed count and action result]
```

## Screen and behavior

Use the starter's existing screen. Keep the application title, count and Increment button visible.
The initial state shows zero. The first activation shows one. The second activation shows two.
Capture each host before and after activation. Preserve the [explorer layouts](../design/component-explorer.md) for real component cases.

```gherkin
Scenario: Count one activation at a time
  Given I launch the generated counter and see zero
  When I activate Increment
  Then I see one
  When I activate Increment again
  Then I see two
```

1. Extend the templates in `backends/foundation_ui_project`. Reuse `ewe_ui new` for project creation.
2. Test the public increment function with zero and its upper boundary under `tests/units`.
3. Verify a real application boundary under `tests/integration`. Check a generated resource and its application value.
4. Register the acceptance scenario, driver contract and platform modules under `tests/acceptance`.
5. Use shared browser and native testing tools. Keep reusable operations in libraries and the expected outcome in the generated project.
6. Use the real Increment action and read the resulting screen. Never maintain a second counter in the driver.
7. For server hosts, start a local Rust fixture with the matching action or use the configured application server.
8. Make host runs explicit. Report missing tools and unavailable hosts. Never report a skipped test as a pass.
9. Keep browser automation headless by default. Allow local visible runs. Keep device input inside the selected simulator or emulator.
10. Generate commands for each suite and each selected driver. Keep test dependencies outside release builds.
11. Generate fresh browser, Apple mobile, Android and combined projects. Check local and server configurations where supported.
12. Verify all generated manifests, run the sample suites and check that unselected hosts add no test dependencies.
13. Verify generation from the packaged templates. Check the existing project safety and cleanup tests.
14. Generate the explorer in an isolated directory. Compare the output before adapting its application cases and assets.
15. Preserve existing work, including the paused switch case. Use Story 01 for the first active explorer scenarios.

## Limits

The current generator lists web, iOS and Android. It has no desktop target.
Keep the existing desktop host available. Record the desktop generator gap separately.
A build or a frame test cannot prove that someone can activate a visible control.
