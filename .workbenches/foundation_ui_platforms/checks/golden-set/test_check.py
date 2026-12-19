"""Regression checks for incomplete or inconsistent golden set inputs."""

import json
from pathlib import Path
import tempfile
import unittest

from check import check_gallery, check_legacy_cases, check_membership, check_supplemental, compile_cases

SCENARIO = """  Scenario: Open the page
    Given the page is closed
    When I select the page
    Then the page opens
"""


def marked_cases(kind):
    return (
        f"<!-- {kind}-cases-start -->\n"
        f"```gherkin\nFeature: Example page\n{SCENARIO}```\n"
        f"<!-- {kind}-cases-end -->\n"
    )


class GoldenSetTest(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory(dir=Path(__file__).resolve().parent)
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        self.problems = []

    def write(self, path, content):
        target = self.root / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(content, encoding="utf-8")
        return target

    def test_exact_lock_membership(self):
        def manifest(paths):
            return self.write("lock.json", json.dumps({
                "specifications": [{"path": path} for path in paths],
            }))

        check_membership(manifest(["one", "two"]), {"one", "two"}, self.problems)
        self.assertEqual(self.problems, [])
        check_membership(manifest(["one", "other", "one"]), {"one", "two"}, self.problems)
        self.assertEqual(self.problems, [
            "Lock membership: missing two",
            "Lock membership: unexpected other",
            "Lock membership: duplicate one",
        ])

    def test_duplicate_example_row(self):
        path = self.write("cases.feature", """Feature: Open a page
  Scenario Outline: Open the <page> page
    Given the catalog is open
    When I select <page>
    Then the <page> page opens

    Examples:
      | page |
      | Home |
      | Home |
""")
        self.assertEqual(compile_cases(path, self.problems), 2)
        self.assertTrue(any("duplicate example" in problem for problem in self.problems))

    def test_wrong_index_count_and_file(self):
        path = Path("stories/02-button/features/03-story.md")
        self.write(path, "## Scenarios\n\n" + marked_cases("gallery"))
        self.assertEqual(check_gallery(self.root, {path}, {path: 2}, self.problems), 1)
        self.assertEqual(self.problems, [f"{path}: index lists 2 cases, found 1."])
        self.problems.clear()
        self.assertEqual(check_gallery(self.root, {path}, {}, self.problems), 0)
        self.assertEqual(self.problems, [f"Gallery index: missing {path}"])
        self.problems.clear()
        (self.root / path).unlink()
        check_gallery(self.root, {path}, {}, self.problems)
        self.assertIn(f"Gallery records: missing {path}", self.problems)

    def test_gallery_outside_scenarios_section(self):
        path = Path("stories/02-button/features/03-story.md")
        self.write(path, "## Background\n\n" + marked_cases("gallery"))
        self.assertEqual(check_gallery(self.root, {path}, {path: 1}, self.problems), 1)
        self.assertIn(f"{path}: gallery cases must be in the Scenarios section.", self.problems)

    def test_multiple_supplemental_blocks(self):
        path = "stories/02-button/features/01-base.md"
        self.write(path, "## Scenarios\n\n" + marked_cases("supplemental") * 2)
        self.assertEqual(check_supplemental(self.root, self.problems), 2)
        self.assertEqual(self.problems, [])

    def test_supplemental_requires_a_closing_marker(self):
        path = self.write("stories/02-button/features/01-base.md", "<!-- supplemental-cases-start -->\n")
        self.assertEqual(check_supplemental(self.root, self.problems), 0)
        self.assertEqual(self.problems, [f"{path}: supplemental case start marker has no end."])

    def test_reject_legacy_case_files(self):
        paths = ["checks/old.feature", "stories/02-button/checks/04-acceptance/gallery.feature"]
        for path in paths:
            self.write(path, "")
        check_legacy_cases(self.root, self.problems)
        self.assertEqual(self.problems, [
            f"Move legacy Gherkin file into a feature record: {path}." for path in paths
        ])

    def test_multiple_actions_and_initial_observation(self):
        path = self.write("cases.feature", """Feature: Open and close
  Scenario: Open and close the page
    Given the catalog is open
    Then the page is closed
    When I select the page
    Then the page opens
    When I dismiss the page
    Then the page closes
""")
        self.assertEqual(compile_cases(path, self.problems), 1)
        self.assertEqual(self.problems, [])

    def test_missing_outcome(self):
        path = self.write("cases.feature", """Feature: Open a page
  Scenario: Open the page
    Given the page is closed
    When I open the page
""")
        self.assertEqual(compile_cases(path, self.problems), 1)
        self.assertTrue(any("expected setup, action and observable outcome" in problem
                            for problem in self.problems))
