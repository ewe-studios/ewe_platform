# Render hello

## Product goals

[Share user interfaces across platforms](../../GOAL.md#what-we-want).

## Context

Hypertext Markup Language (HTML) describes the shared view.
GPUI is Zed's Rust user interface framework. It displays the view in a native desktop window.

## Owner's outcome

As an application author, I want the same HTML view to show `hello` on desktop, web, and iOS.

## Start

The application has one HTML view with the visible text `hello`.

## Behaviours

- `foundation_ui_native` renders the view in a real GPUI desktop window.
- The web and iOS renderers show the same view.

## Examples

### Example - Open the same view on each target

I write an HTML view that says `hello`. I open it in a desktop window, on the web, and on iOS. I see `hello` each time.

#### Narratives

1. I define the HTML view with the text `hello`.
2. I open the desktop application and see `hello` in its window.
3. I open the same view on the web and see `hello`.
4. I open the same view on iOS and see `hello`.

#### Activities

- Define the shared view.
- Open the view and read its text on each target.

## Entities and aggregates

The shared view contains the HTML and its text. Each target displays that view in its own application surface.

## Acceptance scenarios

```gherkin
Feature: Render hello

  Scenario: Open the shared view in a real desktop window
    Given an HTML view with the text "hello"
    When foundation_ui_native opens the view on desktop
    Then a real GPUI window displays "hello"

  Scenario Outline: Open the same view on web and iOS
    Given the same HTML view used by the desktop application
    When I open the view on <target>
    Then the view displays "hello"

    Examples:
      | target |
      | web    |
      | iOS    |
```

## End

The user sees `hello` on each of the three targets.

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | Framework tests | after-feature | Exercise the shared view through the public renderer interfaces. |
| 02 | Consumer demonstration | after-story | Open the same view in a real GPUI window, on the web, and on iOS. |

## Authority and boundaries

The framework crates own the renderer tests in their `tests/` directories. A separate consumer example shows how to open the shared view.
The target checks are pending.
