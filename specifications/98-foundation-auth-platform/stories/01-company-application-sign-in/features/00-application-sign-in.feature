Feature: Sign in to a company application

  Rule: The application grants access only after it confirms my company identity

    Scenario: Alex returns after a change of email address
      Given I belong to Acme and can use its reporting application
      And I previously used my linked Google account to sign in there
      And my email address at Google has changed
      When I use that Google account to sign in again
      Then the reporting application recognizes my existing Acme account
      And I can read the same reports that Acme still permits me to read

    Scenario: My earlier sign-in has expired
      Given I belong to Acme and can use its reporting application
      And my earlier Acme sign-in has expired
      When I request an Acme report
      And I prove my identity through my linked sign-in method
      Then I can continue to the report with my Acme account

    Scenario: The application cannot confirm that the sign-in belongs to me
      Given I have signed out of Acme’s reporting application
      When I try to sign in again
      And the application cannot confirm my identity with Acme
      Then I remain signed out of the application
      And the application keeps my reports private
