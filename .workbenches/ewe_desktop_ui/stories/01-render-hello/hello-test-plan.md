# Story 01 test plan

The owner approves implementation and places the executable specification in `backends/foundation_ui_native/tests/acceptance/hello/`.
The native crate owns the test, fixtures, step language, and protocol drivers.

One application author defines a Foundation view once. Opening that application shows `hello` on desktop, web, iOS, and Android.
The [approved feature](features/01-display-shared-text.md) supplies two scenarios and four cases.

The owner adds Android to the shared-view outline and groups the four protocol drivers with the specification.

## Executable specification

The following Rust excerpts show the proposed domain-specific language (DSL).
Each scenario creates a local `HelloDsl` that borrows the fixture's protocol driver.
The DSL holds the observation for that scenario. Each step call corresponds to one Gherkin step.
The outline fixture supplies its example row. Read the target before borrowing the driver.

```rust
#[scenario]
pub fn open_the_shared_view_in_a_real_desktop_window(&mut self) {
    let mut dsl = HelloDsl::new(self.fixture.protocol_driver());
    dsl.given_i_define_one_view_that_says("hello");
    dsl.when_i_open_it_on_desktop();
    dsl.then_i_see_in_the_window("hello");
}

#[scenario]
pub fn open_the_same_view_on_web_ios_and_android(&mut self) {
    let target = self.fixture.target();
    let mut dsl = HelloDsl::new(self.fixture.protocol_driver());
    dsl.given_i_use_the_same_view_as_my_desktop_application();
    dsl.when_i_open_it_on(target);
    dsl.then_i_see_in_the_view("hello");
}
```

Register the first scenario with the desktop fixture.
Register the same outline with the web, iOS, and Android fixtures.
Keep the body independent of the driver type. Give each scenario its own specification block and generated registration macro.
The proposed fixture registrations use the existing `ewe_specs` fixture form:

```rust
desktop_hello_tests!(desktop, DesktopHelloFixture);
shared_hello_tests!(web, BrowserHelloFixture);
shared_hello_tests!(ios, IosHelloFixture);
shared_hello_tests!(android, AndroidHelloFixture);
```

Cargo must list `desktop::open_the_shared_view_in_a_real_desktop_window`, `web::open_the_same_view_on_web_ios_and_android`, `ios::open_the_same_view_on_web_ios_and_android`, and `android::open_the_same_view_on_web_ios_and_android`.
The parity check must accept the shared method name and require all three full names for the outline.

## Fixture and driver responsibilities

- The consumer fixture defines one Rust view with the framework's text element. Each host opens that same definition through the application's registered action.
- The Given step establishes the shared fixture. Check its source and entry point across the four builds. For a separate origin check, change only the shared text in an isolated fixture copy. Rebuild all four hosts. Each must display the changed text. Run the approved scenarios against the original fixture.
- The When step opens the application through the selected protocol driver and retains the observation of that opening.
- The Then step checks the visible text in the receiving view or window. The DSL owns the expected text.
- The driver opens the host, waits for its first rendered view, and reads its output. It must report absent or incorrect text.

## Implementation context and acceptance evidence

The proposed platform wrapper selects the presentation for the receiving platform. It returns a typed view to the existing action.
The action sends that view through its receiver using `full_view`. The desktop renderer belongs in `foundation_ui_native`.
The Hello fixture can use the default shared presentation on all four platforms. [Existing action](../../../../backends/foundation_ui_project/templates/mobile-rust/src/lib.rs#L18) · [Full-view placement](../../../../backends/foundation_ui_runtime/src/view/render.rs#L214)

| Case | Required observation |
| --- | --- |
| Desktop | Open the consumer in a real GPUI window. Read the displayed text from the window and capture its rendered content. GPUI is Zed's Rust user interface framework. |
| Web | Open the consumer with `foundation_browser`. Use a locator to check that the text is visible and reads exactly `hello`. |
| iOS | Launch the consumer on the simulator. Use the existing Apple application test interface to read the visible text. |
| Android | Launch the Compose consumer on an emulator or device. Read the visible text from its rendered screen. |

Check the Foundation text operation at the framework boundary as supporting evidence. Preserve the four real host observations as the story result.
An empty window, an inaccessible host, or a view that displays different text cannot pass.
Record the test name, host, and result for each case. Record any host that cannot run.

[Host research](../../tasks/02-research-rendering-and-input/observations.md) · [Browser fixture](../../../../examples/ui_todo/tests/support/browser_server.rs#L15) · [iOS test](../../../../examples/ui_todo/ios/todo_server/UITests/TodoTests.swift#L275)
