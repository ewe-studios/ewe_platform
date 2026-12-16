Feature: Radio in the component gallery

  Scenario: Open Radio
    Given I have the component gallery open
    When I open Radio
    Then one size menu shows "Size: Medium"
    And Delivery shows exactly these choices vertically
      | Choice | Note | State |
      | Standard delivery | Arrives in 3–5 business days. | checked |
      | Express delivery | Arrives the next business day. | clear |
      | Store pickup | Unavailable for this order. | disabled and clear |
    And Billing cycle shows Monthly, Yearly and Lifetime horizontally with Yearly selected

  Scenario: Choose Express delivery
    Given Standard delivery and Yearly are selected
    When I choose Express delivery
    Then Express alone becomes selected and Yearly stays current

  Scenario: Choose Store pickup
    Given Express delivery and Yearly are selected
    When I choose Store pickup
    Then Express delivery and Yearly remain selected and pickup stays disabled and clear

  Scenario: Choose Lifetime
    Given Standard delivery and Yearly are selected
    When I choose Lifetime
    Then Lifetime alone is checked in Billing cycle and Standard delivery stays selected

  Scenario: Change size
    Given Express delivery and Monthly are selected
    When I choose XSmall, Small, Medium and Large in turn from the size menu
    Then all six circles measure 12, 14, 16 and 18 pixels respectively at each step
    And both groups retain their separate choices
    And Standard delivery shows “Arrives in 3–5 business days.”
    And Express delivery shows “Arrives the next business day.”
    And Store pickup stays disabled with “Unavailable for this order.”

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Radio | Choose one option from a set. |
      | Delivery | Choose one option from a clearly described set. |
      | Billing cycle | Horizontal groups work for short, related choices. |
