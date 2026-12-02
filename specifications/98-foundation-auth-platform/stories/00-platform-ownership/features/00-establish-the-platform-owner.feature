Feature: Establish the platform owner

  Context:
    The platform in this example is the marketplace.
    Its owner runs the marketplace and grants access to market providers.
    A provider can register and create a market. Each shop keeps its own information.

  Scenario: I establish ownership before any shop exists
    Given the new platform is available and has no owner
    And there are no shops
    When I sign in to the platform
    And I supply the correct setup secret
    And I complete verification at the configured owner's email address
    Then I become the sole platform owner
    And first-time setup closes
    And I can use the platform administration app
    And there are still no shops

  Scenario: I supply an incorrect setup secret
    Given the new platform is available and has no owner
    And I sign in to the platform
    When I supply an incorrect setup secret
    Then I do not gain owner authority
    And first-time setup remains open

  Scenario: I do not complete verification at the owner's email address
    Given the new platform is available and has no owner
    And I sign in to the platform
    And I supply the correct setup secret
    When I leave verification at the configured owner's email address incomplete
    Then I do not gain owner authority
    And first-time setup remains open

  Scenario: I try first-time setup after the platform establishes its owner
    Given the platform has an owner
    When I try to start first-time setup
    Then I cannot start first-time setup
    And the existing owner keeps sole owner authority

  Scenario: I try first-time setup while the platform is unavailable
    Given the platform cannot confirm whether it has an owner
    When I try to start first-time setup
    Then I cannot start first-time setup
    And I gain no owner authority

  Scenario: Two people try to finish first-time setup together
    Given the platform has no owner
    And two people have each met the setup requirements
    When both try to claim ownership at the same time
    Then only one person becomes the owner
    And first-time setup closes
