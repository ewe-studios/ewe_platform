# Exercise each shared component in one application

This plan supports all eight [component groups](../catalog.md) in the [platform workbench](../WORKBENCH.md).
Complete all seven [Read in my language](../stories/01-read-in-my-language/STORY.md) cases first.
Then resume [Change a setting](../stories/02-choose/features/01-outcome.md) and its [switch plan](../stories/02-choose/plans/01-outcome.md).
See the [screen layouts](../design/component-explorer.md) and [host release conditions](../RELEASE.md).
The owner approves this plan and its screen layouts on 14 December 2026.

That approval covers the original workflow screens. The owner agrees to keep eight stories and add 84 individual demonstrations.
The owner also approves the [expanded plan](../stories/04-navigate/plans/01-outcome-explorer.md), [revised layouts](../design/component-explorer.md#two-catalog-sections) and implementation on 14 December 2026.
The [panel list](../source-map.md#explorer-reference-update) defines the new scope. Existing story checks remain in force.
Apply the approved [interactive gallery revision](../stories/04-navigate/plans/01-outcome-gallery.md) and [desktop and phone designs](../design/component-explorer.md#interactive-gallery-proposal) before changing the catalog layout.

## Terms

- User interface (UI) means the controls that a person sees and operates.
- GPUI is the Rust desktop rendering library.
- WebAssembly (Wasm) runs compiled Rust in a browser.
- A case defines an initial state, an interaction and an observable outcome.
- A named action identifies a request to change application state.

## Structure

Create the unpublished workspace package `component_explorer` at `backends/foundation_ui/examples/component_explorer/`.
Keep the existing desktop example separate. Use one application on desktop, mobile and web.
Only the example imports the public components and the application host together.
Keep application hosting and test drivers out of the component library.

The application and tests exercise the same public controls.

```mermaid
flowchart TD
  A[Person or acceptance driver] --> B[Catalog and case screen]
  B --> C[Public foundation_ui component]
  C --> D[Named view and action]
  D --> E[Desktop or mobile host]
  D --> F[Browser host]
  E --> G[Committed application state]
  F --> G
  G --> B
```

1. Register each working case with a stable name, group, label, initial state and view.
2. Let a person select a case. Let a test open the same case by name.
3. Reuse the Choose switch state and named action. Use the public switch and its `accessibility_label`.
4. Show the accepted action count and committed value. Provide a reset action scoped to the current case.
5. Use the existing native mobile starter, desktop host and shared browser preparation. Keep platform entry points small.
6. Keep signal handles and browser receivers outside public controls. Use Rust for case logic and acceptance tests.
7. Place shared driver operations in the existing testing libraries. Keep expected outcomes in the example.
8. Add a case and behavior checks with each control. Link the case and host evidence from the catalog.
9. Exercise base behavior through its consuming control. Add direct tests for transitions, identity and invalid inputs.
10. Prioritize Gallery buttons, menus, thumbnail scrolling, image alternatives and notifications after the switch.
11. Keep Gallery acceptance separate. Reuse the public components there and check the complete image workflow.

## First cases

```gherkin
Scenario: Change one preference
  Given Product updates is off and Locked preference is on
  When I activate Product updates
  Then Product updates is on
  And the application accepts exactly one change
  And Locked preference stays on
  And the updated control keeps its accessible name and focus

Scenario: Try a locked preference
  Given Locked preference is on and disabled
  When I attempt to activate Locked preference
  Then the value stays on
  And the application accepts no changes

Scenario: Return to the initial state
  Given I change Product updates
  When I reset the example
  Then both switches show their initial state
  And the accepted change count is zero
```

## Verification

- Launch the language cases first. Record each language change and named update in the [story evidence](../stories/01-read-in-my-language/evidence.md).
- When Story 02 resumes, capture the initial, changed, locked and reset states on the iOS simulator.
- Exercise pointer, keyboard, touch and accessibility activation where the host supports them.
- Verify the visible control, accessible role, name, state, focus and action counts before and after a named update.
- Repeat with local and server delivery. Test full views, language changes, light and dark themes, and reduced motion.
- Report results separately for browser, macOS, Linux X11, Linux Wayland, Windows, iOS and Android.
- Use headless browser automation by default. Keep visible mode configurable. Leave the physical pointer alone.
- Measure first usable render, input to visible change, processor time and memory over repeated changes.
- Record unavailable hosts and missing checks. Do not count builds, event tests or browser checks as native interaction.
- Keep a launch guide and per-case test commands with the example. Verify the parent package excludes the example.
