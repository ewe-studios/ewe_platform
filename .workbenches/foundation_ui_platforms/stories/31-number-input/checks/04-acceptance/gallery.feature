Feature: NumberInput in the component gallery

  Scenario: Open NumberInput
    Given I have the component gallery open
    When I open NumberInput
    Then Default, Disabled, Suffix, Range, Number format and Custom style are distinct examples
    And Default starts at 1
    And Range starts at 10 with increment unavailable and the disabled input shows 100

  Scenario: Increase it once
    Given a normal integer reads 8
    When I increase it once
    Then it reads 9

  Scenario: Decrease it once
    Given a normal integer reads 8
    When I decrease it once
    Then it reads 7

  Scenario: Try to decrease it
    Given the unsigned input reads 0
    When I try to decrease it
    Then the value stays zero

  Scenario: Decrease once
    Given the range value is 10
    When I decrease once
    Then the value becomes 9 and both directions become available

  Scenario: Decrease to the minimum
    Given the range value is 1
    When I decrease to the minimum
    Then zero appears and decrement becomes unavailable

  Scenario: Increase by one step
    Given the formatted value is 1,234.56
    When I increase by one step
    Then the value becomes 1,334.56 with both decimal places intact

  Scenario: Increase the custom value
    Given the custom value is 0.9
    When I increase the custom value
    Then the next value is 1

  Scenario: Decrease the custom value
    Given the custom value is 1
    When I decrease the custom value
    Then the next value is 0.9

  Scenario: Try to enter 42
    Given the disabled value is 100
    When I try to enter 42
    Then 100 remains and the step buttons stay unavailable

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | Adjust constrained numeric values precisely with typing or increment and decrement controls. |
      | Default | Application-managed step events. |
      | Disabled | Read-only disabled state. |
      | Suffix | Small size with a suffix action. |
      | Range | Step buttons disable at the minimum and maximum. |
      | Number format | Grouping, decimals, range, and step. |
      | Custom style | Appearance-free input with dynamic steps. |

  Scenario: Inspect the unsigned field
    Given the empty numeric fields are visible
    When I inspect the unsigned field
    Then its placeholder reads Unsized Integer

  Scenario: Click the Info symbol
    Given the suffix field has a value
    When I click the Info symbol
    Then the number stays unchanged and no help popup appears

  Scenario: Increase the custom value from one
    Given Custom style shows 1
    When I choose its increment button
    Then Custom style shows 1.5

  Scenario: Decrease the custom value from one and a half
    Given Custom style shows 1.5
    When I choose its decrement button
    Then Custom style shows 1
