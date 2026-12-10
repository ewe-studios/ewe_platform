# Learnings

## Index

| ID | Topic | Unit | Date |
| --- | --- | --- | --- |
| 01 | Scenario parity accepted Python in a Rust workbench | Specification checks | 2026-12-08 |
| 02 | Fixed acceptance paths became stale | Specification checks | 2026-12-08 |
| 03 | Story structure and executable evidence need separate checks | Story review | 2026-12-08 |
| 04 | Desktop example evidence has limits | GPUI research | 2026-12-08 |
| 05 | Acceptance driver research precedes implementation | Task 02 | 2026-12-08 |
| 06 | An idle event stream blocked the desktop window | Story 01 | 2026-12-09 |
| 07 | Test routes must share the application's route table | Story 01 | 2026-12-09 |
| 08 | A capture must use the observed macOS window | Story 01 | 2026-12-09 |
| 09 | Prepared responses need a separate route namespace | Story 01 | 2026-12-09 |
| 10 | Browser view requests need explicit media types | Story 01 | 2026-12-09 |
| 11 | Android dedicated streams need capability headers | Story 01 | 2026-12-09 |
| 12 | Swift dedicated streams need capability headers | Story 01 | 2026-12-09 |
| 13 | Full-size Swift views must use their parent size | Story 01 | 2026-12-09 |
| 14 | A test service can use a public fixture | Story 01 | 2026-12-10 |

## 01. Scenario parity accepted Python in a Rust workbench

The old parity check matched words in scenario and test names.
When it found no Rust test declarations, it accepted Python function names from the same document.
The check did not read the workbench stack or run the tests.
The embedded Python draft could pass without producing evidence that the desktop behavior worked.

The revised parity check requires Rust test results for the mapped scenarios.
A separate syntax review reads the declared stack and the actual code in documents and source.
This review also finds Python code with a Rust fence label or a Rust file extension.
The syntax gate detects changes to the scope or reviewed files by comparing content digests.


## 02. Fixed acceptance paths became stale

The previous checks named specific Rust files. Removing the checklist draft left those names without their files.
Feature metadata now identifies the Rust source, Cargo package, and integration test target.
Scenario parity checks the registration and runs the target.
A story without feature documents has no scenario parity result.

## 03. Story structure and executable evidence need separate checks

The story records describe the person's situation and the events in each example.
The feature records describe the same observable results with Gherkin scenarios.
The documentation check verifies links and code fences. A text review verifies where the examples and scenarios appear.

Scenario parity stops at missing acceptance registration for all three features.
The records still need Rust test mappings and results. The demonstrations still need observations from the rendering targets.

## 04. Desktop example evidence has limits

The standalone GPUI counter provides native window and input evidence on macOS.
The cookbook source shows how a root retains screens, how a view owns input, and how a parent receives a selection.
The cookbook launch provides no measured zoom result. These records provide no acceptance results for the Foundation stories.

The owner discussed the evidence and specified stable receiver names and explicit command targets.
The original discussion did not approve the recovered notes. The owner approved the five notes and three stories in a later message.
The approval check matches the owner message in the session archive.

## 05. Acceptance driver research precedes implementation

The team pauses its first acceptance driver draft for research.
The [research task](tasks/02-research-rendering-and-input/task.md) tracks the source trace, existing tests, and raw host observations.
Story 01 uses real rendering hosts for its acceptance tests.

## 06. An idle event stream blocked the desktop window

The desktop read the initial view successfully. It then waited for the next server event in the window thread.
A process sample showed that the asynchronous stream adapter used a blocking queue read.
The test stopped its own child process after the accessibility probe timed out.

The parking adapter now yields until a producer supplies data. It still reports connection progress and errors.
The desktop entry point keeps the Valtron runtime alive for the duration of the window.
The fixture and the ordinary server both push a new greeting into the same window.

## 07. Test routes must share the application's route table

The test server compared the raw request path to its route names.
A stream request includes a query string. The comparison returned a not-found response for that request.

The fixture now registers routes in the running application's route table.
The dispatcher separates the query string from the path and releases its read lock before it calls the handler.
A test registers a new route while another response remains open.


## 08. A capture must use the observed macOS window

The first onscreen window from a process can differ from the window that exposes the named Accessibility element.
The observer matches the Accessibility window to the same process, title when available, and window bounds.
It rejects an ambiguous match and uses the selected window number for the capture.
The desktop test observes the splash, initial content, and pushed change in the selected window.
A two-window test captures each selected window at its own width.


## 09. Prepared responses need a separate route namespace

A prepared response uses the same live route table as the private preparation handler.
The test fixture accepts prepared targets only below `/app/`.
The browser fixture reads its assets from that namespace.
The ordinary server keeps the root asset paths.

The response stores repeated header values separately.
The Hypertext Transfer Protocol (HTTP) writer emits one Set-Cookie field per value.
The reader keeps each cookie intact when an expiry date contains a comma.

The native HTTP test client rejects custom methods before it sends a request.
A server routing test must use a client that can send the selected method.

## 10. Browser view requests need explicit media types

Browser navigation requests the HTML document. A frame loader requests frame bytes from the same address.
Without an explicit media type, the frame loader can receive HTML.
A chunked frame stream uses its own media type.

The browser tests verify request headers and preserve caller-provided values.
Run `node --test backends/foundation_wasm_ui/integration/test/*.test.js` to check the JavaScript runtime.
Run `ewe_ui task run wasm-bundle:runtime --check` to verify both generated browser bundles.

## 11. Android dedicated streams need capability headers

The Android channel factory used a capability header only on shared HTTP stream requests.
The service also needs platform capabilities when it returns frames to a dedicated stream.
The same factory now sends the header on both HTTP paths.

Run `gradle --offline -p mobile/android :ui:compileDebugKotlin` to check the Android user interface module.

## 12. Swift dedicated streams need capability headers

Swift now sets the media type and capability header on shared and dedicated HTTP stream requests.
The factory keeps a capability header supplied by the caller.
Run `swift test --filter ConnectionManagerTests` to build the package and check connection handling.

## 13. Full-size Swift views must use their parent size

The upper Hello greeting was partly covered in both the on-device view and the service view.
Accessibility exposed both labels even when some pixels were covered.
The nested full-height view took the screen container height. Its parent assigned a smaller height.

The Swift renderer now lets a full-size child fill the space its parent supplies.
The container test checks the painted pixels inside two finite parent regions.
The iPhone 17e simulator shows both full cards before and after a service update.
The local observation records both element bounds in one window.
[Renderer issue](https://github.com/ewe-studios/ewe_platform/issues/1748)

## 14. Select how to write the application view

The app can derive typed input and state from a request.
`MediaHtmlRoute` accepts a request-aware renderer and receives its view.
A browser shell wraps the Hypertext Markup Language (HTML) output.
The native frame uses the same original view.

A prepared reply can hide a mismatch between what the host requests and what the route sends.
The Hello fixture now passes the actual request to the media route.
It records the response used by the writer. The host still verifies the visible greeting.
The Android run recorded two initial requests before one subscription. The cause remains open.

## 15. Match generated mobile launchers to their runtime

The generated counter registers one index action and a separate Increment action.
The generated remote launcher defaults to the negotiated root route.
An action-backed service can select its route and action names as launch options.
The generated Rust counter uses the public index and interaction APIs of the candidate runtime.
The generated read-only launchers require candidate mobile packages.
[Mobile SDK release issue](https://github.com/ewe-studios/ewe_platform/issues/1731)

## 16. Distinguish response selection from client observation

The private test server records the selected route and response before delivery.
A gated request stays pending until the test releases it.
The server keeps published updates in a separate history.
The client observation proves that the open view changes after a stream update.
Shutdown releases pending requests and closes streams before clearing the recorded state.


## 14. A test service can use a public fixture

The test host installs its effects before it starts the stub.
The same public stub runs the Hello route and records the selected replies for the tests.
A pending request stays in the history until its route selects a response.
The next stub starts with empty history after shutdown.
The integration tests call the exported crate through the same API as another Rust crate.

## 17. Embedded Hello must not mount a remote stream

The Android launcher opens the shared Hello view inside a local screen.
The shared view always mounted `/live`, so the local channel factory returned `ChannelFailed`.
The view now receives an explicit entry mode. Embedded views omit the subscription.
Server-backed views retain the live greeting subscription and its assertions.
The regression checks both the embedded frame and Android visible text.
The hosted Windows desktop run separately failed to find an observable window or greeting.
Its observer reports only a generic timeout when UI Automation finds no matching element.
The next Windows change must expose whether a window, named element, value, or capture failed.

## 18. Windows acceptance needs stage-specific diagnostics

The first hosted Windows run built both desktop acceptance cases.
The local case timed out with a generic window-discovery message.
The remote case completed fixture preparation, then the observation task stalled.
The observer now records the process session, visible window handles and titles, and named UI Automation elements.
It also reports missing label values, missing bounds, and capture errors.
The current evidence does not prove which stage needs a functional change.
Issue #1819 tracks the next hosted diagnosis and repair.
