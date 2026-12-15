# Story 01 on macOS

[Story](../../stories/01-read-in-my-language/STORY.md) · [Desktop test procedure](../../stories/01-read-in-my-language/desktop-evidence.md)

GPUI is the desktop rendering library. A nonactivating AppKit panel presents the application without requesting foreground focus.

## Hosted test on 14 December 2026

[GitHub job 151472220452](https://github.com/ewe-studios/ewe_platform/actions/runs/49233658867/job/151472220452)
runs [revision 61c01fc86](https://github.com/ewe-studios/ewe_platform/commit/61c01fc866f3981abd365d7f4dd29cad391d1aa1).
The job reports success for the Component Explorer desktop tests.

| Check | Local | Server |
| --- | --- | --- |
| File keeps application focus after the list and language updates | Pass | Pass |
| The accessibility service reports Fichier and the original file name | Pass | Pass |
| Enter opens the menu once | Pass | Pass |
| The command moves right in Arabic and returns left in English | Pass | Pass |
| The language reply arrives before the file update in French and Arabic | 2 of 2 | 2 of 2 |
| The file update arrives before the language reply in French and Arabic | 2 of 2 | 2 of 2 |
| VoiceOver speaks the new command name | Open | Open |
| A normal foreground window runs the same checks in isolation | Open | Open |

Both modes report horizontal positions of 20, 949 and 20 for English, Arabic and English again.
The Server tests each start a separate loopback service.
The [desktop test](../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/desktop.rs) checks the focus handle and the menu count.
The [runner](../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/desktop/runner.rs) checks each child process and its completion message.

## Remaining work

Use a dedicated macOS session for VoiceOver and the [normal window check](https://github.com/ewe-studios/ewe_platform/issues/2269).
Keep the owner's foreground application and input devices unchanged.
