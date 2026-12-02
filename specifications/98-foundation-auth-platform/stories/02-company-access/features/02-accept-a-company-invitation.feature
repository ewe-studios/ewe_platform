Feature: Accept a company invitation

  Background:
    Given the SuperAdmin has created Acme

  Rule: An invited person proves control of the mailbox before choosing a sign-in method

    Scenario Outline: Alex accepts an invitation from Acme
      Given Sam is an Acme administrator
      And Sam has sent an ordinary membership invitation to Alex’s email address
      When Alex proves control of the invited mailbox
      And Alex proves control of <method> and accepts the invitation
      Then Alex becomes an ordinary member of Acme
      And Acme links the chosen method to Alex’s Acme account
      And Sam can see Alex and the linked method in Acme’s member list
      And this membership gives Alex no access to another company or the central administration app

      Examples:
        | method                                   |
        | a sign-in method for the invited address |
        | Google with a different email address    |

    Scenario: Alex cannot prove control of the invited mailbox
      Given Sam has sent an ordinary membership invitation to Alex’s email address
      When Alex tries to accept the invitation without proving control of that mailbox
      Then Alex cannot choose a sign-in method for the invitation
      And the invitation grants no Acme membership
