# Story review progress

## 2026-12-15

Both new [desktop checks](check.md) reproduced failures on macOS before the changes.
The quantity card lacked the named range hint. The French return button read “Composants”.
The changes reuse the form hint and translate “Back to stories” in French, Japanese and Arabic.

Both focused tests pass on macOS in the headless desktop host.
Local and signed Server runs check 1, 11 and 2000.
The language case verifies French, Japanese, Arabic and English, then returns focus to the original card.

The first route checks expected English on all 28 cards.
The updated list starts in French. Both route checks now require “Retour aux scénarios” for this case.
All 44 integration tests pass on macOS with no ignored tests.
This includes all 28 Local routes, all 28 signed Server routes and the invalid quantity regression.
