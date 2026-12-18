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

    def test_the_real_parity_passes(self):
        result = script("parity", COMPILER)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn('"parity": "PASS"', result.stdout)

    def test_parity_fails_when_a_scenario_answers_differently(self):
        with tempfile.TemporaryDirectory() as tmp:
            wrong = self.rewriting_stub(tmp, '"n-"', '"m-"')
            result = script("parity", wrong)
            self.assertNotEqual(result.returncode, 0, result.stdout[:300])
            self.assertIn("scenarios differ from Node", result.stderr)
            self.assertIn('"parity": "FAIL"', result.stdout)
            self.assertNotIn('"parity": "PASS"', result.stdout)

    @staticmethod
    def rewriting_stub(tmp, old, new):
        """A compiler that compiles for real, then replaces `old` with `new` in the emitted driver module."""
        patch = Path(tmp) / "patch.py"
        patch.write_text(
            "import sys\npath, old, new = sys.argv[1:]\ntext = open(path).read()\n"
            "assert old in text, old\nopen(path, 'w').write(text.replace(old, new))\n"
        )
        return stub(tmp, "rewrite.sh", f'{ROOT}/target/debug/crabpot "$@" || exit $?\n{OUT_DIR}'
                    f'[ -n "$o" ] && python3 {patch} "$o/b3_driver.py" \'{old}\' \'{new}\'\nexit 0\n')

    def test_parity_fails_when_the_python_run_crashes(self):
        with tempfile.TemporaryDirectory() as tmp:
            crash = stub(tmp, "crash.sh", f'{ROOT}/target/debug/crabpot "$@" || exit $?\n{OUT_DIR}'
                         '[ -n "$o" ] && [ -f "$o/b3_driver.py" ] && echo \'raise RuntimeError("boom")\' >> "$o/b3_driver.py"\nexit 0\n')
            result = script("parity", crash)
            self.assertNotEqual(result.returncode, 0, result.stdout[:300])
            self.assertIn("parity: python driver", result.stderr)
            self.assertIn("boom", result.stderr)
            self.assertNotIn('"parity": "PASS"', result.stdout)

    def test_parity_fails_when_a_scenario_is_dropped(self):
        with tempfile.TemporaryDirectory() as tmp:
            drop = self.rewriting_stub(tmp, '"a.priority-descending"', '"a.dropped"')
            result = script("parity", drop)
            self.assertNotEqual(result.returncode, 0, result.stdout[:300])
            self.assertIn("where scenario a.priority-descending belongs", result.stderr)

    @staticmethod
    def root_with_driver(tmp, edit):
        """A copy of the script and its fixtures whose driver.ts is `edit(text)`."""
        root = Path(tmp) / "root"
        (root / "scripts").mkdir(parents=True)
        (root / "python/crabpot").mkdir(parents=True)
        (root / "tests/fixtures/b3_closure").mkdir(parents=True)
        shutil.copy(ROOT / "scripts/adlc-b3-closure.py", root / "scripts")
        shutil.copy(ROOT / "python/crabpot/runtime.py", root / "python/crabpot")
        for name in ("inputs.sha256", "node-hooks.mjs"):
            shutil.copy(ROOT / "tests/fixtures/b3_closure" / name, root / "tests/fixtures/b3_closure")
        text = (ROOT / "tests/fixtures/b3_closure/driver.ts").read_text()
        (root / "tests/fixtures/b3_closure/driver.ts").write_text(edit(text))
        return root

    def assert_pin_fails(self, edit):
        with tempfile.TemporaryDirectory() as tmp:
            result = script("parity", COMPILER, self.root_with_driver(tmp, edit))
            self.assertNotEqual(result.returncode, 0, result.stdout[:300])
            self.assertNotIn('"parity": "PASS"', result.stdout)
            self.assertIn("pinned", result.stderr)

    def test_parity_fails_when_the_driver_is_cut_to_16_scenarios(self):
        def cut(text):
            lines, kept = text.split("\n"), 0
            out = []
            for line in lines:
                if line.lstrip().startswith("lines.push(line("):
                    kept += 1
                    if kept > 16:
                        continue
                out.append(line)
            return "\n".join(out)
        self.assert_pin_fails(cut)

    def test_parity_fails_when_the_driver_has_an_extra_scenario(self):
        self.assert_pin_fails(lambda t: t.replace(
            '  lines.push(line("a.priority-descending", priorityDescending));',
            '  lines.push(line("a.priority-descending", priorityDescending));\n  lines.push(line("a.extra", priorityDescending));'))

    def test_parity_fails_when_a_scenario_is_renamed_in_the_driver(self):
        self.assert_pin_fails(lambda t: t.replace('"a.weight-lower"', '"a.weight-lowest"'))

    def test_parity_fails_when_two_scenarios_swap_places(self):
        def swap(text):
            one = '  lines.push(line("a.weight-higher", weightHigher));\n'
            two = '  lines.push(line("a.weight-lower", weightLower));\n'
            return text.replace(one + two, two + one)
        self.assert_pin_fails(swap)

    def test_parity_ignores_a_scenario_named_in_a_comment_but_pins_the_bytes(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = self.root_with_driver(tmp, lambda t: t.replace(
                "export function main(): string {", '// lines.push(line("a.in-a-comment", x));\nexport function main(): string {'))
            result = script("parity", COMPILER, root)
            self.assertNotEqual(result.returncode, 0, result.stdout[:300])
            self.assertIn("driver.ts changed", result.stderr)
            self.assertNotIn("scenarios", result.stderr)

    def test_parity_fails_when_the_driver_body_changes_with_the_scenarios_intact(self):
        self.assert_pin_fails(lambda t: t.replace("priorityDescending)", "priorityAscending)", 1))

    def test_parity_fails_when_the_id_asc_refusal_text_differs(self):
        with tempfile.TemporaryDirectory() as tmp:
            patch = Path(tmp) / "patch.py"
            patch.write_text(
                "import pathlib, sys\nroot = pathlib.Path(sys.argv[1])\nfor f in (root.rglob('*.py') if root.is_dir() else [root]):\n"
                "    t = f.read_text()\n    if 'outside ASCII is outside' in t:\n"
                "        f.write_text(t.replace('text outside ASCII is outside', 'text beyond ASCII is outside'))\n"
            )
            # The refusal text lives in the runtime, which the script emits in a second call (`--emit-runtime FILE`).
            different = stub(tmp, "text.sh", f'{ROOT}/target/debug/crabpot "$@" || exit $?\n'
                             'for a in "$@"; do [ "$p" = "--out-dir" ] && o=$a; [ "$p" = "--emit-runtime" ] && r=$a; p=$a; done\n'
                             f'[ -n "$o" ] && python3 {patch} "$o"\n[ -n "$r" ] && python3 {patch} "$r"\nexit 0\n')
            result = script("parity", different)
            self.assertNotEqual(result.returncode, 0, result.stdout[:300])
            self.assertIn("must raise exactly", result.stderr)


if __name__ == "__main__":
    unittest.main()
