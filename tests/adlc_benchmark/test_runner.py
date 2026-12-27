"""Negative controls for the F2 oracle, plus optional real-compiler fault injection."""
import importlib.util
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location("f2", ROOT / "scripts/adlc-benchmark/run.py")
f2 = importlib.util.module_from_spec(spec)
spec.loader.exec_module(f2)


class Verdicts(unittest.TestCase):
    def test_refusal_is_not_semantic_mismatch(self):
        self.assertEqual(f2.classify(subprocess.CompletedProcess([], 1), None, ""), "compile_refusal")

    def test_usage_error_is_not_compiler_refusal(self):
        self.assertEqual(f2.classify(subprocess.CompletedProcess([], 2), None, ""), "tool_error")

    def test_wrong_answer_is_not_a_match(self):
        self.assertEqual(f2.classify(subprocess.CompletedProcess([], 0),
                                    subprocess.CompletedProcess([], 0, "wrong"), "right"),
                         "semantic_mismatch")

    def test_exception_is_not_a_match(self):
        self.assertEqual(f2.classify(subprocess.CompletedProcess([], 0),
                                    subprocess.CompletedProcess([], 1, "right"), "right"),
                         "runtime_error")

    @unittest.skipUnless(os.environ.get("F2_COMPILER"), "set F2_COMPILER for real compiler negative control")
    def test_corrupt_python_answer_is_rejected(self):
        task = json.loads(f2.MANIFEST.read_text())["tasks"][0]
        with tempfile.TemporaryDirectory() as temp:
            folder = Path(temp)
            wrong = folder / "wrong-python"
            wrong.write_text("#!" + sys.executable + "\nprint('wrong')\n")
            wrong.chmod(0o755)
            row = f2.evaluate(task, str(Path(os.environ["F2_COMPILER"]).resolve()),
                              os.environ.get("CRABPOT_NODE", "node"), str(wrong), "reference", folder)
            self.assertEqual(row["verdict"], "semantic_mismatch")
            self.assertFalse(row["accepted"])


if __name__ == "__main__":
    unittest.main()
