# Signed Server Select search on Linux

[Issue 2508] tracks a difference between Local and signed Server delivery in the Explorer fruit picker.
In both signed cases, the first observed failure occurs during the search for `pear`.
The confirmation case fails during setup, before it tries to choose Pear.

## Archived run

Dark Tower ran two fruit scenarios in both delivery modes on the X Window System Version 11 (X11).
The run log is `~/EweStore/foundation_ui/desktop-observer.6pmhP3/select-final.log`.
It ends with two passes and two failures at line 383.

| Case | Local | Signed Server |
| --- | --- | --- |
| Search shows only matching fruit | Pass, lines 18–130. | The wait for changed element names expires, lines 166–188. |
| Choice stays visible after confirmation | Pass, lines 131–137. | The Linux observer reports its default window timeout during the search, lines 288–310. |

Both signed stacks reach the search after opening the panel and verifying that Apple and Pear appear.
The query-field click returns before the search. The test does not measure which element has keyboard focus.
The search sends `pear` once, then waits for the set of observed element names to change.
The search case reaches the outer wait deadline without detecting that change.
The confirmation case returns an error from one Linux observation before the outer wait can finish.

## Baseline rerun

Dark Tower repeats the failure at revision `6a4b1d15e` with the current Linux runner overlay.
The isolated X11 session uses one test thread and a private runtime directory.
The run uses the shared Cargo target and registry.

```sh
RUST_BACKTRACE=1 bash ci/run-desktop-linux.sh x11 cargo test --locked --profile uat \
  -p component_explorer --features desktop-acceptance --test controls_spec -- \
  --test-threads=1 --nocapture a_search_shows_only_matching_fruit my_choice_stays_visible_after_confirmation
```

Both Local cases pass. Both signed Server cases fail during search.
The search and confirmation errors match the archived run.
See lines 127, 141, 164, 271 and 365 of `signed-select-2508.log` in the same Dark Tower evidence directory.

## Query draft and option measurements

A temporary probe records the query text, option labels and native window identifier during the search wait.
It uses the same application and retains the scenario assertions and option-change predicate.
The grouped-input probe leaves the original input step in place.

| Case | Before typing | After grouped typing |
| --- | --- | --- |
| Local search | Empty query, Apple and Pear | Query `pear`, Pear only |
| Local confirmation setup | Empty query, Apple and Pear | Query `pear`, Pear only |
| Signed Server search | Empty query, Apple and Pear | Query `pear`, Apple and Pear through the last successful sample |
| Signed Server confirmation setup | Empty query, Apple and Pear | Query `pear`, Apple and Pear through the last successful sample |

Both signed cases display the four-character draft and keep the two original options.
The window identifier stays the same across the successful measurements in each case.
The two timeout messages swap cases with the probe in place. Both cases still fail during search.
See lines 120–186 and 283–327 of `signed-select-2508-probe-grouped.log` in the Dark Tower evidence directory.
The probe measures the visible draft. The server's last accepted query remains unknown.

## One observed edit at a time

The second probe types one character and waits for the expected draft before it types the next.
It sends each character once. The original result predicate and scenario assertions still run.
Four cases pass, including both signed Server cases. The grouped probe passes only the two Local cases.

| Observed draft | Local options | Signed Server options |
| --- | --- | --- |
| Empty | Apple and Pear | Apple and Pear |
| `p` | Apple and Pear | Apple and Pear |
| `pe` | Pear only | Pear only |
| `pea` | Pear only | Pear only |
| `pear` | Pear only | Pear only |

See lines 122–150, 164–201 and 211 of `signed-select-2508-probe-serial.log` in the Dark Tower evidence directory.
Spacing the edits with observations lets both delivery modes publish the filtered list.
The probe does not identify which edit the signed server accepts during grouped input.

## What the evidence identifies

The Linux observer starts with “The process has no visible window” as its default timeout detail.
It can return that detail if its deadline expires before any measurement completes.
The outer wait gives each new observation only the time remaining for the entire request.
The confirmation error leaves the window's lifetime unverified.

The search reads options by name and checks for a change in the set of names.
It does not check the query text or record which edit reached the server.
The archived log cannot show whether the typed text reached the query field or whether the server applied the edit.

## Possible causes

- The native driver types all four characters at 20 millisecond intervals. The host stores each draft before checking for a pending action.
- If the server applies only `p`, both “Apple” and “Pear” still match. This would explain the unchanged element names.
- If the server accepts `pear` but the result update fails, its query may change while the accessible results stay unchanged.
- A short final poll can account for the default window message. Verify window lifetime before treating it as a separate failure.

[Issue 2505] tracks a related draft and dispatch difference in the catalog search.
The catalog driver waits for each visible edit. The Select driver sends the entire query in one native step.
The last accepted server query and the applied result update can distinguish these causes.

[Issue 2508]: https://github.com/ewe-studios/ewe_platform/issues/2508
[Issue 2505]: https://github.com/ewe-studios/ewe_platform/issues/2505

- [Select steps](../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/select/dsl.rs)
- [Select desktop driver](../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/select/infra/drivers/desktop.rs)
- [Desktop wait loop](../../../../backends/foundation_ui_native/src/infrastructure/testing/desktop.rs)
- [Linux observation deadline](../../../../backends/foundation_ui/src/gpui/inspection/linux.rs)
- [Native text input](../../../../backends/foundation_ui/src/gpui/inspection/linux/display.rs)
- [Draft and action dispatch](../../../../backends/foundation_ui_native/src/desktop/host.rs)
- [Select result update](../../../../backends/foundation_ui/examples/component_explorer/src/panels/settings_samples.rs)
- [Picker option matching](../../../../backends/foundation_ui/src/components/pickers.rs)
