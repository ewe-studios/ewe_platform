# Explorer coverage checklist

[Workbench](../../WORKBENCH.md) · [Goal](../../GOAL.md) · [Source map](../../source-map.md) · [Release rules](../../RELEASE.md)

Reference revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`. The Kit gallery registers 84 desktop panels in one unnamed group. Shell is desktop only.
The Explorer registry uses the same 84 keys. The Kit displays Welcome as Introduction.
Initial [Explorer comparison snapshot](https://github.com/ewe-studios/ewe_platform/tree/60fe514ec4edd5108f22f60483ff16631c0dbaac) `60fe514ec4edd5108f22f60483ff16631c0dbaac`. Existing evidence comes from earlier verification records.

| Family | Panels | Section headings | Directly composed panels | Story routes |
| --- | ---: | ---: | ---: | ---: |
| [Read in my language](01-language.md) | 4 | 8 | 1 | 7 |
| [Change a setting](02-settings.md) | 15 | 80 | 1 | 3 |
| [Correct a value](03-forms.md) | 14 | 89 | 1 | 3 |
| [Return to my workspace](04-navigation.md) | 14 | 42 | 3 | 3 |
| [Find a row in a long list](05-collections.md) | 8 | 16 | 4 | 3 |
| [Browse visual information](06-visuals.md) | 9 | 39 | 2 | 3 |
| [Dismiss a dialog](07-dialogs.md) | 12 | 78 | 0 | 3 |
| [Recover a message](08-messages.md) | 8 | 33 | 3 | 3 |
| **Total** | **84** | **385** | **15** | **28** |

[Base, Component, actions, and Showcase traceability](reference-modules.md) covers 82 file-backed Base modules, 86 file-backed Component modules, one inline Component actions module, and 45 Showcase modules.

## Evidence status

- **Reference verified.** Each heading and source site links to the pinned Kit code. There are 284 distinct headings. The same name can occur in different panels.
- **Verified local evidence.** An existing Explorer check demonstrates the named result stated beside its link. It does not close unrelated rows.
- **Confirmed gap.** A direct comparison identifies a missing or different Explorer demonstration.
- **Needs audit.** Follow the source and compare the actual behavior before claiming coverage or changing the product.
- **Source settings and labels.** A setting or name is an audit lead. Resolve support code, shared helper calls, and duplicate labels before counting a runtime case.

## Approved layouts and existing proof

- [Explorer and Gallery plan](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/plans/01-outcome-explorer.md) · [Interactive Gallery design](../../design/component-explorer.md#interactive-gallery-proposal) · [Gallery correction plan](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/plans/01-outcome-gallery.md)
- [Components desktop cards](../../design/gallery/gallery-desktop.png) · [Components phone cards](../../design/gallery/gallery-phone.png)
- [Stories card design](../../design/stories/gallery.png) · [Stories phone design](../../design/stories/phone.png) · [Approved narrow and wide layouts](../../design/component-explorer.md#two-catalog-sections) · [Capture checklist](../../design/component-explorer.md#capture-checklist)
- [Share plan](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/07-interrupt/plans/01-outcome-share.md) · [Share desktop design](../../design/share/desktop.png) · [Share phone design](../../design/share/phone.png)
- [Desktop behavior and capture results](../desktop-explorer-components/progress.md) cover the 84 panel routes and 28 workflow routes. Those results verify the exercised states.

## Work in order

- [ ] [Calendar](03-forms.md#calendar). Three inline examples pass the 15 December 2026 desktop check. Five rows are complete. The month and year controls and the gallery preview comparison remain open.
- [ ] [Button](02-settings.md#button). Cover all 12 reference demos, including per-style activation, shared option changes, and four determinate progress values.
- [ ] [Input](03-forms.md#input). Compare all 18 sections. Prioritize phone and pattern masks, reset on Escape, inline tokens, list entries, and completion.
- [ ] [Dialog](07-dialogs.md#dialog). Compare all nine sections. Prioritize custom actions, scroll, selectable content, and dismissal focus.
- [ ] [RevealTabFocus](04-navigation.md#revealtabfocus). Verify inner and outer viewports follow forward and backward focus. Match the existing evidence to the nested reference.
- [ ] [Chart](06-visuals.md#chart). Verify the first group’s four-series stacked area example. Audit the other 37 cards separately, including both Sankey fixtures.
- [ ] Audit each family in order. Cover every declared reference section, then the directly composed and generated examples.
- [ ] Keep independent catalog fields and live preview state on the correct named routes. Revisit search, Back, and reset with each new example.

## Finish rule

1. Read the reference section, its configuration, and any helper or data fixture that changes the example.
2. Add a checkbox for each new distinct state, action, or result found during the audit.
3. Match the variant to a public Foundation control and the approved story outcome. Record an agreed exception if a host cannot reproduce it.
4. Add or link an acceptance test through the public API. Assert the named input and outcome in Local and signed Server modes.
5. Check pointer, keyboard, focus, names, roles, state, announcement, and disabled behavior where they apply. Check action counts for duplicates.
6. Check reset, Back, and retained focus or scroll where the variant changes the application state.
7. Capture the rendered state against the approved design. Check light and dark, wide and narrow, where applicable.
8. Record the test, platform, modes, revision, and capture, then close that row. Close the panel only when every applicable row is complete.

The workbench tracks static references and runtime evidence separately. A section may contain many examples. A data loop can produce many instances of one behavior.
The checklist includes eight Chart groups and 38 card slots. These comprise 36 fixed cards and two fixture-generated Sankey cards.
The 15 directly composed panels have explicit behavior rows. The other 69 panels have their 385 declared section headings.
