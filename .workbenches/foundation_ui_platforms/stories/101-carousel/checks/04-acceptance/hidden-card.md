# Open Carousel through the visible card

The [opening scenario](../../features/03-story.md#scenarios) starts in the gallery.
Issue [2793](https://github.com/ewe-studios/ewe_platform/issues/2793) tracks a false pass.

## Baseline on 21 December 2026

The Mac runs an isolated copy of revision `896a9d570`.
The check temporarily adds `hidden={panel.key == "Carousel"}` to the card wrapper in `src/catalog.rs`.
The action stays registered. The original opening tests stay unchanged.

| Observation | Local | In-process server |
| --- | --- | --- |
| Carousel action exists | Yes | Yes |
| Card or link has visible bounds | No | No |
| Link accepts focus | No | No |
| Accordion card has bounds | Yes | Yes |
| Original opening test | Pass | Pass |

Both tests call the registered action before the first desktop frame.
The results cannot establish that a user can open the card.
The worker restores both temporary files and verifies their contents against the original revision.

## Required result

1. Run the opening case with the hidden card in both modes.
2. Confirm that the opening step fails because the card is unavailable.
3. Restore the visible card and repeat both cases.
4. Keep the same desktop session from the gallery through the detail checks.
5. Run all 55 examples and the extra bounded navigation case in both modes.

Run this command from the repository root for the opening cases.

```sh
cargo test --locked --offline --profile uat -p component_explorer --features desktop-headless-acceptance --test desktop_headless -- carousel::desktop::desktop_local::opening carousel::desktop::desktop_in_process_server::opening --test-threads=1
```

## Verification on 21 December 2026

Both opening cases reject the hidden card with the message `Missing visible Carousel card or detail`.
The restored catalogue matches revision `ff505331b`.
All 112 original test names pass on the simulated Mac desktop. Each mode runs 56 cases.
The [step map](steps.tsv) links 242 calls to 31 named steps.

The desktop driver owns setup, scrolling, focus, input and measurements.
The step definitions compare typed observations with the expected results.
The host reads the active horizontal padding and enabled state without moving focus.
The steps verify that focus stays unchanged while the driver reads an example.
The drag checks compare direction and distance separately.

Run all cases from the repository root.

```sh
cargo test --locked --offline --profile uat -p component_explorer --features desktop-headless-acceptance --test desktop_headless -- carousel::desktop:: --test-threads=1
```

Formatting and strict Clippy checks pass for the Explorer test and native library.
These checks do not supply new images of the native window.
