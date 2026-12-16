Feature: Radio in the component gallery

  Scenario: Open Radio
    Given I have the component gallery open
    When I open Radio
    Then Delivery starts with Standard delivery selected and Arrives in 3–5 business days.
    And Express delivery promises the next business day and Store pickup is unavailable
    And Billing cycle shows Monthly, Yearly and Lifetime horizontally with Yearly selected

  Scenario: Choose Express delivery
    Given Standard is selected
    When I choose Express delivery
    Then Express alone becomes selected and Yearly stays current

  Scenario: Choose Store pickup
    Given Express is selected
    When I choose Store pickup
    Then Express remains selected and pickup stays disabled

  Scenario: Choose Lifetime
    Given Yearly is selected
    When I choose Lifetime
    Then Monthly and Yearly are clear and Delivery stays unchanged

  Scenario: Change size
    Given a delivery and billing cycle are selected
    When I change size
    Then both groups retain their separate choices
    And Standard delivery shows “Arrives in 3–5 business days.”
    And Express delivery shows “Arrives the next business day.”
    And Store pickup stays disabled with “Unavailable for this order.”

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | Choose one option from a set. |
      | Delivery | Choose one option from a clearly described set. |
      | Billing cycle | Horizontal groups work for short, related choices. |
