from pathlib import Path
import re
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "ui"))
from check_behaviours import check


class BehaviourChecks(unittest.TestCase):
    def test_bindings_and_wire_forms(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source = root / "Sources/EweUI"
            source.mkdir(parents=True)
            (source / "DialogBinding.swift").write_text("struct DialogBinding {}")
            rows = {"dialog":{"shared":"DIALOG","ios":"DialogBinding"}, "hover":{"custom":"hover"}}
            matrix = {"behaviours":rows,"components":{"sheet":{"behaviours":["dialog"],"native":True}}}
            self.assertEqual(check(matrix,"ios",root),[])
            self.assertIn("has no android form", check(matrix,"android",root)[0])
            rows["dialog"]["ios"]="Missing"
            self.assertIn("binding `Missing` not found",check(matrix,"ios",root)[0])
            rows["hover"]={}
            matrix["components"]["sheet"]["behaviours"].append("new")
            errors=check(matrix,"ios",root)
            self.assertIn("hover: expected one wire form",errors)
            self.assertIn("sheet: unknown behaviour `new`",errors)


    def test_ios_cli_rejects_a_native_dialog_with_an_unbound_behaviour(self):
        root = Path(__file__).resolve().parents[3]
        source = root / "backends/foundation_ui_components/behaviours.toml"
        matrix, count = re.subn(
            r"(?ms)^\[components\.dialog\]\n.*?^native = false$",
            '[components.dialog]\nbehaviours = ["dialog", "focus_trap", "transition"]\nnative = true',
            source.read_text(),
        )
        self.assertEqual(count, 1)
        with tempfile.TemporaryDirectory() as directory:
            fixture = Path(directory) / "behaviours.toml"
            fixture.write_text(matrix)
            result = subprocess.run(
                [sys.executable, root / "scripts/ui/check_behaviours.py", "ios", "--matrix", fixture],
                capture_output=True,
                text=True,
                check=False,
            )
        self.assertEqual(result.returncode, 1)
        self.assertIn("dialog: behaviour `focus_trap` has no ios form", result.stdout + result.stderr)


if __name__ == "__main__":
    unittest.main()
