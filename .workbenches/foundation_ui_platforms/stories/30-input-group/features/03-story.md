# InputGroup · Gallery story

## Context

The Kit registers [InputGroupStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L103) for InputGroup. The [source record](../research/01-source.md) lists the example and its visual references.

## Scenarios

```gherkin
Feature: InputGroup Gallery story

  Rule: The user can compare enabled and disabled actions

    Scenario: Compare enabled and disabled actions
      Given the Validation and disabled section shows disabled Search
      When I click disabled Search
      Then Search produces zero actions and the field value stays the same
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Compare enabled and disabled actions | Search produces zero actions and the field value stays the same. |

## Scope

Own the example setup and observation needed to compare enabled and disabled actions. The base and themed features own reusable behavior.

## Laws

L1. A disabled trailing action emits no action event.

## Invariants

I1. Selecting the address preserves its characters.

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Default and Alignment | Search leads the results field and inline-start example. EyeOff trails the masked inline-end example. |
| Icons and Text | Inbox leads email. User precedes the paired field and Check follows it. Star and Info share the trailing area. Preserve Star on the text action. |
| Buttons, Keyboard shortcut and loading, Validation and disabled | Copy becomes Check after copying. Eye reveals a password and EyeOff masks it. Search and Info remain aligned with shortcut, disabled and validation fields. |
| Textarea toolbars, Chat textarea and Sizes | File marks script.js and notes.txt. Copy copies the script. Plus marks the chat action. Search scales with the size examples. |
| Remaining examples | Info identifies help and Address details. Copy identifies the icon action. ArrowUp marks the composer action. Inbox leads the profile email field. |

### Light · Default, Alignment, Icons, Text

[![Light · Default, Alignment, Icons, Text](../../../design/explorer-review/reference/light/37-input-group.jpg)](../../../design/explorer-review/reference/light/37-input-group.jpg)

<!-- end Kit sections -->

## Verification

Run the case in the preview and detail where available. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).

## Named acceptance checks

- **Default.** Open. Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [input_group_story.rs:236](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L236-L242)
- **Text.** Open. Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [input_group_story.rs:245](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L245-L266)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [input_group_story.rs:255](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L255)
- **Buttons.** Open. Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [input_group_story.rs:267](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L267-L290)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [input_group_story.rs:275](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L275)
- **Keyboard shortcut and loading.** Open. Run the initial, intermediate, and final states. Check the visible result and announcements or reduced motion where used. [input_group_story.rs:296](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L296-L311)
- **Validation and disabled.** Open. Verify the inactive state is visible and exposed. Attempt activation and confirm the value and dispatch count stay unchanged. [input_group_story.rs:313](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L313-L332)
- **Textarea toolbars.** Open. Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [input_group_story.rs:334](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L334-L351)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [input_group_story.rs:343](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L343)
- **Chat textarea.** Open. Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [input_group_story.rs:355](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L355-L373)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [input_group_story.rs:366](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L366)
- **Sizes.** Open. Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [input_group_story.rs:374](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L374-L380)
- **Alignment.** Open. Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [examples.rs:119](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L119-L161)
- **Icons.** Open. Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [examples.rs:165](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L165-L196)
- **Tooltips.** Open. Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [examples.rs:200](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L200-L229)
- **Dropdown menus.** Open. Run each supported input path. Check the named action, accepted state, disabled behavior, and resulting panel content. [examples.rs:238](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L238-L281)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [examples.rs:245](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L245)
- **Popover.** Open. Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [examples.rs:286](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L286-L296)
- **Labels and descriptions.** Open. Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [examples.rs:300](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L300-L322)
- **Text and icon actions.** Open. Run each supported input path. Check the named action, accepted state, disabled behavior, and resulting panel content. [examples.rs:326](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L326-L376)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [examples.rs:339](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L339)
- **Spinner placement.** Open. Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [examples.rs:380](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L380-L410)
- **Textarea variants.** Open. Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [examples.rs:421](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L421-L467)
- **Comment composer.** Open. Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [examples.rs:472](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L472-L514)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [examples.rs:492](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L492)
- **Auto-growing textarea.** Open. Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [examples.rs:527](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L527-L567)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [examples.rs:552](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L552)
- **Form composition.** Open. Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [examples.rs:571](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L571-L584)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [examples.rs:580](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story/examples.rs#L580)
- **Panel controls.** Use the [detailed examples](../checks/04-acceptance/gallery.feature) for control states, order and outcomes. [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_group_story.rs#L209)
