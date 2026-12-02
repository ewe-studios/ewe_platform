Feature: Create a company and enter it as its owner

  Scenario: The platform owner creates a company
    Given I sign in as the sole platform owner
    And Acme does not exist
    When I request to create Acme
    Then Acme becomes available with its own people, information, and access rules
    And my platform account is linked to my own Acme account when Acme becomes available

  Scenario: The platform owner enters the company through a company account
    Given I sign in as the sole platform owner
    And Acme is available with my linked Acme account
    When I select Acme
    Then I enter Acme through my Acme account
    And Acme's access rules apply to what I do there

  Scenario: The platform cannot prepare the owner's company account
    Given I sign in as the sole platform owner
    And Acme does not exist
    When I request to create Acme
    And the platform cannot prepare my Acme account
    Then Acme does not become available
    And I cannot enter Acme

  Scenario: A company administrator tries to create a company
    Given I sign in as an administrator of Acme
    And I am not the platform owner
    When I try to create Beta
    Then I cannot create Beta
    And no Beta account is created for me
