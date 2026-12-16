# Menu gallery example

## Context

The Kit gallery registers [MenuStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L109) as the dedicated panel.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

## Scenarios

```gherkin
Feature: Menu gallery example

  Rule: The report reads “You have clicked Rename” and the menu closes

    Scenario: Choose Rename
      Given the menu sample has an enabled Rename row
      When I choose Rename
      Then the report reads “You have clicked Rename” and the menu closes
```

## Verbs (actions)

I choose Rename.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I choose Rename, the report reads “You have clicked Rename” and the menu closes.

## Invariants

The reported action identifies the chosen row.

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Popup Menu · Edit | Edit has a text trigger. About has a muted ExternalLink after its label. Copy, Cut and Paste have no explicit icons. |
| Edit · Check Side | Check starts absent. Reopen after each toggle to check the chosen side on Check Side and the checked custom row. |
| Edit · Search | Search has a small leading Search. Search (medium icon) has a larger Search. Info precedes Custom element. |
| Edit · Links and Other Links | Submenus show ChevronRight or ChevronLeft for the layout direction. Github precedes GPUI Component. Link rows end with muted ExternalLink. |
| Popup Menu · Destructive Actions | The second text trigger opens Copy with Copy, Search with Search and plain Rename. Close uses Close. Both Delete rows use Delete. Danger styling distinguishes the last three. Delete Permanently stays disabled. |
| Context Menu | Right-click the first area for Check Side and the Settings submenu. Follow More, Even More and Deepest to Leaf 1 and Leaf 2. Both lower areas show ExternalLink after About. |
| Scrollable | The 100-item and five-item triggers use text. Scroll the long menu and check the submenu arrows on every tenth row. |

### Light · Popup Menu, Context Menu, Scrollable

[![Light · Popup Menu, Context Menu, Scrollable](../../../design/explorer-review/reference/light/43-menu.jpg)](../../../design/explorer-review/reference/light/43-menu.jpg)

<!-- end Kit sections -->

## Verification

Exercise the example in Local and signed Server modes where supported.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).

## Gallery acceptance checks

- **Popup Menu.** Confirm Rename is actionable and Delete Permanently is disabled. [menu_story.rs:131](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L131-L292)
- **Context Menu.** Right-click ContextMenu area 1 and verify it opens that area’s menu. [menu_story.rs:295](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L295-L438)
- **Scrollable.** Move focus below the initial viewport and confirm the focused item becomes visible. [menu_story.rs:441](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L441-L515)
