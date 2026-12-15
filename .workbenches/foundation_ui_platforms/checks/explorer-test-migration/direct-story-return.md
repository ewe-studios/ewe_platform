# Return to Stories from a direct language page

[Issue 2558](https://github.com/ewe-studios/ewe_platform/issues/2558) tracks the catalog selection.
The check uses the [language story](../../stories/01-read-in-my-language/STORY.md) and its [Apple routes](apple-language.md).

The [integration test][test] requests the focused-command page with native iOS client settings.
It changes the language to French and selects Back to stories.
It checks the Stories tab and opens the missing-command story.
It checks that the second story uses French for the counter and keeps File for the untranslated command.
It also checks that an ordinary catalog start selects Components.

The test uses the public view renderer, mount observer and action dispatcher.
It runs in-process on macOS 27.2.1. The Apple simulator check is separate.

## Run the check on the Mac

Run the following command from the `foundation_ui` worktree.

```sh
CARGO_HOME=/Volumes/MacSSD/worktrees/foundation_ui/cache \
  cargo test --locked -j 2 -p component_explorer --test integration \
    server_sessions::direct_native_language_route_returns_to_stories -- --exact
```

Before the change, the test reaches the catalog and finds the Stories tab unchecked. The test exits with code 101.
The direct language route now sets Stories as the initial catalog section for its document.
The existing mount checks verify the Back to stories action before the catalog opens.
After the change, the focused test passes on the Mac.
The 28 signed catalog routes also pass.
The related checkbox story retains its selection after return.
The signed settings update stays in its document, and the browser catalog replaces its mounted settings view.
The five checks pass in 33.62 seconds. Formatting and patch checks pass.

[test]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/server_sessions.rs
