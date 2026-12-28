# Open Avatar through the gallery

The [scenario map](desktop-cases.tsv) covers the [Avatar examples](../../features/03-story.md) and [group examples](../../../119-avatar-group/features/03-story.md).
The [reference image](../../../../design/explorer-review/reference/light/06-avatar.jpg) shows the light theme.

Hide the Avatar card while retaining its registered action. Both previous opening checks still pass.
The revised driver opens Visuals, scrolls to the visible card and clicks the link.
Both revised opening checks reject the hidden card. Restore the card and repeat the checks.

The simulated Mac desktop passes 40 acceptance checks and 11 renderer checks across two builds.
The final build also passes four repeat checks for opening and keyboard focus.
The registration list stays unchanged. Strict Clippy and formatting pass.
This run uses the existing Kit images. It supplies no new window captures.

Run both sets of checks from the repository root.

```sh
cargo test --offline --locked --profile uat -p component_explorer --features desktop-headless-acceptance --test desktop_headless -- avatar:: avatar_integration::
```

## Control inventory review

The steps specify which controls must appear and which must stay absent.
The driver reports the visibility of each named part. The result checks read the saved observations.
The repeat run passes all 24 affected acceptance cases and six renderer cases. Strict Clippy and formatting pass.
