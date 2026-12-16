# NavigationStack — Story

<!-- shared-kit-start -->
## Kit reference for this shared example

Kit uses the base navigation example. No gallery page shows this sequence. Keep the base source as the authority.

[Kit source and scope](../research/01-source.md)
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
