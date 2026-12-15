# Chromium language checks

Story 01 covers translated commands and messages, keyboard focus, and private names. These checks exercise real Chromium sessions.

- Local delivery serves the installed WebAssembly (Wasm) application. Each story starts at the root page and opens from the catalog.
- Signed Server delivery uses the loopback service. Each story starts at its original direct `/language/<story>` route.
- Each registration creates a browser profile and a service. The isolation check opens two tabs in one service.
- The shared steps compare visible text, accessible names, focus, and layout. The browser driver reads those values from the page.
- The registration test compares both the story list and translated card list with the Explorer case table.

[Story 01](../../stories/01-read-in-my-language/STORY.md) · [Browser registration](../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/browser/language/mod.rs) · [Shared scenarios](../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/browser/language/spec.rs) · [Same-session integration](../../../../backends/foundation_ui/examples/component_explorer/tests/integration/browser_language_session.rs)

## Original assertions and replacements

The two original batches open all seven routes. The original Server batch also checks a disabled command.
The separate Server isolation test checks two browser tabs.
The retired commands identify the browser tests at revision `5c6dd92c0`.
See the [historical Chromium report](../../stories/01-read-in-my-language/desktop-evidence.md#chromium-speech-while-the-command-keeps-focus).

| Original case or check | Replacement name in each applicable mode | Observations |
| --- | --- | --- |
| `focused-command` | `keeps_keyboard_focus_when_the_file_list_updates` | Check the English File text and accessible name. Use Tab to focus it. Refresh without moving focus. Check Archive and retained focus. |
| `focused-command` | `keeps_the_focused_command_through_language_and_list_changes` | Start with the updated file list and focused File command. Choose French. Check Fichier, its accessible name, retained focus, and translated navigation, files, options, refresh text, and counter. |
| `focused-command` | `opens_the_translated_file_menu_once` | Start with the focused French command. Open it with the pointer. Check one opening, the private file name, and retained focus. Take the capture. |
| `focused-command` | `clears_the_discarded_command_focus_when_returning_to_the_catalog` | Return while the French File command has focus. Check the translated Catalog and card, removal of the command, and cleared focus. |
| `focused-command` | `restores_the_translated_command_and_list_when_reopening_the_story` | Return to the French Catalog. Reopen the same story. Check Fichier, its accessible name, and Archive. |
| `focused-command` | `refreshes_the_list_after_reopening_the_story` | Reopen the French story with Archive. Refresh to Notes. |
| `focused-command` | `reads_the_english_command_after_returning_to_english` | Reopen the French story and refresh to Notes. Choose English. Check File, its accessible name, Language, the English counter, and the original file name. |
| `missing-command` | `uses_the_original_command_when_a_translation_is_missing` | Choose French. Check French navigation, English File text, and its accessible name. |
| `missing-command` | `opens_the_fallback_file_menu_once` | Start with the fallback command in French. Open the menu. Check one opening and the private name. Take the capture. |
| `updated-list` | `keeps_the_translated_command_when_the_list_updates` | Check Fichier text and accessible name before and after refresh. Check Archive and the private name. |
| `concurrent-list` | `keeps_a_list_update_when_the_language_changes` | Refresh to Archive, then choose French. Check Fichier text and accessible name and the private name. |
| `photo-order` | `reads_the_japanese_counter_in_its_natural_order` | Check Japanese counter order, selected photo two, and the private name. |
| `private-name` | `keeps_every_character_in_a_personal_file_name` | Check Fichier text and accessible name and every character in `File {draft}`. |
| `missing-counter` | `uses_the_original_counter_when_a_translation_is_missing` | Check Fichier text and accessible name, the English counter with its numbers, and the private name. |
| Translation loop | `translates_the_story_and_catalog_while_keeping_application_state` | Check visible text, accessible names, keyboard focus, menu count, file refresh, language endonyms, group titles, and seven catalog cards. Check the language, direction, and command position. Reopen three named stories and check the detail headings, state, and focus observations from the original loop. Run French, Japanese, Arabic, then English in one session. |
| Focus fixture in the Server batch | `removes_focus_when_the_command_becomes_disabled` | Focus the enabled command. Disable it while the command has keyboard focus. Check its label, disabled state, and cleared focus. |
| `server_documents_keep_independent_languages_and_files` | `keeps_each_document_language_menu_and_files_independent` | Set one tab to French and the other to Japanese. Check each tab's command and file names. Reopen each story from its translated catalog. Confirm the first tab's menu count and list state. Refresh both lists and check that the first tab keeps its own result. |

Local still verifies the language navigation text at launch for every case. The updated list case starts in French.
`EWE_LANGUAGE_CAPTURES` still writes `local-<story>.png` and `server-<story>.png`.
The focused capture shows the state after the first menu opening. The capture occurs before the catalog return.
The held-reply checks prove both reply orders in separate fixtures.

## Browser corrections

The original signed tests reproduced the empty Catalog after Back to stories. The action returned status 200 before the browser reported `UnknownOp`.
The frame handler now maps expanded state and the slider's existing bounds, step, and scale metadata.
The Explorer Catalog applies its existing client-compatibility notices to browser drawing and viewport operations.
Native and older clients use the capabilities negotiated for their surfaces.

The catalog uses short card titles. The story screens use the existing headings. Tests check both sets of titles.
The back button uses Back to stories. The translated expectations follow the catalog entries from issue 2451.
The new French, Japanese, and Arabic card titles still need a fluent reader's review.

[Catalog fix](https://github.com/ewe-studios/ewe_platform/issues/2536) · [Browser drawing and viewport follow-up](https://github.com/ewe-studios/ewe_platform/issues/2537) · [Short card translations](https://github.com/ewe-studios/ewe_platform/issues/2538) · [Back to stories wording](https://github.com/ewe-studios/ewe_platform/issues/2451)

## Run on the Mac

Use the assigned worktree's Cargo home and target link. Build the local web application before the Local run.

```sh
ewe_ui build --target web
cargo test --locked -j 2 -p component_explorer --test acceptance browser::language:: -- --list
cargo test --locked -j 2 -p component_explorer --test acceptance browser::language::registrations_match_the_explorer_language_cases
cargo test --locked -j 2 -p component_explorer --test acceptance browser::language::local -- --ignored --test-threads=1
cargo test --locked -j 2 -p component_explorer --test acceptance browser::language::server -- --ignored --test-threads=1
cargo test --locked -j 2 -p component_explorer --test integration server_sessions:: -- --test-threads=1
cargo test --locked -j 2 -p component_explorer --test integration server_sessions::catalog_panel_availability_follows_the_receiving_client -- --exact
node --test backends/foundation_wasm_ui/integration/test/frames-apply.test.js
ewe_ui wasm-bundle runtime --check
```

On this Mac, start the web build with `CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_LINKER=/opt/homebrew/bin/wasm-ld`.
The installed Rust linker cannot load its compiler library. See [the existing linker issue](https://github.com/ewe-studios/ewe_platform/issues/2478).

## Verification results

Chrome 159.0.8154.59 runs the checks on macOS 27.2.1. The initial signed batches reproduce the Catalog failure.
Before retirement, the replacement suite passes eight Local and ten signed Server checks.
The original Local batch also runs against the rebuilt web application. It reaches its superseded card title assertion.

The final structure registers 14 single-action acceptance cases per delivery mode.
It also registers two translation traversals, one signed Server isolation check, and one signed Server disabled-focus check.
The final executable discovers 33 registrations. The registration table check passes.
The `browser::language::server` filter passes all 17 signed Server checks.
Two full `browser::language::local` runs and a run with one test process per case each pass 14 of 15 cases.
Each run reaches all scenario assertions. A different case times out during browser shutdown in each run.
The three affected cases each pass an exact retry. All 15 Local registrations pass on the clean executable across these runs. [Shutdown timeout](https://github.com/ewe-studios/ewe_platform/issues/2550)

A controlled wrong observation reaches the intended assertion in each of the 32 live checks.
Examples include Notes in place of Archive, a second menu opening, a missing brace, and an enabled state after disabling.
Both deliveries create all seven original capture names.

The default-feature `server_sessions::` filter discovers and passes 13 tests. One additional registration requires the `desktop` feature.
The exact `server_sessions::catalog_panel_availability_follows_the_receiving_client` filter passes its one test.
This stateless compatibility test verifies current and older Web and Desktop clients.
It checks the Slider preview limits, step, and scale metadata where supported.
Real Chromium shows the open controls for Checkbox, Switch, Button, Input, Dialog, and Slider.
Tabs, Tree, Chart, and Icon show a compatibility notice. These examples need browser drawing support.

All 35 browser-frame tests pass. Removing the expanded property mapping fails the accessible-state check.
Removing the range minimum mapping fails the slider attribute check.
The runtime generator's `--check` passes for the four tracked bundles.

The broader JavaScript suite reports 211 passed, one skipped, and one failure in the existing behavior manifest.
Two broader signed Catalog checks reach their own assertions after the startup fix.
The footer check expects Tabs to open. The search check expects a query with current matches to produce an empty catalog.

[Browser drawing and viewport follow-up](https://github.com/ewe-studios/ewe_platform/issues/2537) · [Behavior manifest failure](https://github.com/ewe-studios/ewe_platform/issues/2431) · [Catalog search check](https://github.com/ewe-studios/ewe_platform/issues/2545)
