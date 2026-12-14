# Return to my workspace evidence

[Story](STORY.md) · [Scenarios](features/01-outcome.md) · [Technical plan](plans/01-outcome.md)

The application keeps one selected workspace key. The tab strip and its menu read the same key.
Changing the selected tab updates named properties. It keeps the note field mounted while its panel is hidden.
The browser moves Notes into the menu when the viewport narrows. The Notes panel stays selected.

| Scenario | Browser Local and Server | Native |
| --- | --- | --- |
| I see my notes again | Both runs reach the assertions for the same note field, draft and selected tab. The Notes tab has focus. | The Desktop, iOS and Android frame contracts keep the named note field. Restoring focus to an earlier control within Notes still needs proof. |
| I see the same Notes tab once | Both runs select Notes through the real overflow menu and verify one accepted change. | The frame contracts verify that Notes and Photos cannot both be selected. Live window checks stay open. |
| Keep the selected tab in a narrow window | Both runs reduce the viewport from 900 to 330 pixels. The selected Notes panel stays open and the menu exposes Notes. | The narrow fixture puts Notes in the menu. Actual native window resize remains open. |

On macOS, eight shared tests, 18 default integration tests, and 20 desktop-enabled integration tests pass.
Strict lint passes for the selected components and Explorer. The Swift renderer source parses.
The standard WebAssembly build succeeds and includes the shared Explorer stylesheet.
Both Chromium checks pass in the combined Explorer run. Earlier runs reached all assertions before the processes returned status 2 during browser close. [Issue #2272](https://github.com/ewe-studios/ewe_platform/issues/2272)

The browser uses the existing segmented control's pressed-state semantics. A tab-list role and roving focus need host evidence.
Live native checks, both themes and assistive speech remain open.
