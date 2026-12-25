# Tree gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tree_story.rs)

Run all 16 scenarios in both delivery modes. Compare the [section measurements](visuals.md) with the light capture.
Use the Mac checkout only for the repository case. Other cases use the fixed browser sample.
Do not substitute Documents or Project brief.pdf. Record unavailable fixtures and missing observations as gaps.

- [View 1](../../../../design/explorer-review/reference/light/83-tree.jpg)

## Map the 16 examples to the 14 desktop cases

The ten examples outside this table keep their existing cases. Run each example with fresh setup.

| Gallery example | Desktop case | Observation |
| --- | --- | --- |
| Read the context actions | `context_actions` | Inspect the file menu before opening Copy. |
| Open the Copy submenu | `context_actions` | Inspect Name and Path before either command runs. |
| Read the folder actions | `context_actions` | Inspect the folder menu after both file menus close. |
| Choose Copy Name | `choose_copy_name` | Choose Name from the open submenu. Check the label in the log. |
| Choose Copy Path | `choose_copy_path` | Choose Path from the open submenu. Check the full path in the log. |
| Press Escape | `escape_menu` | Dismiss the file menu with Copy closed. |

## Observed results (2026-12-23, `foundation-ui/tree-70`)

- Component ownership: reusable `Tree` state, expansion, root selection, input handling, context menu rendering, and selection details live in `backends/foundation_ui/src/components/collections/tree.rs`. The Explorer panel in `backends/foundation_ui/examples/component_explorer/src/panels/collections/tree.rs` only configures the `gpui-component` sample hierarchy.
- `foundation_ui` `no_std` check (`cargo check --locked -p foundation_ui --no-default-features --features components`): passed.
- `foundation_ui` clippy (`cargo clippy --locked -p foundation_ui --no-deps --features components --tests -- -D warnings`): passed.
- `component_explorer` clippy (`cargo clippy --locked -p component_explorer --no-deps --all-features --tests -- -D warnings`): passed.
- `foundation_ui` base unit tests (`cargo test --locked -p foundation_ui --features components -- tree`): 5 passed, 0 failed.
- `component_explorer` integration test (`cargo test --locked -p component_explorer --test integration -- collections`): 1 passed, 0 failed.
- `component_explorer` desktop headless Tree integration tests (`tree_integration::*`): 5 passed, 0 failed (covers `480 x 540` frame bounds, focus ring border change, `16px` depth indentation, `folder.svg` / `folder-open.svg` / `file.svg` icons, secondary-click highlight paint and clear, menu divider geometry, accessibility roles, and preview collapse).
- `component_explorer` desktop headless Tree acceptance and workflow tests (`tree::desktop::*`, `owned_workflows` Tree, `collection_workflow` Tree): 48 passed, 0 failed across both `desktop_local` and `desktop_in_process_server` delivery modes (all 15 browser sample scenarios plus `ui` path, `story` expansion, keyboard tree navigation, keyboard menu navigation, secondary-click folder targeting, and gallery back navigation).

## Remaining gaps

- Repository checkout case (`Inspect the first repository entries`): the desktop Explorer mounts the fixed `gpui-component` browser sample and does not load a live Mac checkout directory.
- Live visual comparison: light and dark theme screenshots at `1141 x 1399` and manual lower-edge crop inspection (`theme-schema.json`) remain open for visual review.

## Observed results (2026-12-24, `foundation-ui/stories-embedded-media`)

- `foundation_ui` tests (`cargo test --locked -p foundation_ui --features stories`): 145 passed, 0 failed (includes 5 `tree::*` unit tests).
- `component_explorer` integration tests (`cargo test --locked -p component_explorer --test integration -- panels server_sessions::diff_table_tree`): 19 passed, 0 failed (covers `Tree` in `panels::collections::collection_details_demonstrate_the_eight_named_controls`, open-all-28 local and server checks, and `signed_tree_updates_expansion_selection_and_menu_independently`).

## Desktop verification limits

The desktop host opens the same Explorer in both modes. It exposes the fixed `gpui-component` browser sample in both delivery modes and does not load a captured Mac directory.
Row keys use hyphenated target identifiers (`tree-select-tree-rs`, `tree-select-mod-rs`, `tree-select-cargo-toml`, `tree-select-readme-md`) because wire target IDs allow ASCII alphanumeric, `_`, and `-` only.
Each row exposes `-icon` (with `/explorer-media/folder.svg`, `folder-open.svg`, or `file.svg`) and `-label` children.
The panel exposes `tree-title`, `tree-instructions`, `tree-rename-shortcut`, `tree-copy-arrow`, `tree-index`, and `tree-path` (`Selected: <path>`), with hidden diagnostic nodes for command count and last log line.
Headless desktop tests seed `"Before"` on the isolated clipboard and verify that `Copy Name` and `Copy Path` preserve `"Before"` while logging `"Copying name: tree.rs"` and `"Copying path: gpui-component/crates/component/src/tree.rs"`.
See [the visual review](visuals.md#open-observations) for the remaining appearance checks.
