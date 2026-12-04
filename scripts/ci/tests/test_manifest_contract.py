"""Tests for the manifest contract CI selection (spec 78).

The checks live in `foundation_ci`; this file tests the planner selection.

Run: python3 -m unittest discover -s scripts/ci/tests
"""

import importlib.util
import sys
import unittest
from pathlib import Path

CI = Path(__file__).with_name("planner_reference.py")


def load_ci():
    spec = importlib.util.spec_from_file_location("ci_manifest_under_test", CI)
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


class CiSelection(unittest.TestCase):
    def setUp(self):
        self.ci = load_ci()

    def test_a_canonical_fixture_change_selects_the_manifest_contract_package(self):
        packages = {
            "manifest-contract": self.ci.Package(
                "manifest-contract", "specifications/completed/78-manifest-contract", False
            )
        }
        changes = self.ci.Changes(
            ["specifications/completed/78-manifest-contract/fixtures/valid/complete.json"]
        )
        self.assertEqual(
            set(self.ci.affected_with_reasons(changes, packages)), {"manifest-contract"}
        )

    def test_a_consumer_copy_change_selects_the_check_and_the_reader(self):
        packages = {
            "manifest-contract": self.ci.Package(
                "manifest-contract", "specifications/completed/78-manifest-contract", False
            ),
            "foundation_installer": self.ci.Package(
                "foundation_installer", "backends/foundation_installer", False
            ),
        }
        changes = self.ci.Changes(
            ["backends/foundation_installer/tests/fixtures/manifest/valid/complete.json"]
        )
        self.assertEqual(
            set(self.ci.affected_with_reasons(changes, packages)),
            {"manifest-contract", "foundation_installer"},
        )

    def test_the_plan_builds_the_two_checks(self):
        packages = self.ci.load_workspace()
        self.assertIn("manifest-contract", packages)
        settings = self.ci.load_settings(packages)["manifest-contract"]
        plan = self.ci.commands("manifest-contract", settings, "uat", "linux")
        self.assertEqual(
            plan["build"],
            [
                ["foundation-ci", "manifest-contract", "--check-schema"],
                ["foundation-ci", "manifest-contract", "--check-copies"],
            ],
        )
        for step in ("fmt", "clippy", "test", "wasm"):
            self.assertEqual(plan[step], [], step)


if __name__ == "__main__":
    unittest.main()
