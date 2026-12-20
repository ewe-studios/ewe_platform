# Open gallery details with the pointer

The detail action uses one named Button for the title, description, and arrow.
Before the fix, the 1320-pixel Checkbox arrow center reached the decorative element. The Button ended about 18 pixels above it.
The first run failed to open all six cards at the arrow center at both widths.

Run the Chromium acceptance check from the assigned worktree.

```sh
cargo test --locked --profile uat -p component_explorer --test acceptance gallery_footer_uses_one_pointer_target -- --test-threads=1
```

The check passes 36 pointer clicks at 1320 and 390 pixels. It checks one Button per footer, then verifies the detail and Back.
The live review at port 49259 also opens each of the six arrows at both widths. The listener at port 8192 remains active.

[Footer hit testing issue](https://github.com/ewe-studios/ewe_platform/issues/2343)
