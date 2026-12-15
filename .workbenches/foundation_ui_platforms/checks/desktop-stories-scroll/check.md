---
id: desktop-stories-scroll
trigger: workbench
scope: Scroll to the final Stories case in one native desktop window
---

# Check Stories scroll on native desktop

Use the assigned worktree and its configured Cargo storage.
On macOS, use the approved guarded panel fixture.

```sh
EWE_EXPLORER_MAC_PANEL=1 EWE_EXPLORER_DESKTOP_MODE=stories-scroll \
  cargo test --locked --offline --profile uat -p component_explorer \
  --features desktop-acceptance --test desktop_acceptance
```

The fixture opens Stories and checks that its results have vertical scroll travel.
It sends one wheel event inside that window and checks that it reaches the end.
It opens the final Messages case and uses Back to return to the scrollable Stories list.

[Native Stories scroll issue #2348](https://github.com/ewe-studios/ewe_platform/issues/2348)
