# Combobox behavior

## Context

The base control specifies the Combobox result for a consumer that has no renderer.

[Source evidence](../research/01-source.md)

## Scenarios

```gherkin
Feature: Combobox behavior

  Rule: Rust and Ruby remain available and Go is filtered out

    Scenario: Enter the query ru
      Given the choices are Rust, Ruby and Go
      When I enter the query ru
      Then Rust and Ruby remain available and Go is filtered out
```

## Verbs (actions)

I enter the query ru.

## Scope

Use values and input events. Theme, layout and gallery navigation belong to later features.

## Laws

When I enter the query ru, Rust and Ruby remain available and Go is filtered out.

## Invariants

Filtering does not remove a stored selection.

## Verification

Observe the control through its public behavior contract without a renderer.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/01-base.md).
