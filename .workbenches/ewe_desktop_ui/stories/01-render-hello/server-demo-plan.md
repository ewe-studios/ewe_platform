# Local and server rendering for Hello

The owner approves implementation of the local and remote demonstrations and the second desktop protocol driver.

## Goal

Try different greetings on web, desktop, iOS, and Android with the same installed clients.
Keep the local action available as a comparison.
Use the approved [Hello presentation](design/desktop-plan.md) for both paths.

## Demo

1. Open the local demo on a host. Its local action displays `hello`.
2. Open the combined demo. Rendering instructions place the local greeting above a separate named server view.
3. Change the greeting on the server while the client stays open.
4. The server sends the new greeting through the open stream.
5. Read the new greeting in the same window or screen.

The initial view declares the subscription with `mount-stream`.
The server reads editable content at request time. A text or supported layout change requires no client build or installation.
The clients render Foundation primitives they support. A new primitive can require a renderer update.

## Verification

Run the local and remote examples on web, desktop, iOS, and Android.
For the remote example, start a separate server process at a fixture-owned endpoint.
Give its initial greeting a value available only to that server.
After the initial greeting appears, release the prepared update from the test server.
Observe the new text through each real host driver. Keep the client process and the server running throughout.
Check that the server sends the update on the existing subscription while the client stays idle.
Run the local example with the demo server stopped and verify the local greeting.

## Approved implementation scope

Reuse Foundation action registration, frame handling, and the mobile remote host pattern used by Todo.
The combined demo keeps the local and server views visible together. The local regression also runs without a server.
Connect desktop updates to the open window. The current desktop frame entry opens a window from one frame.
Keep the protocol details inside each host driver. Express the shared observations in the scenario language.

## Desktop protocol drivers

Use one driver for the local desktop session and a second driver for the server session.
Both drive a real GPUI window and observe its accessible greeting.
The shared scenario calls its domain steps. Each driver supplies the matching steps through the same interface.

The server fixture owns the server process, its endpoint, and its editable greeting.
The remote driver starts the desktop client with that endpoint.
The client requests the complete initial view from the service.
The host opens the stream declared by the initial view.
The desktop renderer consumes the returned Foundation frame through its usual rendering path.
The driver observes the window after the first reply and after a second reply updates the same window.

## Approved desktop startup and multiple views

Open the desktop window with its bundled splash before application content arrives.
A full replacement with one view replaces the splash or previous content.
Application instructions can also place multiple named views in the same window.
Use the placement and target in each instruction to determine which content changes.
The Hello action supplies the local view above the server view.
A targeted reply updates the server view while the local view keeps its content.
Verify the splash with the first reply held back. Release the reply and observe both views.
Send a server update and verify both greetings in the original window.

### Application launch assets

The application supplies its splash image in `public/splash.png`.
Its `public/launch-theme.toml` supplies the light and dark background colors.
The project template supplies editable defaults. The application build bundles those files.
The desktop host loads the bundled application assets before the first view arrives.
Verify the override with a distinct application image while the first reply waits.
Then release the reply and verify that the application views replace the splash.

### Build and runtime configuration

The application build script calls the shared launch resource helper.
The helper reads the application assets, validates them, and declares its source files to Cargo.
Changing an image or launch theme triggers a rebuild of its bundle.
The renderer consumes the resulting bundle. The application can select a different source directory through the build helper.
Verify the normal build with a replacement image and changed colors. Verify that invalid input identifies the source file.

The application supplies its window settings, theme, accessible splash description, action names, and named view targets.
The host selects the server endpoint at launch. Tests inject their endpoints and wait settings.
Keep sample greetings and expected colors in the example and its tests.

### Desktop screen ownership

The window owns its root screen through a GPUI entity.
The root keeps entity handles for mounted regions that own independent interaction state.
Use the stable region name for routing and its current entity for delivery.
A remote refresh keeps its pending state and error in the receiving region.
A delayed reply cannot update a replacement region with the same name.
Verify that another region can respond while a remote request waits.

### Browser startup

Use the existing Hello fixture for both browser scenarios.
Use the framework runtime as the only WebAssembly module.
Supply the root mount and any required bindings or transport settings to `createApp`.
The first request for the server demo returns a complete Hypertext Markup Language (HTML) page.
The server renders both greetings from the shared view.
Verify that both greetings appear with JavaScript disabled.
With JavaScript enabled, call `app.boot()` to attach to the existing page.
Mount the stream for later updates. Startup must preserve the content from the first response.
A streamed update changes the lower greeting and preserves the upper greeting.
Check that the local scenario runs with the action server stopped.

### Desktop application entry point

Build the ordinary Hello desktop application from `hello/app/desktop/app.rs`.
The application selects the desktop renderer and its source of rendering instructions.
The embedded Rust core can supply instructions without a server.
The remote application supplies the service connection.
The desktop host manages the window, application splash, theme, and named views.
Rendering instructions establish each receiving view and its updates.
The launcher supplies no list of remote regions or test controls.
Keep the approved application artwork and window design.
The acceptance driver launches the same application and observes it through macOS accessibility.
The test server controls the first response and any delays.
Verify local startup without a server and a streamed update after remote startup.
Change a receiving region in the server response and verify the same executable displays it.
Use production startup, rendering, and accessibility code in the application.
Keep test controls in the driver or test server.
Any exception requires explicit owner approval before implementation.

### Program the remote stub before each scenario

The fixture owns a test server and a control client.
The control client sends each endpoint and its ordered replies to the test server before application startup.
The application receives the ordinary service address.
The test server answers real application requests and records which requests it receives.
Each scenario has its own response state.
Prepare the initial view and the update before opening the application.
After observing the initial state, tell the stub to publish the update. Observe both greetings in the same view.

Use the Hello application module to prepare the replies.
The fixture calls the application function directly or invokes its registered action with the scenario inputs.
It sends the resulting rendering instructions to the stub before the scenario steps run.
The stub serves the initial view and publishes the prepared update on the open subscription.
The scenario observes the greetings before and after the server changes its greeting.
Keep the expected greetings independent of the generated replies.

### Hello source layout

Keep the Hello application under `hello/app/`.
Group shared actions, views, theme, assets, server code, and platform entry points there.
Use `hello/app/desktop/app.rs` for the desktop entry point.
Keep scenario setup, protocol drivers, observations, and stub controls on the test side.
Tests import the application modules to prepare responses.
Application modules have no dependency on the acceptance drivers or stub.

### One initial action for all remote hosts

The Hello application defines one action that returns the complete initial view.
The action places the stream mount in the region that receives later updates.
The browser receives the complete document on its first request.
Desktop and mobile receive rendering instructions for the same view on their first request.
Each client mounts the complete view at its root and opens the declared stream.
Use one application stream address. The framework selects the representation for each subscriber.
Expose the existing stream mount as `<MountStream>` in the shared view syntax.
The server runs the action directly. Startup requires no remote action exchange.
The test fixture uses the same application action and supplies its output to the stub.

### Reusable test server for Hello

The fixture registers responses by request method and path on one in-process server.
Use the normal view response writer for a prepared application view.
The fixture publishes application messages through the live channel sender.
The channel assigns stream positions and encodes outgoing frames.
A private preparation route accepts the method, path, status, headers, and response body.
The application handler returns the prepared response or status 404 for an unknown route.
Keep application views and scenario expectations outside the stub.
Use Foundation channels for synchronization. Verify the same open subscription delivers the update.

### Android observation timeout

Use a shared asynchronous `with_timeout(future, duration, ctx)` helper from the Foundation timer module.
The helper uses the injected clock and returns a typed timeout error.
Keep the Android screen polling interval and the overall observation timeout separate.
Verify completion before the deadline and timeout with a pending future.

### Shared application router

Store the live Foundation router in an `Arc<RwLock<Router<S>>>`.
Expose a clone of the handle to the fixture before server startup.
Use the same router for request dispatch and later registration.
Release the read guard before invoking any handler or awaiting any operation.
Verify registration during an open stream and the normal missing-route and wrong-method responses.

Export the native handler connection as `foundation_http::Connection`.
Export `RouterHandle` and `WeakRouterHandle` for the live route table.
The fixture uses these public types for its handlers and later route registration.

Use shared HTTP types for the prepared method, target, status, and headers.
Register prepared responses only below `/app/`. The control route stays outside this namespace.
The browser fixture loads assets under `/app/`. The ordinary demo keeps its existing asset paths.
Use the HTTP framework to register the target and send the prepared response.
Record the actual request descriptors before forwarding each request.
Verify the method, target path, and stream query parameters on those descriptors.

### Scenario exchange history and shutdown

Give each scenario an ordered list of exchanges. Create an entry when the stub receives a request.
Pair the request descriptor with the typed response selected for that request.
Use the same status, headers, and body for recording and serving.
Record prepared assets, initial views, stream openings, preparation replies, and routing errors.
Mark control requests so application assertions can filter them.
A successful preparation records status 204. Invalid preparation records status 400.
Record missing routes and wrong methods using the router's decisions.
Keep the entry pending while a gate holds the response.
Attach each published stream update to its subscription. Verify receipt separately at the client.
Keep recording in the stub. Use the ordinary connection and response writer.
Have the fixture call the stub's shutdown method during scenario cleanup.
Stop active streams and wait for the server to stop before clearing scenario history and prepared routes.
Verify that two overlapping requests retain their own responses.
Verify that the next scenario starts with empty history and no prepared routes.

### One index action and negotiated rendering

The application registers one IndexView as its default action. Its web method supplies the index content.
Mobile and desktop use that method unless the view overrides their presentation.
An embedded host invokes the registered action directly. A remote host requests the same rendered index route.
The request selects the representation. The receiving platform selects the presentation.
The framework renders the index action output as a complete browser document or an Ewe FlatBuffers frame.
The author supplies neither separate route handlers nor separate document and frame encoders.

| Index request | Expected representation |
| --- | --- |
| Missing Accept header | Complete Hypertext Markup Language (HTML) document |
| Accept prefers text/html | Complete HTML document |
| Accept prefers application/vnd.ewe.frame | One Ewe frame |
| No supported representation is acceptable | Status 406 |

Respect media ranges, quality values, and explicit exclusions. Prefer HTML when both representations have equal preference.
Set Content-Type for the selected representation. Include Accept in Vary for cacheable responses.
Preserve existing capability negotiation and its cache requirements. Stream subscriptions keep their existing transport formats.
Verify mount-data and mount-stream clients send the correct headers for their payload and transport.

Use All scope, Host origin, and an implemented action by default. Preserve overrides and typed actions.
Give ordinary index views default state and input through a stable Rust interface.
Require an action name at compilation or generate it from the implementing type. Preserve existing explicit wire names.
Provide an awaitable rendering operation for ordinary views. Keep the existing synchronous placement helper available.
Move any necessary lint handling into the framework. Compile the example without a per-implementation lint exception.
Support desktop-only scope using the receiving platform during dispatch and capability checks.
Check mobile-only actions on mobile and desktop-only actions on desktop. Retain web-only and shared action behavior.

Run the same index request with absent, browser, frame, weighted, wildcard, excluded, and unsupported Accept values.
Verify the response content and media type. Verify default and overridden platform presentations independently.
Use the normal Hello application and generated starters. Verify embedded and remote startup through the existing host drivers.
Run the relevant Rust, browser, and mobile checks. Publish the skill's implementation status after verification.

The owner approves this index route plan with “Good plan, approved”.

### Execution origin and stream source

An action origin selects where the action runs. The index view declares its content and a named stream mount.
Use the same composition for the same application state in the embedded host and the service.
An embedded producer can deliver updates to the same mount as a service producer.
Bind the producer at host startup. Keep transport selection outside the application view.
A greeting action can receive its previous count and return the next greeting with the updated count.
Verify equivalent content from equal state on both paths. Verify an embedded update without a network service.

### Reusable server stub

Expose the in-process server stub through the test support of foundation_ui_native.
Let consuming tests prepare responses, control streams, inspect exchanges, and shut down through its handle.
Keep Hello content, splash expectations, and scenario assertions in the Hello tests.
Move the live preparation checks into crate integration tests with the _tests.rs file suffix.
Keep the open subscription while testing dynamic registration. Check invalid preparation separately.
Remove the probe traffic from the Hello scenario. Verify that Hello imports the public test support.

### Media selection for rendered routes

Use `MediaHtmlRoute` to select an HTTP representation before the framework writes the response body.
Give the route a request-aware renderer. The application supplies any action input or state.
For example, read an album identifier from the request and load its current state.
The wrapper receives rendered content. It does not create an action event.

The app can use `with_document` to supply a function from `Html` to `Html` for its document shell.
Without this function, the framework writes the rendered view directly.
Apply the function only to the HTML representation. The frame uses the original view.

The Hello service and fixture use the same `IndexView`. The Hello app supplies the browser shell.
Verify both representations for typed request data and non-unit state.
Verify HTML with and without a shell. Retain the existing media negotiation matrix.

### Exercise live representation selection

Register one request-aware Hello index route at `/` in each isolated fixture.
Let the real host request select the representation. The same registered route can serve a document or a native frame.
Record the response status and media type from the value sent to the host.
Hold the desktop initial response until the driver observes the splash in its window.

Check the first content and later stream update on Chromium, iOS, Android, and desktop.
Keep startup and subscription requests in the scenario history. Do not add control requests to that history.
In a separate technical test, send opposite and unsupported Accept values to the same route.
Check the exchanged response status, media type, and body.
