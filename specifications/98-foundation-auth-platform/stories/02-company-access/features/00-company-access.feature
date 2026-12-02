Feature: Grant and remove company roles

  Background:
    Given the SuperAdmin has created Acme

  Rule: Only the SuperAdmin grants or removes company roles

    Scenario: The SuperAdmin appoints Sam as an Acme administrator
      When the SuperAdmin grants Sam the Acme administrator role
      Then Sam can invite ordinary members to Acme
      And Sam can view Acme members and their linked sign-in methods

    Scenario: The SuperAdmin removes Sam’s Acme administrator role
      Given Sam is an Acme administrator
      When the SuperAdmin removes Sam’s Acme administrator role
      Then Sam can no longer invite Acme members as an administrator
      And Sam can no longer view members’ linked methods as an administrator

    Scenario Outline: An Acme administrator tries to change a role
      Given Sam is an Acme administrator
      When Sam tries to <change> a role for an Acme member
      Then the role stays the same

      Examples:
        | change |
        | grant  |
        | remove |
