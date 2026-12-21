# NavigationStack — Story

<!-- shared-kit-start -->
## Kit reference for this shared example

Kit uses the base navigation example. No gallery page shows this sequence. Keep the base source as the authority.

[Kit source and scope](../research/01-source.md)

### Base showcase page sequence

The navigation example has a 288 × 160 pixel frame at the default scale.
A one-pixel #D4D4D4 border clips moving pages. Each page has 12 pixels of inner space and 12-pixel vertical gaps.
Odd pages use white. Even pages use #F5F5F5.
The semibold title reads Page followed by the depth. The trail marks the current number in semibold #171717.
Earlier numbers use #737373. Forward numbers use #D4D4D4.
The white buttons stand 28 pixels high with eight-pixel horizontal padding and gaps.

| Sequence | Title | Visible buttons in order | Trail |
| --- | --- | --- | --- |
| Start | Page 1 | Push, Replace | 1 current |
| Push twice | Page 3 | Push, Replace, Pop | 1 and 2 behind, 3 current |
| Pop once | Page 2 | Push, Replace, Pop, Forward | 1 behind, 2 current, 3 ahead |
| Replace here | Page 2 | Push, Replace, Pop, Forward | 3 stays ahead |
| Forward | Page 3 | Push, Replace, Pop | 3 current again |

Each transition lasts 220 milliseconds. Push brings the new page from one width to the right.
The previous page moves left by 30% of its width. Pop reverses both movements.
Replace slides the new page in from the right at the same depth. The old page stays beneath it.
After Pop, a fresh Push discards the previous forward branch. At the root there is no Pop button.

<!-- shared-kit-end -->

## Context

Follow a visible example from the component explorer.

The Kit gallery has no dedicated NavigationStack registration. Use the [base showcase](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/examples/showcase/components/nav_stack.rs).

## Verbs (actions)

- Invoke Back.

## Scope

Use the controls and examples named below in the component explorer or the linked shared example.

## Laws

- The root stays current.

## Invariants

- The root stays present after a Back action at the root.

## Scenarios

```gherkin
Rule: The root stays current

  Scenario: The root stays current
    Given The Kit base showcase has returned to its root page
    When I invoke Back
    Then The root stays current
```

```gherkin
Rule: The same pushed page becomes current again

  Scenario: The same pushed page becomes current again
    Given The base showcase has a page in forward history
    When I invoke Forward
    Then The same pushed page becomes current again
```

## Verification

Use the [proposed plan](../plans/03-story.md) and the [source evidence](../research/01-source.md).
