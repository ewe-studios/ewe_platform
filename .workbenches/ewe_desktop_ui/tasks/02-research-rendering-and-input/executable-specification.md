# Proposed executable specification

**Status. Pending owner review.**

## One specification per feature

Keep one shared Rust executable specification for each feature. Keep the specification, its domain-specific language (DSL), and its protocol drivers under `tests/`.
A scenario calls only its DSL. The DSL checks starting conditions, asks the driver to act, and asserts on saved observations.
Each feature has a story-level protocol trait. A driver operates the application and reports what it observes. The shared DSL supplies the expected results.

Register the same scenario methods as separate Cargo tests for each applicable host.

| Feature | Test modules |
| --- | --- |
| Display shared text | `desktop`, `web`, `ios` |
| Validate and submit a greeting | `web`, `ios`, `android`, `desktop` |
| Show and browse the gallery | `web`, `ios`, `android`, `desktop` |

For hello, apply the desktop scenario only to desktop. Apply each outline example only to its named host.
Use the existing Gherkin titles and conditions.

## Step correspondence

Use each approved scenario title as the Rust method name in snake case.
Use one domain-specific language call for each Gherkin step, in the same order.
Keep the words of the step. Convert punctuation and spaces to Rust syntax.
Pass quoted text and outline values as arguments. Keep example data inside the fixture unless the feature supplies it.
Keep each And or But step as a separate call. During review, compare the feature and Rust source line by line.

The following excerpt corresponds to [Submit the entered value](../../stories/02-submit-greeting/features/01-validate-and-submit-a-greeting.md).
The DSL stores the nonempty value it enters. The final step substitutes that value in the expected template and checks the observed modal.

```rust
#[scenario]
fn submit_the_entered_value(&mut self) {
    self.form.given_i_entered_a_nonempty_value_with_the_keyboard();
    self.form.when_i_click_the_submit_button();
    self.form.then_i_see_a_modal_with_exactly_with_my_entered_text_in_place_of(
        "hello stranger, {value}",
        "{value}",
    );
}
```

## Existing rendering path

An existing action can render a view through its action receiver.
Today, `full_view` takes a typed `Html` view and queues it with full-view placement.
The proposed wrapper selects the presentation from the receiving platform and supplies the resulting view to the existing rendering operation.
The action keeps its registration and routing. A remote server selects the presentation for the receiving client.
The proposed `mobile()` and `desktop()` defaults both call `web()`.
[Action and rendering example](../../../../backends/foundation_ui_project/templates/mobile-rust/src/lib.rs#L18) · [Full-view placement](../../../../backends/foundation_ui_runtime/src/view/render.rs#L214) · [Action dispatch](../../../../backends/foundation_ui_runtime/src/dispatch/dispatcher.rs#L100)

## Example

This excerpt shows the empty submission scenario and the shared observation boundary.
The live driver resolves the controls and dispatches the click. The DSL chooses the expected border classification independently.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Border {
    Absent,
    Red,
    Other,
}

struct FormObservation {
    value: String,
    border: Border,
}

trait GreetingProtocol {
    fn open_form(&mut self) -> FormObservation;
    fn submit_and_observe(&mut self) -> FormObservation;
}

struct GreetingDsl<D> {
    driver: D,
    after_submit: Option<FormObservation>,
}

impl<D: GreetingProtocol> GreetingDsl<D> {
    fn given_i_see_the_empty_text_input(&mut self) {
        let initial = self.driver.open_form();
        assert!(initial.value.is_empty());
    }

    fn when_i_click_the_submit_button(&mut self) {
        self.after_submit = Some(self.driver.submit_and_observe());
    }

    fn then_i_see_a_red_border_around_the_input(&self) {
        let observed = self.after_submit.as_ref().expect("observe the submission");
        assert_eq!(observed.border, Border::Red);
    }
}

struct GreetingSpec<D> {
    form: GreetingDsl<D>,
}

#[ewe_specs::specification(tests = greeting_tests)]
impl<D: GreetingProtocol> GreetingSpec<D> {
    fn new(driver: D) -> Self {
        Self {
            form: GreetingDsl { driver, after_submit: None },
        }
    }

    #[scenario]
    fn submit_empty_input(&mut self) {
        self.form.given_i_see_the_empty_text_input();
        self.form.when_i_click_the_submit_button();
        self.form.then_i_see_a_red_border_around_the_input();
    }
}

greeting_tests!(web, WebGreeting, WebGreeting::new());
greeting_tests!(ios, IosGreeting, IosGreeting::new());
greeting_tests!(android, AndroidGreeting, AndroidGreeting::new());
greeting_tests!(desktop, DesktopGreeting, DesktopGreeting::new());
```

The driver captures the first settled result of that submission, including an absent or wrong border. It does not wait for red.
The `ewe_specs` 0.4.0 macro takes the module name first. A module-level invocation above generates names such as `web::submit_empty_input`.
Check the exact names with `cargo test --test <target> -- --list`. [Macro registration example](https://docs.rs/ewe_specs/0.4.0/ewe_specs/)

## Fixtures and observations

Use dedicated hello, greeting, and gallery fixtures. Give each case its own application start and state.
Keep the fixtures separate from Todo installation, identifiers, data, and running processes. Reuse the existing driver interfaces where they fit.
The host inventory confirms both Todo applications on the iPhone 17e simulator. Android has no connected device in that inventory.
The inventory provides no story runtime results. [Raw observations](observations.md)

| Feature | Evidence |
| --- | --- |
| Hello | Trace the exported shared view definition into each host build. Record the same source and build inputs for the three hosts. Observe exact visible text in each target, including a real desktop window. Matching text alone does not establish shared origin. |
| Greeting | Observe the empty input above Submit. Sample the painted border or computed browser style to distinguish absent, red, and other colors. Record the value after keyboard input and observe that the error border clears. Submit distinct values and verify the exact corresponding text in a visible modal. |
| Gallery | Compare visible geometry for the main image, side arrows, and horizontal thumbnail row. Measure thumbnail opacity or sample the rendered fade. Capture the image position before, during, and after Next. Require observed movement and the expected final image identity. Check Previous and thumbnail selection against independently known fixture identities. |

Collect observations through the host's public interaction path. Use frame completion or bounded observation windows to take samples.
Keep frame traces as transport evidence and rendered observations as visual evidence.

## Host boundaries

| Host | Proposed driver boundary |
| --- | --- |
| Web | Use `foundation_browser` Page and Locator for navigation, pointer input, and keyboard input. Read rendered geometry, computed styles, or captured frames from the browser. [Page](../../../../backends/foundation_browser/src/browser.rs#L172) · [Locator](../../../../backends/foundation_browser/src/locator.rs#L27) |
| iOS | Use the application entry point and the `XCUIApplication` pattern for real simulator input, control queries, and visual evidence. [Todo simulator example](../../../../backends/foundation_ui_native/examples/ui_todo/ios/todo_on_device/UITests/TodoTests.swift) |
| Android | Use the existing Rust device Screen boundary on a connected emulator or device. Compare visible nodes and capture rendered frames where tree data cannot show the paint or animation. [Rust device Screen](../../../../backends/foundation_ui_native/src/tasks/device/android.rs#L23) |
| Desktop | Exercise the production Zed user interface framework (GPUI) window. Keep in-process accessibility activation, pointer input, keyboard text, visual output, and operating system accessibility export as separate observations. [Pinned window action handling](https://github.com/zed-industries/zed/blob/46375fbf64574f01dc08fd2d2998aa7bbb7f0377/crates/gpui/src/window.rs#L7684-L7744) · [Recorded native counter check](../../../../specifications/92-desktop-renderer-decision/features/01-backend-evaluation/feature.md#macos-counter-result) |

The pinned GPUI source includes window accessibility actions and a test platform. The latest inspected upstream revision adds a public test-window method that simulates enabling accessibility.
Enabling accessibility does not activate a control. The latest window action handler is crate-private.
Verify the supported input path on the pinned version before choosing the desktop driver. This plan assumes no dependency upgrade.
[Pinned test context](https://github.com/zed-industries/zed/blob/46375fbf64574f01dc08fd2d2998aa7bbb7f0377/crates/gpui/src/app/test_context.rs#L183-L211) · [Upstream activation method](https://github.com/zed-industries/zed/blob/bfd215d8096f3d7fbcceb0e3e370b0781bc0bf85/crates/gpui/src/app/test_context.rs#L1067-L1072) · [Upstream action handler](https://github.com/zed-industries/zed/blob/bfd215d8096f3d7fbcceb0e3e370b0781bc0bf85/crates/gpui/src/window.rs#L8069)

## Scenario parity

1. List the applicable hosts beside each approved scenario. Treat a Scenario Outline row as a distinct case with its named host.
2. Map each applicable `(scenario, host)` pair to one full Cargo test name. Reject missing pairs, duplicate pairs, reused test names, and extra mappings.
3. Verify each mapping against the feature's registered source and test target. Compare the expected names with the Cargo test inventory.
4. Run the tests with their named host prerequisites. Collect the results for each pair across hosts and require every expected pair to pass.
5. Report missing hosts, failed setup, ignored tests, filtered tests, and failed behavior as incomplete evidence. Keep the specification lock pending until the required review and evidence are ready.

[Current scenario parity check](../../checks/03-scenario-parity/check.md)
