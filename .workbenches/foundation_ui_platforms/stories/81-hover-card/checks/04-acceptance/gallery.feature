Feature: HoverCard in the component gallery

  Scenario: Open HoverCard
    Given I have the component gallery open
    When I open HoverCard
    Then Default, Rich Content, Long Content, Timing and Position appear in order with all cards closed

  Scenario: Hover over Hover over me
    Given the default trigger is visible
    When I hover over Hover over me
    Then the card reads This is a hover card with its supporting text and the page stays in place

  Scenario: Hover over @huacnlee
    Given the profile link is visible
    When I hover over @huacnlee
    Then the portrait, Jason Lee and The author of GPUI Component. appear together

  Scenario: Scroll inside the card
    Given the documentation card is open
    When I scroll inside the card
    Then later documentation becomes visible within fixed bounds and the page behind it stays still

  Scenario: Hover for 300 milliseconds on Fast Open
    Given the timing controls are idle
    When I hover for 300 milliseconds on Fast Open
    Then the 200-millisecond card appears

  Scenario: Hover for 300 milliseconds on Slow Open
    Given the timing controls are idle
    When I hover for 300 milliseconds on Slow Open
    Then the slow card remains closed

  Scenario: Keep the pointer there for one second
    Given the slow trigger has focus from the pointer
    When I keep the pointer there for one second
    Then the 1000-millisecond card appears

  Scenario: Move outside both
    Given the trigger and card are visible
    When I move outside both
    Then the card closes after its close delay

  Scenario: Inspect Position
    Given the six placement triggers have room on all sides
    When I inspect Position
    Then Top Left, Top Center and Top Right form one row with their Bottom counterparts below

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | A hover card displays content when hovering over a trigger element, with configurable delays. |
      | Default | Shows supporting information without changing the current view. |
      | Rich Content | Cards can contain avatars, typography, and structured details. |
      | Long Content | Bound the body and give the overflow one scroll owner, so a long card keeps its footprint. |
      | Timing | Open and close delays can match the interaction context. |
      | Position | Content can anchor to each side of its trigger. |

  Scenario: Hover over Fast Open for 200 milliseconds
    Given the pointer rests outside Fast Open
    When I hover over Fast Open for 200 milliseconds
    Then the card reads This hover card opens after 200ms

  Scenario: Leave the fast trigger and card for 100 milliseconds
    Given the fast card is open
    When I leave the fast trigger and card for 100 milliseconds
    Then the fast card closes

  Scenario: Hover over Slow Open for one second
    Given the pointer rests outside Slow Open
    When I hover over Slow Open for one second
    Then the card reads This hover card opens after 1000ms

  Scenario: Leave the slow trigger and card for 500 milliseconds
    Given the slow card is open
    When I leave the slow trigger and card for 500 milliseconds
    Then the slow card closes

  Scenario: Move the pointer into its content
    Given the profile card is open
    When I move the pointer into its content
    Then the card remains open with the same profile

  Scenario: Hover over Top Left
    Given the placement examples have room on every side
    When I hover over Top Left
    Then Positioned at Top Left appears above the trigger aligned left

  Scenario: Hover over Top Center
    Given the placement examples have room on every side
    When I hover over Top Center
    Then Positioned at Top Center appears centered above the trigger

  Scenario: Hover over Top Right
    Given the placement examples have room on every side
    When I hover over Top Right
    Then Positioned at Top Right appears above the trigger aligned right

  Scenario: Hover over Bottom Left
    Given the placement examples have room on every side
    When I hover over Bottom Left
    Then Positioned at Bottom Left appears below the trigger aligned left

  Scenario: Hover over Bottom Center
    Given the placement examples have room on every side
    When I hover over Bottom Center
    Then Positioned at Bottom Center appears centered below the trigger

  Scenario: Hover over Bottom Right
    Given the placement examples have room on every side
    When I hover over Bottom Right
    Then Positioned at Bottom Right appears below the trigger aligned right

  Scenario: Read both delay labels
    Given Timing is visible
    When I read its triggers from left to right
    Then “Fast Open (200ms)” precedes “Slow Open (1000ms)”
