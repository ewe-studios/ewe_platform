Feature: Manage members within one company

  Background:
    Given the SuperAdmin has created Acme

  Rule: An administrator manages members within their own company

    Scenario Outline: Someone without Acme administrator access tries to manage Acme members
      Given <person> has no Acme administrator role
      When they try to <action>
      Then Acme denies the request

      Examples:
        | person                  | action                                    |
        | an ordinary Acme member | invite an ordinary member to Acme         |
        | an ordinary Acme member | view an Acme member’s linked methods      |
        | a Beta administrator    | invite an ordinary member to Acme         |
        | a Beta administrator    | view an Acme member’s linked methods      |
