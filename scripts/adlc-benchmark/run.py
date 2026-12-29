"""Standalone public calibration oracles for ADLC F2. Standard library only."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]
MANIFEST = ROOT / "docs/adlc/benchmarks/tasks.json"


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def run(args, cwd):
    return subprocess.run(args, cwd=cwd, text=True, capture_output=True, timeout=120)


def classify(compiled, executed, expected):
    if compiled.returncode:
        return "compile_refusal" if compiled.returncode == 1 else "tool_error"
    if executed.returncode:
        return "runtime_error"
    return "match" if executed.stdout == expected else "semantic_mismatch"


def evaluate(task, compiler, node, python, mode, folder):
    source = ROOT / task["source"]
    answer = ROOT / task["oracle"]
    for path in (source, answer):
        if digest(path) != task["sha256"][str(path.relative_to(ROOT))]:
            raise ValueError("fixture changed: " + str(path.relative_to(ROOT)))
    # Staging preserves source bytes and isolates generated outputs from the corpus.
    staged = folder / "probe.ts"
    staged.write_bytes(source.read_bytes())
    (folder / "package.json").write_text('{"type":"module"}\n')
    expected = answer.read_text()
    reference = run([node, "--no-warnings", "--input-type=module", "-e",
                     "import('./probe.ts').then(m => console.log(m.probe()))"], folder)
    if reference.returncode or reference.stdout != expected:
        raise ValueError("independent Node oracle disagrees with frozen answer: " + reference.stderr)
    generated = folder / "probe.py"
    compiled = run([compiler, str(staged), "-o", str(generated)], ROOT)
    executed = (run([python, "-B", "-c", "from probe import probe; print(probe())"], folder)
                if compiled.returncode == 0 else None)
    verdict = classify(compiled, executed, expected)
    if mode == "baseline":
        accepted = (verdict == "compile_refusal"
                    and task["baseline_diagnostic"] in compiled.stderr
                    and not generated.exists())
    else:
        accepted = verdict == "match"
    return {"task": task["id"], "verdict": verdict, "accepted": accepted,
            "compiler_exit": compiled.returncode, "diagnostic": compiled.stderr.replace(str(folder), "<task>"),
            "python_stderr": executed.stderr if executed else None,
            "emitted_sha256": digest(generated) if generated.exists() else None,
            "python_stdout_sha256": (hashlib.sha256(executed.stdout.encode()).hexdigest()
                                     if executed else None),
            "node_stdout_sha256": hashlib.sha256(reference.stdout.encode()).hexdigest()}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--compiler", required=True)
    parser.add_argument("--compiler-source-sha", required=True,
                        help="declared build input commit; binary SHA-256 is recorded separately")
    parser.add_argument("--node", default=os.environ.get("CRABPOT_NODE", "node"))
    parser.add_argument("--python", default=os.environ.get("CRABPOT_PYTHON", sys.executable))
    parser.add_argument("--mode", choices=("baseline", "reference"), default="reference")
    args = parser.parse_args()
    try:
        compiler = str(Path(args.compiler).resolve())
        manifest = json.loads(MANIFEST.read_text())
        if args.mode == "baseline" and args.compiler_source_sha != manifest["baseline_sha"]:
            raise ValueError("baseline requires the manifest's exact historical compiler SHA")
        node_version = run([args.node, "--version"], ROOT).stdout.strip()
        if node_version != manifest["toolchains"]["node"]:
            raise ValueError("Node must be " + manifest["toolchains"]["node"])
        version = run([args.python, "-c", "import sys; print('.'.join(map(str, sys.version_info[:3])))"], ROOT)
        if version.returncode or tuple(map(int, version.stdout.strip().split("."))) < (3, 11):
            raise ValueError("Python 3.11 or later required")
        with tempfile.TemporaryDirectory(prefix="crabpot-f2-") as scratch:
            results = []
            for task in manifest["tasks"]:
                folder = Path(scratch) / task["id"]
                folder.mkdir()
                results.append(evaluate(task, compiler, args.node, args.python, args.mode, folder))
            # Invalid inputs must be diagnosed independently of semantic comparisons.
            invalid = Path(scratch) / "invalid.ts"
            invalid.write_text("export function load(name: string) { return import(name); }\n")
            output = Path(scratch) / "invalid.py"
            refusal = run([compiler, str(invalid), "-o", str(output)], ROOT)
            invalid_ok = (refusal.returncode == 1 and "unsupported" in refusal.stderr
                          and "import(name)" in refusal.stderr and not output.exists())
            passed = all(row["accepted"] for row in results) and invalid_ok
            print(json.dumps({"result": "PASS" if passed else "FAIL", "mode": args.mode,
                              "declared_compiler_source_sha": args.compiler_source_sha,
                              "compiler_sha256": digest(Path(compiler)), "manifest_sha256": digest(MANIFEST),
                              "node": node_version, "python": version.stdout.strip(),
                              "tasks": results, "invalid_input": {"accepted": invalid_ok,
                              "exit": refusal.returncode, "diagnostic": refusal.stderr.replace(scratch, "<scratch>")}}, sort_keys=True))
            return 0 if passed else 1
    except (OSError, ValueError, subprocess.TimeoutExpired) as error:
        print(json.dumps({"result": "INVALID", "reason": str(error)}, sort_keys=True))
        return 2


if __name__ == "__main__":
    sys.exit(main())
