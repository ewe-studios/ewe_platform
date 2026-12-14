# Placement notes

## Index

- [Package ownership](#package-ownership)

## Package ownership

A Cargo package can keep a separate manifest inside another crate.
Keep existing package boundaries when the application has separate browser builds or test targets.

## Preserve package contents

Check each publishing parent with `cargo package --list` before and after the move.
A workspace manifest in the example directory can hide a parent's existing Rust examples.
The [llama-cpp workspace](../../infrastructure/llama-cpp/examples/.workspace/Cargo.toml) keeps its manifest in a separate directory.
The parent still includes [usage.rs](../../infrastructure/llama-cpp/examples/usage.rs).

## Select the tab before browser input

A browser can accept a click in a hidden document.
A hidden document can delay rendering and prevent a screenshot.
Select the tab before a user action in the private headless browser.
Verify document visibility for both tabs. Keep the background database connection open.
The [storage check](../../backends/foundation_db/integration/browser_rusqlite/tests/host/mod.rs) separately tests the shared connection during owner loss.

A visible browser can take desktop focus when it activates a tab.
The Gallery test activates tabs only in its private headless browser.
In visible mode, a background tab can still delay a click or screenshot.
The test does not move the desktop pointer or bring the browser to the foreground.

## Check example output

A successful process exit can hide a rendering error.
Run each template program and check the rendered text.
Reject an unknown field by propagating the render error from the program entry point.
Keep each invalid syntax fixture specific to the parser that it tests.

## Build every llama.cpp target

The [multimodal application](../../infrastructure/llama-cpp/examples/mtmd/Cargo.toml) declares an example target.
A default workspace build skips it. Use `--all-targets` to link it.
The static helper needs the hash archive from the CMake build directory.
CMake does not install that archive with the public libraries.

## Diagnose the readiness deadline

The Gallery readiness check waits 15 seconds.
The browser database allows 30 seconds for startup and 30 seconds for lock acquisition.
A failed readiness assertion cannot identify a database timeout by itself.
Record which navigation failed, elapsed time, document focus, visibility, startup state and origin lock counts.
A held Web Lock and a pending Web Lock are normal when one tab owns the database and another waits.
These origin totals do not identify the connection owner.

## Keep request data inside the recovery test fixture

Checking the forwarded query and action does not require sending them back to the client.
Compare them inside the fixture and return a fixed success or failure message.
An action of the same length with different bytes checks that the fixture compares the body contents.
