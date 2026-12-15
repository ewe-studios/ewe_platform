# TimeField · Gallery story

## Context

The Kit registers [TimeFieldStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L146) for TimeField. The [source record](../research/01-source.md) lists the example and its visual references.

## Scenarios

```gherkin
Feature: TimeField Gallery story

  Rule: The user can compare seconds and disabled input

    Scenario: Compare seconds and disabled input
      Given With seconds shows 09:00:00 and Disabled is visible
      When I increment the seconds segment
      Then With seconds shows 09:00:01 and Disabled retains its value
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Compare seconds and disabled input | With seconds shows 09:00:01 and Disabled retains its value. |

## Scope

Own the example setup and observation needed to compare seconds and disabled input. The base and themed features own reusable behavior.

## Laws

L1. The disabled example keeps its own value.

## Invariants

I1. A focus move preserves the time value.

## Verification

Run the case in the preview and detail where available. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).

## Named acceptance checks

- **Default.** Open. Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [time_field_story.rs:97](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/time_field_story.rs#L97-L109)
- **With seconds.** Open. Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [time_field_story.rs:112](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/time_field_story.rs#L112-L114)
- **12-hour clock.** Open. Render the example and check its configured states and controls. Exercise its applicable input paths and verify the visible result. [time_field_story.rs:117](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/time_field_story.rs#L117-L119)
- **Disabled.** Open. Verify the inactive state is visible and exposed. Attempt activation and confirm the value and dispatch count stay unchanged. [time_field_story.rs:122](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/time_field_story.rs#L122-L126)
- **Invalid.** Open. Trigger the state, verify explanatory text and semantics, then run recovery or clear the state where supported. [time_field_story.rs:129](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/time_field_story.rs#L129-L135)
- **Panel controls.** Open. Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source. [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/time_field_story.rs#L87)
