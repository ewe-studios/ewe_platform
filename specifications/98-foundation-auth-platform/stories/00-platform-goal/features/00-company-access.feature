Feature: Give people access to their company’s applications

  Rule: Each company manages access for its own members

    Scenario: Acme invites Alex to use its reporting application
      Given the deployer has verified ownership and is the sole owner of the authentication service
      And the owner has created Acme and appointed Sam as an Acme administrator
      And Acme permits its members to read company reports
      When Sam invites Alex to Acme
      And Alex proves control of the invited email address and accepts the invitation
      And Alex signs in to the reporting application with the method Alex linked to the Acme account
      Then Alex can read Acme’s reports as an ordinary member
      And Sam can see Alex and the linked sign-in method in Acme’s member list
      And Alex’s Acme membership gives Alex no access to another company
