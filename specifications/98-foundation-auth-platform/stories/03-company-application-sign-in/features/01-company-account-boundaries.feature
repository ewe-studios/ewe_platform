Feature: Keep company accounts separate

  Rule: A company sign-in requires membership and a linked method for that company

    Scenario: An Acme member requests access to Beta
      Given Alex belongs to Acme
      And Alex has no membership in Beta
      When Alex tries to enter Beta’s application with an Acme sign-in
      Then the application denies access to Beta
      And Alex stays a member of Acme only

    Scenario: An unlinked method reports the same email address
      Given Alex has an Acme account
      And an unlinked sign-in method reports Alex’s Acme email address
      When Alex tries to sign in to Acme with the unlinked method
      Then Alex cannot enter the existing Acme account
      And Acme adds no link to that account
