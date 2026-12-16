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

  Scenario: Choose XSmall from Medium
    Given Express delivery and Monthly are the only checked choices
    And all six circles measure 16 pixels across
    And the open size menu lists XSmall, Small, Medium and Large with only Medium marked
    When I choose XSmall
    Then the menu closes and the button reads "Size: XSmall"
    And all six circles measure 12 pixels across
    And Express delivery and Monthly remain the only checked choices
    And Standard delivery shows “Arrives in 3–5 business days.”
    And Express delivery shows “Arrives the next business day.”
    And Store pickup stays disabled and clear with “Unavailable for this order.”

  Scenario: Choose Small from XSmall
    Given Express delivery and Monthly are the only checked choices
    And all six circles measure 12 pixels across
    And the open size menu lists XSmall, Small, Medium and Large with only XSmall marked
    When I choose Small
    Then the menu closes and the button reads "Size: Small"
    And all six circles measure 14 pixels across
    And Express delivery and Monthly remain the only checked choices
    And Standard delivery shows “Arrives in 3–5 business days.”
    And Express delivery shows “Arrives the next business day.”
    And Store pickup stays disabled and clear with “Unavailable for this order.”

  Scenario: Choose Medium from Small
    Given Express delivery and Monthly are the only checked choices
    And all six circles measure 14 pixels across
    And the open size menu lists XSmall, Small, Medium and Large with only Small marked
    When I choose Medium
    Then the menu closes and the button reads "Size: Medium"
    And all six circles measure 16 pixels across
    And Express delivery and Monthly remain the only checked choices
    And Standard delivery shows “Arrives in 3–5 business days.”
    And Express delivery shows “Arrives the next business day.”
    And Store pickup stays disabled and clear with “Unavailable for this order.”

  Scenario: Choose Large from Medium
    Given Express delivery and Monthly are the only checked choices
    And all six circles measure 16 pixels across
    And the open size menu lists XSmall, Small, Medium and Large with only Medium marked
    When I choose Large
    Then the menu closes and the button reads "Size: Large"
    And all six circles measure 18 pixels across
    And Express delivery and Monthly remain the only checked choices
    And Standard delivery shows “Arrives in 3–5 business days.”
    And Express delivery shows “Arrives the next business day.”
    And Store pickup stays disabled and clear with “Unavailable for this order.”

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Radio | Choose one option from a set. |
      | Delivery | Choose one option from a clearly described set. |
      | Billing cycle | Horizontal groups work for short, related choices. |
