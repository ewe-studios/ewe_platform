# Correct a value evidence

[Story](STORY.md) · [Scenarios](features/01-outcome.md) · [Technical plan](plans/01-outcome.md)

The Explorer form uses named text fields and a named submit action.
The shared parser accepts a whole number in the current locale. It rejects extra text and incorrect grouping.
A rejected submission updates the quantity message. The host keeps both fields and their current drafts.
The first accepted submission produces one order. Another submission leaves that order unchanged.

| Scenario | Shared checks on macOS | Live host checks |
| --- | --- | --- |
| I see which quantity I can use | The native frame contract shows the range error and keeps both named fields. | Headless Chromium passes in Local and Server modes. Live native hosts remain open. |
| My order uses the corrected quantity once | The native frame contract accepts 1,250 and keeps one order after a repeat submission. | Headless Chromium passes in Local and Server modes. Live native hosts remain open. |
| Correct a number with trailing text | The native frame contract reports the quantity error and keeps both named fields. | Headless Chromium passes in Local and Server modes. Live native hosts remain open. |

The Rust tests run the local examples and signed Server submissions with Desktop, iOS and Android frames.
The desktop-enabled integration suite passes 18 tests.
Seven shared state tests pass. They check grouping, locale digits, endpoints and invalid input.
The two form browser tests pass. They check pointer submission, Enter, retained draft text and unchanged input identity.
The standard design and release conditions still require focus, mobile keyboard, accessible error descriptions and both themes on each host.

The private name stays in the host input. A name edit sends no action request.
An earlier Server run loses a submit while the draft edit can occupy the document action slot. The form now submits only the quantity.
