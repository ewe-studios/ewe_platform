# Checkbox behavior

## Context

The base control specifies the Checkbox result for a consumer that has no renderer.

[Source evidence](../research/01-source.md)

<!-- story-kit-preview-start -->
[![Light theme. Default, Without label, Indeterminate, Disabled, Labels](../../../design/explorer-review/reference/light/14-checkbox.jpg)](../../../design/explorer-review/reference/light/14-checkbox.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Checkbox behavior

  Rule: All three files and All files become checked

    Scenario: Activate All files once
      Given only README.md is checked among README.md, Cargo.toml and main.rs
      When I activate All files once
      Then all three files and All files become checked

    Scenario: Clear a single file
      Given all three files are checked
      When I clear Cargo.toml
      Then only README.md and main.rs stay checked
      And All files becomes mixed

    Scenario: Clear the last file
      Given only README.md is checked
      When I clear README.md
      Then all three files and All files become clear
```

## Verbs (actions)

I activate All files once.

## Scope

Use values and input events. Theme, layout and gallery navigation belong to later features.

## Laws

When I activate All files once, all three files and All files become checked.

## Invariants

A partly checked file set has mixed aggregate state.

## Verification

Observe the control through its public behavior contract without a renderer.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/01-base.md).

[Section measurements and image comparisons](../checks/04-acceptance/visuals.md)
