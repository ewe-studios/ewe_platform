# Desktop catalog navigation

Run the native catalog check after a change to the shared Explorer desktop driver or the window observer. Use Dark Tower for Linux.

The check opens Button and Alert in fresh catalog sessions. It compares the detail description in Local and signed Server modes. Button starts within the window. Alert starts below the window.

The keyboard hint (Kbd) preview uses the same search step. It checks the plus, minus, and Escape hints in the gallery. It also checks that the detail panel stays closed.

## Commands

The Linux runs use the X Window System Version 11 (X11) runner, a private runtime directory for each session, and one test thread.

```sh
bash ci/run-desktop-linux.sh x11 cargo test --profile uat \
  -p component_explorer --features desktop-acceptance --test controls_spec -- \
  --test-threads=1 --nocapture opens_catalog_details the_preview_distinguishes_the_three_shortcuts

cargo test --profile uat -p foundation_ui --features gpui-inspection \
  --test gpui_inspection collections:: -- --test-threads=1 --nocapture
```

The representative acceptance run uses the same X11 command with these case filters.

```text
a_second_dismissal_is_unavailable
the_plus_shortcut_keeps_its_plus_sign
choosing_another_page_changes_the_large_result_set_once
my_new_rating_also_appears_in_green
a_search_shows_only_matching_fruit
the_color_examples_name_each_color_except_gray
removing_the_button_offers_a_way_to_restore_it
```

The Select rerun uses `RUST_BACKTRACE=1` with the same X11 command and two case filters.

```text
a_search_shows_only_matching_fruit
my_choice_stays_visible_after_confirmation
```

## Linux results

| Run | Result |
| --- | --- |
| Catalog details and Kbd preview | Four tests pass. Each delivery mode opens Button and Alert and reads the three Kbd preview hints. |
| Window observation collections | Three tests pass. They check prefix matching, request encoding, roles, bounds, and selection state. |
| Representative acceptance cases | Three of fourteen tests pass. Both Kbd detail cases and the Local Select search pass. |
| Select rerun | Two of four tests pass. Both Local cases pass. Both signed Server cases time out during Select actions after the detail opens. |

The representative Alert cases reach the detail and then fail to find the reporting message. The Pagination and Rating cases fail to find the change count. The Tag cases return an empty list of colors. The Tooltip cases read “Remove the shortcut target” where the test expects “Remove me.” The signed Server Select search times out while it waits for a visible window.

The original route driver sees an Alert button center at window position 8,449. The native client is 935 pixels tall. The pointer hits the bottom edge of the display and the detail stays closed. The shared driver now reads each search edit before it sends the next. It waits for the named button center to enter the native window before it clicks.

The rapid entry probe still shows the draft “Alert” with the card outside the window in both delivery modes. Track this application behavior under [issue 2505](https://github.com/ewe-studios/ewe_platform/issues/2505).

The final Explorer build reports the existing unused workspace dependency warning. It compiles both delivery modes without future compatibility warnings. The collection build also reports two unused `class` methods in `shared/input_format.rs`.

The evidence directory on Dark Tower is `~/EweStore/foundation_ui/desktop-observer.6pmhP3`.

- `prototype-probes.log` shows the rapid search result.
- `native-geometry-probes.log` records the live window dimensions.
- `integrated-cases.log` records the fourteen representative cases.
- `routes-final.log` records the focused route and preview checks.
- `collections-cases.log` records the three collection checks.
- `select-final.log` records both Select timeouts and their call stacks.

Verification covers Linux X11. Wayland, macOS, and Windows still need runtime verification.

## Rapid entry plan for issue 2505

Use the [approved desktop layout](../../design/gallery/desktop-review-proposal.png).
The [navigation scenarios](../explorer-test-migration/gallery-detail.md) require the visible cards to match the search.
Hold the first reply for `c`. Type `hart` before the reply arrives.
Release the reply. Check that the query reads `chart` and Chart appears.
Check that Checkbox and Switch disappear. Both names match the first letter.
Repeat in Local and signed Server modes.
Discard an unfinished edit if its field leaves the current view or the action fails.
Repeat after moving focus with Tab. The result must update without returning focus to search.
Repeat after deleting every letter. The full list must return.

### Reproduce the Mac result

Run the same three examples in the local and in-process signed server desktops.

```sh
cargo test --profile uat --locked -p component_explorer --features desktop-headless-acceptance \
  --test desktop_headless -- rapid_search_
```

Before the change, all six examples reported `c` as the accepted query.
Four required `chart`. Two required an empty query after deleting the text.
The driver waits for the first reply before typing the remaining letters. It releases that reply after the last key.
These checks read the catalog value and the matching cards independently of the displayed draft.

After the fix all six rapid entry examples pass on the Mac.
The two delivery modes also pass the Calendar filter and the return from Button.
These ten headless desktop checks do not verify a separate remote window.
