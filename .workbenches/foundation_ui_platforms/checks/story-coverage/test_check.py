"""Verify scenario placement in the story coverage check."""

import unittest

from check import check_feature


class ScenarioPlacementTests(unittest.TestCase):
    def test_scenarios_require_a_preceding_named_rule(self):
        for keyword in ("Scenario", "Scenario Outline"):
            with self.subTest(keyword=keyword):
                errors = []
                check_feature("feature.md", f"""```gherkin
Feature: Read a value

  {keyword}: Read a value without a rule
    Given the value appears
    When I read it
    Then I see 20

  Rule: The chart shows the value
    Scenario: Read the chart
      Given the chart appears
      When I read it
      Then I see 20
```
""", errors)
                self.assertEqual(errors, ["feature.md: scenario before a named Rule"])

    def test_named_rule_allows_both_scenario_types(self):
        errors = []
        check_feature("feature.md", """```gherkin
Feature: Read a value

  Rule: The chart shows the value
    Scenario: Read the chart
      Given the chart appears
      When I read it
      Then I see 20

    Scenario Outline: Read a chart value
      Given the chart shows <item>
      When I read its value
      Then I see <value>

      Examples:
        | item    | value |
        | Surplus | 20    |
```
""", errors)
        self.assertEqual(errors, [])

    def test_background_and_initial_observation_supply_setup(self):
        errors = []
        check_feature("feature.md", """```gherkin
Feature: Read a value

  Background:
    Given the chart appears

  Rule: The chart shows the value

    Background:
      Given the chart has one value

    Scenario: Read the chart
      Then the value starts at 20
      When I add 1
      Then I see 21
```
""", errors)
        self.assertEqual(errors, [])

    def test_initial_observation_does_not_replace_action_outcome(self):
        errors = []
        check_feature("feature.md", """```gherkin
Feature: Read a value

  Background:
    Given the chart appears

  Rule: The chart shows the value

    Scenario: Read the chart
      Then the value starts at 20
      When I add 1
```
""", errors)
        self.assertEqual(errors, ["feature.md: Read the chart needs Given, When and Then in order"])
