"""Negative tests for scripts/adlc-b3-closure.py (ADLC B3 #27). Run: python3 tests/adlc_b3_closure_script.py

Needs the pinned checkouts and a built target/debug/crabpot (the same inputs as the script's own verify command).
"""
import os
from pathlib import Path
import shutil
import stat
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
COMPILER = ROOT / "target/debug/crabpot"
CHECKOUTS = [
    "--ex-workflow", os.environ.get("B3_EX_WORKFLOW", "/Users/kktest/Documents/Codex/adlc-wt/ex-workflow"),
    "--ex-flow", os.environ.get("B3_EX_FLOW", str(Path.home() / "Documents/Projects/ex-flow")),
    "--exsorted", os.environ.get("B3_EXSORTED", str(Path.home() / "Documents/Projects/exsorted")),
]


def stub(directory, name, body):
    path = Path(directory) / name
    path.write_text("#!/bin/bash\n" + body)
    path.chmod(path.stat().st_mode | stat.S_IEXEC)
    return path


def script(command, compiler, root=ROOT):
    env = dict(os.environ, CRABPOT_PYTHON=os.environ.get("CRABPOT_PYTHON", "python3.15"))
    return subprocess.run(
        [sys.executable, str(root / "scripts/adlc-b3-closure.py"), command, *CHECKOUTS, "--compiler", str(compiler)],
        capture_output=True, text=True, env=env,
    )


OUT_DIR = 'for a in "$@"; do [ "$p" = "--out-dir" ] && o=$a; p=$a; done\n'


class ClosureScript(unittest.TestCase):
    def test_dropped_outputs_fail(self):
        with tempfile.TemporaryDirectory() as tmp:
            drop = stub(tmp, "drop.sh", f'{ROOT}/target/debug/crabpot "$@" || exit $?\n{OUT_DIR}'
                        '[ -n "$o" ] && rm -f "$o/core/rules.py" "$o/core/state.py"\nexit 0\n')
            result = script("compile", drop)
            self.assertNotEqual(result.returncode, 0, result.stdout[:300])
            # The failure must come from the output-set check (before any import), not from a side effect.
            self.assertIn("emitted set", result.stderr)

    def test_manifest_with_a_line_removed_fails(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "scripts").mkdir()
            (root / "python/crabpot").mkdir(parents=True)
            (root / "tests/fixtures/b3_closure").mkdir(parents=True)
            shutil.copy(ROOT / "scripts/adlc-b3-closure.py", root / "scripts")
            shutil.copy(ROOT / "python/crabpot/runtime.py", root / "python/crabpot")
            lines = (ROOT / "tests/fixtures/b3_closure/inputs.sha256").read_text().splitlines(True)
            (root / "tests/fixtures/b3_closure/inputs.sha256").write_text("".join(lines[1:]))
            result = script("compile", COMPILER, root)
            self.assertNotEqual(result.returncode, 0, result.stdout[:300])
            self.assertIn("manifest", result.stderr)

    def test_refusal_line_on_stdout_with_exit_zero_fails(self):
        with tempfile.TemporaryDirectory() as tmp:
            noisy = stub(tmp, "noisy.sh", f'echo "x.ts:1:1: unsupported thing"\nexec {ROOT}/target/debug/crabpot "$@"\n')
            result = script("compile", noisy)
            self.assertNotEqual(result.returncode, 0, result.stdout[:300])
            self.assertIn("refusal", result.stderr)

    def test_the_real_compile_passes(self):
        result = script("compile", COMPILER)
        self.assertEqual(result.returncode, 0, result.stderr)


if __name__ == "__main__":
    unittest.main()
