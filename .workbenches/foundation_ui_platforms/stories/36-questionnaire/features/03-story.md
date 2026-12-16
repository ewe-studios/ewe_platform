# Questionnaire · Gallery story

## Context

The Kit registers [QuestionnaireStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L120) for Questionnaire. The [source record](../research/01-source.md) lists the example and its visual references.

## Scenarios

```gherkin
Feature: Questionnaire Gallery story

  Rule: The user can correct a submitted answer

    Scenario: Correct a submitted answer
      Given an answered draft displays a server error in Validation and external errors
      When I activate Fix and submit again
      Then the external example submits Team and clears the error without changing Complete flow
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Correct a submitted answer | The external example submits Team and clears the error without changing Complete flow. |

## Scope

Own the example setup and observation needed to correct a submitted answer. The base and themed features own reusable behavior.

## Laws

L1. Resubmission contains the latest corrected answer.

## Invariants

I1. Correction preserves unrelated answers.

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Complete flow | Each ordinary choice has a leading indicator. A selected single answer has a contrasting dot inside a primary circle. Multiple answers use Check in a rounded square. Unselected choices have empty outlines. |
| Shortcuts and keyboard | Letter or number badges align with the first answer line at the trailing edge. The selected mark stays at the leading edge. |

### Light · Complete flow, Validation and external errors

[![Light · Complete flow, Validation and external errors](../../../design/explorer-review/reference/light/54-questionnaire.jpg)](../../../design/explorer-review/reference/light/54-questionnaire.jpg)

### Light · Navigation state (continued), Shortcuts and keyboard, Controlled current, conditional items, and custom actions (partial)

[![Light · Navigation state (continued), Shortcuts and keyboard, Controlled current, conditional items, and custom actions (partial)](../../../design/explorer-review/reference/light/54-questionnaire-page2.jpg)](../../../design/explorer-review/reference/light/54-questionnaire-page2.jpg)

<!-- end Kit sections -->

## Verification

Run the case in the preview and detail where available. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).

## Named acceptance checks

- **Complete flow.** Open. Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [questionnaire_story.rs:834](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/questionnaire_story.rs#L834-L837)
- **Validation and external errors.** Open. Trigger the state, verify explanatory text and semantics, then run recovery or clear the state where supported. [questionnaire_story.rs:840](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/questionnaire_story.rs#L840-L904)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [questionnaire_story.rs:854](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/questionnaire_story.rs#L854)
- **Navigation state.** Open. Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [questionnaire_story.rs:907](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/questionnaire_story.rs#L907-L949)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [questionnaire_story.rs:914](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/questionnaire_story.rs#L914)
- **Shortcuts and keyboard.** Open. Run the documented key sequence. Check focus, the action count, and focus restoration. [questionnaire_story.rs:952](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/questionnaire_story.rs#L952-L984)
- **Controlled current, conditional items, and custom actions.** Open. Run each supported input path. Check the named action, accepted state, disabled behavior, and resulting panel content. [questionnaire_story.rs:987](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/questionnaire_story.rs#L987-L1016)
  - [ ] **Action audit.** Invoke the applicable bound inputs. Assert accepted actions, no-action cases, and resulting state. `on_click` [questionnaire_story.rs:997](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/questionnaire_story.rs#L997)
- **Card and Dialog composition.** Open. Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [questionnaire_story.rs:1019](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/questionnaire_story.rs#L1019-L1023)
- **Custom choice composition.** Open. Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [questionnaire_story.rs:1026](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/questionnaire_story.rs#L1026-L1029)
- **Panel controls.** Use the [detailed examples](../checks/04-acceptance/gallery.feature) for control states, order and outcomes. [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/questionnaire_story.rs#L507)
