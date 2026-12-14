# Desktop workspace navigation

The first macOS simulated desktop run reproduces six failures.
The first corrective run passes five checks. Welcome receives focus but its viewport fails to scroll.
The final macOS simulated run passes all six checks with zero ignored.

| Control | Verified desktop behavior |
| --- | --- |
| Accordion | Open with Enter. Keep the opener focused and visit enabled content with Tab. |
| Collapsible | Restore the named opener when a pushed frame closes around a focused child. |
| Breadcrumb | Expose the route as a link. Keep the mirrored divider and measured right-to-left order. |
| Tabs | Move focus past a locked tab. Space selects. Return to a panel and restore its last named child. |
| Welcome | Scroll the introduction after text selection. Copy the selected text to the simulated clipboard. |

The scope includes the existing named Accordion, Collapsible, Breadcrumb, Tabs, and Welcome controls.
Physical input and operating system assistive technology remain separate.

[Check steps](check.md) · [Findings](learnings.md) · [Issue #2367](https://github.com/ewe-studios/ewe_platform/issues/2367)
