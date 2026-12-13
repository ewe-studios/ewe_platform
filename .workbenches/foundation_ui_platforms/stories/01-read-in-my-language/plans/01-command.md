# Resolve a complete command

## Design reference

| Surface | English | French |
| --- | --- | --- |
| Focused menu command | **File** | **Fichier** |
| Spoken name | File | Fichier |
| File row | File | File |

The host keeps its normal focus indicator in both themes. The command keeps its position and action.
Use the existing [Gallery header preview](../../../../ewe_desktop_ui/stories/03-browse-image-gallery/design/gallery.png) for the menu context.
Capture each actual host before accepting its appearance.

## Shared contract

1. Use a typed render language entry in `foundation_context::Ctx`. Read one immutable language and catalog revision per render.
2. Add `foundation_i18n` with a resolver and a complete source pattern. Use a package and message key.
3. Resolve only authored messages. Format named arguments locally after lookup. Keep placeholders intact across word order changes.
4. Use the source pattern when a translation is absent. An unconfigured legacy view keeps its source language.
5. Give authored text and presentation attributes explicit metadata in `foundation_ui_traits`. Keep raw application values distinct.
6. Mark author literals in `html!`. Support explicit complete messages with `text!`. Never translate individual parts of a mixed sentence.
7. Resolve before text joins and attribute encoding. Keep styles, scripts, links, targets and action references outside the resolver.
8. Check `frame_tree`, full views, named placement, initial browser document capture and reactive updates separately.
9. Invalidate all affected mounted labels when the locale changes. Keep focus and selection. Never mix revisions within one render.

## Foundation integration

Keep complete messages in `foundation_ui_traits` until the render context selects the language.
Compare the first browser document with a full frame and a named update from `foundation_ui_runtime`.
Check that the command changes in all three outputs. The file name and action stay the same.

Use the [runtime catalog](../../../runtime-catalog.md) to check local and server delivery.

## Delivery order

First test contextual resolution, then authored metadata, frame output and the initial browser document.
Next connect reactive browser updates and the four hosts. Emit one named action from native activation.
Use semantic browser commands, SwiftUI menu controls, Compose menu items and GPUI focusable actions.
Add package syntax extraction, deterministic catalogs, reviewed imports, plural rules, direction and offline cache checks before language release.
Use the [language research](../../../../ewe_desktop_ui/research/gpui-kit-i18n.md) for the extraction and style boundaries.

## Checks

Use context aliases for variable fixtures. File is the deliberate collision between private data and a command.
Test reordered named values, concurrent languages, missing messages and a catalog change during rendering.
Decode full and partial output. Check the accessible label, action identity and private values.
Use matching catalog keys for protected data. Fail if any protected value reaches the resolver.
Run every [scenario](../features/01-command.md) through local and remote delivery. Record host evidence separately.

Keep text area contents as form data. Preserve the text of an option without an explicit value.
The browser uses that text as the submitted value. Verify that translation cannot change the submission.

## Independent review check

Pause a render before it joins text. Change the language. Finish the render with one snapshot. Refresh all affected labels on the next render.
