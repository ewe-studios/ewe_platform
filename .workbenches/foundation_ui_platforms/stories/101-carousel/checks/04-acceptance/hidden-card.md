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

Both revised opening tests fail with `Missing Carousel` when the card is hidden.
Both pass after the worker restores the card.
The 56 scenarios use only named steps. The driver opens the gallery before the step selects the visible card.
All 112 original registrations pass across the local and in-process server modes.
Formatting and strict Clippy checks pass. The production files stay unchanged.
