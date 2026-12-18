"""Opt-in, offline downstream conformance probe; no source or domain logic is vendored."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
FIXTURES = ROOT / "tests/fixtures/portable_dependency"
REVISION = "7b26d0bc5f3cea94aecf6f184f2aaadab7eeb7c8"
INPUTS = {
    "src/common/independence.ts": "9b80043dae3dd44d0919c50ff5454c94a3d34295ae388519e532de35cb41f9f7",
    "src/common/frozen.ts": "b6951cae2e7d43627fb3310945a81dca44f6137316eb76f16886ae4895638a4f",
}
# Known A3 subset boundaries, not desired permanent refusals. A changed result
# deliberately fails the probe so the inventory must be reviewed, not ignored.
REFUSALS = {
    "overload": ("export function size(x: string): number;\nexport function size(x: string): number { return x.length; }", "function overload"),
    "round": ("export function round(x: number): number { return Math.round(x); }", "Math.round"),
    "source_collision": ("export function fooBar(x: number): number { return x; }\nexport function foo_bar(x: number): number { return x; }", "name collision"),
    "increment": ("export function take(o: {n: number}): number { return o.n++; }", "update expression"),
    "increment_read_twice": ("export function take(xs: number[]): number { let i = 0; return xs[i] + xs[i++]; }", "update expression"),
    "dynamic": ("export function keyed(key: string, value: number): object { return { get [key]() { return value; } }; }", "object method or accessor"),
    "computed_method": ("export function keyed(k: string): object { return { [k]() { return 1; } }; }", "computed property key"),
    "regex": ("export function match(s: string): boolean { return new RegExp('a', 'u').test(s); }", "RegExp with flags"),
    "optional": ("export function first(xs: number[][]): number[] | undefined { return xs[0]?.filter(x=>x>0); }", "optional chaining"),
    "constructor": ("export class CustomError extends Error { constructor(message: string) { if (!message) throw new Error('empty'); super(message); } }", "first statement"),
    "unmapped": ("import { missing } from 'unmapped-module';\nexport function probe(): number { return missing(); }", "no compiled module and no declared adapter"),
}


def run(args, cwd, expected=0):
    result = subprocess.run(args, cwd=cwd, capture_output=True, timeout=120)
    if result.returncode != expected:
        raise RuntimeError(f"{args}: exit {result.returncode}, expected {expected}\n{result.stderr.decode(errors='replace')}")
    return result


def digest(data):
    return hashlib.sha256(data).hexdigest()


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def build(compiler, work, sources, output):
    (work / output).mkdir()
    options = ["--runtime-module", "._crabpot_runtime"]
    run([compiler, *sources, "--out-dir", output, *options], work)
    run([compiler, "--emit-runtime", f"{output}/_crabpot_runtime.py"], work)
    return {p.name: digest(p.read_bytes()) for p in sorted((work / output).glob("*.py"))}


def check_refusal(compiler, work, name, inputs, diagnostic):
    output = f"reject_{name}"
    (work / output).mkdir()
    result = run([compiler, "src/generic.ts", *inputs, "--out-dir", output], work, expected=1)
    require(not list((work / output).iterdir()), f"{name}: partial output")
    stderr = result.stderr.decode()
    require(diagnostic in stderr, f"{name}: unexpected diagnostic: {stderr}")
    return stderr.strip()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--consumer", required=True, type=Path, help="local ex-workflow Git checkout containing the pinned revision")
    parser.add_argument("--compiler", required=True, type=Path, help="Crabpot binary built from the reviewed compiler source")
    parser.add_argument("--node-oracle", action="store_true", help="also run the installed, version-checked dependency reference on Node (not Python parity)")
    args = parser.parse_args()
    consumer = args.consumer.resolve()
    compiler = str(args.compiler.resolve())
    python = os.environ.get("CRABPOT_PYTHON", "python3")
    evidence = {
        "consumer_revision": REVISION,
        "source_sha256": INPUTS,
        "compiler_sha256": digest(Path(compiler).read_bytes()),
        "compiler_version": run([compiler, "--version"], ROOT).stdout.decode().strip(),
        "node_version": run(["node", "--version"], ROOT).stdout.decode().strip(),
        "python_version": run([python, "--version"], ROOT).stdout.decode().strip(),
        "cargo_lock_sha256": digest((ROOT / "Cargo.lock").read_bytes()),
        "compiler_checkout": run(["git", "rev-parse", "HEAD"], ROOT).stdout.decode().strip(),
        "compiled_scope": "two independent consumer validation modules plus test driver; no scheduler or external sort closure",
    }
    with tempfile.TemporaryDirectory(prefix="crabpot-portable-") as tmp:
        work = Path(tmp)
        (work / "src").mkdir()
        for path, expected in INPUTS.items():
            data = run(["git", "show", f"{REVISION}:{path}"], consumer).stdout
            require(digest(data) == expected, f"source digest mismatch: {path}")
            (work / "src" / Path(path).name).write_bytes(data)
        for fixture in FIXTURES.glob("*.ts"):
            shutil.copyfile(fixture, work / "src" / fixture.name)
        sources = ["src/independence.ts", "src/frozen.ts", "src/probe.ts", "src/generic.ts"]
        evidence["fixture_sha256"] = {p.name: digest(p.read_bytes()) for p in sorted(FIXTURES.glob("*.ts"))}
        evidence["generated_sha256"] = build(compiler, work, sources, "generated")
        require(evidence["generated_sha256"] == build(compiler, work, sources, "repeated"), "non-deterministic generated bytes")
        evidence["oracles"] = {}
        for module, function in [("probe", "probe"), ("generic", "oracle")]:
            node = run(["node", "--input-type=module", "-e", f"import {{ {function} }} from './src/{module}.ts'; console.log({function}());"], work).stdout
            py = run([python, "-c", f"from generated.{module} import {function}; print({function}())"], work).stdout
            require(node == py, f"{module}: Node/Python divergence: {node!r} != {py!r}")
            evidence["oracles"][module] = json.loads(node)
        evidence["refusals"] = {}
        for name, (source, diagnostic) in REFUSALS.items():
            path = f"src/{name}.ts"
            (work / path).write_text(source, encoding="utf-8")
            evidence["refusals"][name] = check_refusal(compiler, work, name, [path], diagnostic)
        for folder in ("a", "b"):
            (work / folder).mkdir()
            (work / folder / "index.ts").write_text(f"export function {folder}(): number {{ return 1; }}", encoding="utf-8")
        evidence["refusals"]["duplicate_stem"] = check_refusal(compiler, work, "duplicate_stem", ["a/index.ts", "b/index.ts"], "not a distinct Python identifier")
    if args.node_oracle:
        lock = run(["git", "show", f"{REVISION}:pnpm-lock.yaml"], consumer).stdout
        expected_versions = {"ex-flow": "1.1.1", "exsorted": "1.2.3"}
        require(lock == (consumer / "pnpm-lock.yaml").read_bytes(), "consumer lock differs from pin")
        for package, version in expected_versions.items():
            installed = json.loads((consumer / "node_modules" / package / "package.json").read_bytes())
            require(installed["version"] == version, f"wrong installed {package} version")
        oracle = (FIXTURES / "scheduler-oracle.mjs").read_text(encoding="utf-8")
        node = run(["node", "--input-type=module", "-e", oracle], consumer).stdout
        require(node == run(["node", "--input-type=module", "-e", oracle], consumer).stdout, "non-deterministic dependency oracle")
        evidence["node_only_dependency_reference"] = {
            "versions": expected_versions,
            "pnpm_lock_sha256": digest(lock),
            "fixture_sha256": digest(oracle.encode()),
            "results": json.loads(node),
            "scope": "installed package reference only; not authentication or Python parity",
        }
    evidence["result"] = "PASS bounded slice; NO-GO full closure"
    print(json.dumps(evidence, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
