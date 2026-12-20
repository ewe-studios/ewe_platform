# Refresh the full desktop Explorer

[Issue 2734](https://github.com/ewe-studios/ewe_platform/issues/2734) · [Goal](../GOAL.md) · [Catalog](../stories/01-read-in-my-language/features/02-catalog.md)

On 20 December 2026 the owner specifies automatic refresh of the current page.
An explicit command or the top-right Reload catalog button resets the whole catalog.

## Outcome

I open the whole desktop catalog once. I change the server, rebuild it and restart it at the same address.
The same window shows the updated current page without another click. No component name is necessary at startup.

## Visual target

![Kit Accordion with both groups](../design/explorer-review/reference/light/02-accordion.jpg)

Use this page for one restart check. Also open the full catalog and a story.
The [catalog plan](component-explorer.md) defines the visual checks. Keep the Foundation navigation and window.

## Connection

A root is the whole page, including navigation. A session holds the current server state for one window.
A generation identifies which connection owns a reply.

The desktop keeps its window while the service replaces the page.

```mermaid
sequenceDiagram
    Desktop->>Server: Open component_catalog and start a live subscription
    Server-->>Desktop: Full page and current service identity
    Desktop->>Server: Select a component or story
    Server-->>Desktop: Update the selected page
    Note over Desktop,Server: The server restarts
    Desktop->>Server: Reconnect and request the current route
    Server-->>Desktop: New session and complete page
    Desktop->>Desktop: Replace the root and discard obsolete replies
```

## Implementation

1. Use the existing server option and the registered catalog action. Keep local mode independent.
2. Subscribe to live updates for the whole window. Keep component subscriptions active for their own lifetimes.
3. Keep the last complete page visible during disconnection. Retry with the configured delay and cancel on close.
4. Start a fresh signed session after restart. Send only the validated public route. Restore the current component, story or catalog.
5. Show Reload catalog at the top right in server mode. Expose the same full reload through a programmatic command.
6. Replace the complete root and its action bindings together. Discard old replies and subscriptions.
7. Keep the listener on loopback. Never replay edits or old signed actions after restart.
8. Document the build and restart commands. Changes to the native renderer or bundled themes require a desktop rebuild.

## Acceptance

```gherkin
Feature: Keep the desktop open through a server restart
  Scenario Outline: Refresh the complete page
    Given the server supplies the full desktop catalog
    And I open <page>
    When I replace the server at the same address with a build that changes the page
    Then the same window shows the updated <page> without another click
    And I can open a different page through the new session
    And a delayed reply from the old server cannot change the page

    Examples:
      | page |
      | Components |
      | Accordion |
      | Stories |
      | A registered story |

  Scenario: Request a fresh catalog
    Given I open a component from the server
    When I press Reload catalog at the top right
    Then the same window shows a fresh catalog
    And I can open Stories

  Scenario: Reload the catalog from code
    Given I open a story
    When the application requests a full reload
    Then the same window shows a fresh catalog

  Scenario: Remove the selected page
    Given I open a component in the desktop catalog
    When the next server build removes that component
    Then the same window shows the catalog
    And I can select an available component
```

Check two restarts, a temporary outage, stream cancellation, and independent windows.
Compare the process identity and the visible content before and after restart.
