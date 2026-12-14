# Find a row evidence

[Story](STORY.md) · [Scenarios](features/01-outcome.md) · [Technical plan](plans/01-outcome.md)

The collection uses stable row keys and renders at most ten rows on each page.
A page change replaces the named rows subtree. The selected row key stays in the application.
The new subtree has new node handles. The runtime rejects actions from the disposed rows.

| Scenario | Shared frame checks on macOS |
| --- | --- |
| Row 50 is selected | The first page keeps Row 50 selected. Returning shows the same key. Next selects Row 51 on the next page. |
| I see an empty message and no selection | The empty view shows No rows and No row selected. |
| Find the same item after a list change | Inserting a row on the first page changes the order. Returning still selects Row 50, followed by Row 51. |

The three scenarios run through Desktop, iOS and Android application frames.
Ten Base tests and 19 Explorer integration tests pass. A focused runtime test verifies that a named replacement rejects duplicate names and keeps unrelated handles.

Headless Chromium passes all three cases in Local and Server modes. The checks use the generated web application and the Rust server.
The first web build rejected a stale receipt after source drafts arrived during preparation.
Live native hosts, scrolling input and assistive speech stay open.
