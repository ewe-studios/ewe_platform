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
      Then the result contains the corrected answer and earlier selections
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Correct a submitted answer | The result contains the corrected answer and earlier selections. |

## Scope

Own the example setup and observation needed to correct a submitted answer. The base and themed features own reusable behavior.

## Laws

L1. Resubmission contains the latest corrected answer.

## Invariants

I1. Correction preserves unrelated answers.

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
- **Panel controls.** Open. Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source. [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/questionnaire_story.rs#L507)
