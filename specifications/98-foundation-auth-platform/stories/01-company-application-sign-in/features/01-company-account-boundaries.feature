Feature: Keep my company account separate

  Rule: I can enter only a company account that I belong to through a linked sign-in method

    Scenario: An Acme member requests access to Beta
      Given I belong to Acme
      And I have no membership in Beta
      When I try to use Beta’s application with my Acme sign-in
      Then I cannot enter Beta’s application
      And I remain a member of Acme only

    Scenario: A new sign-in method reports my company email address
      Given I have an Acme account
      And a sign-in method reports my Acme email address
      And I have never linked that method to my Acme account
      When I try to use that method to enter my account
      Then I cannot enter my existing account with that method
      And my existing sign-in methods stay the same
