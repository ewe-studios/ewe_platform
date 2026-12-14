# Keep the selected thumbnail visible

The owner requests completion of the listed Gallery fixes on 14 December 2026.

This correction covers [arrow navigation](../features/01-show-and-browse-the-gallery.md) and [issue 2227](https://github.com/ewe-studios/ewe_platform/issues/2227).
Use the [desktop layout](../design/gallery.png), [small screen](../design/gallery-mobile-light.png) and [transition](../design/gallery-slide.png).
Keep the row, selected marker and main image in their current positions on the page.

The row moves only far enough to reveal the selected thumbnail.

```mermaid
flowchart LR
    A[Next or Previous] --> B[Apply new selection]
    B --> C{Selected thumbnail fully visible}
    C -->|Yes| D[Keep row position]
    C -->|No| E[Reveal the clipped edge inside the row]
```

```gherkin
Scenario: Keep the current thumbnail visible across the row
  Given the thumbnail row contains more items than the window can show
  When I click Next until the current item passes the right edge
  Then the entire current thumbnail appears inside the row
  And the main image matches the selected thumbnail
  When I click Previous until the current item passes the left edge
  Then the entire current thumbnail appears inside the row
  And the page keeps its vertical position
```

1. Reproduce the failure in Local and Remote modes with real arrow clicks.
2. Record the row bounds and the current thumbnail bounds after each click. Never scroll from the test.
3. Preserve the row position across a view replacement. Correct horizontal clipping after the selection frame.
4. Use named targets. Keep focus on the active control. Leave manual scrolling alone during unrelated updates.
5. Test both ends, intermediate items, a narrow window and the notification timer.
6. Run the full headless Gallery checks. Record the before and after evidence.
