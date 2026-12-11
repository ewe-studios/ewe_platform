# Observe the open view

The inspection tools measure the open application on each supported host.
The report identifies the selected document or window and the source of the measurements.

```gherkin
Feature: Observe the open view

  Scenario: Refresh observations after a browser edit
    Given an open page has a skipped heading level
    When I correct the heading in that page
    Then a new capture clears the finding
    And an evaluation of the original snapshot still detects the skipped level

  Scenario: Read named text and bounds in a selected native window
    Given a native application displays named text
    When I read the selected window
    Then the observer reports the text and its measured bounds
    And a capture identifies its scope

  Scenario: Report missing heading semantics
    Given a native observer reports text and bounds without heading levels
    When I check that window for skipped headings
    Then the result is unknown
```

The browser suite uses Chrome DevTools Protocol (CDP).
The desktop suite opens a native window through Zed's GPUI framework.
The Android and iOS Rust cases read reports and captures that the device suites produce.

[Browser specifications](../../../../../backends/foundation_inspect/tests/acceptance/mod.rs) · [Native window specifications](../../../../../backends/foundation_ui_native/tests/inspection_spec/mod.rs)
