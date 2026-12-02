Feature: Sign in to a company application

  Background:
    Given Alex belongs to Acme and has a linked sign-in method
    And Acme permits Alex to read the requested report

  Rule: The application signs Alex in only after it confirms Alex’s Acme account

    Scenario: Alex signs in to read an Acme report
      Given Alex is signed out of Acme’s reporting application
      When Alex requests the report
      And Alex signs in with the linked method
      Then the application confirms Alex’s Acme account before it signs Alex in
      And the application opens the requested report

    Scenario: Alex returns after Google changes Alex’s email address
      Given Alex previously signed in with a linked Google account
      And the email address for that Google account has changed
      When Alex uses the same Google account to sign in again
      Then the application signs Alex in to the existing Acme account
      And Alex can still read reports that Acme permits Alex to read

    Scenario: Alex’s earlier Acme sign-in expires
      Given Alex’s earlier Acme sign-in has expired
      When Alex requests an Acme report
      Then the application keeps the report private until Alex signs in again

    Scenario: Alex signs in again after Acme sign-in expires
      Given the application has asked Alex to sign in again for an Acme report
      When Alex proves control of the linked sign-in method again
      Then the application signs Alex in to the existing Acme account
      And Alex can continue to the requested report

    Scenario: The application cannot confirm Alex’s Acme account
      Given Alex is signed out of Acme’s reporting application
      When Alex tries to sign in and the application cannot confirm Alex’s Acme account
      Then Alex stays signed out
      And the application keeps the requested report private
