"""Shared pieces of the member gates (member_bantamkit.py G6, member_exworkflow.py G7). Python 3.11+, stdlib only.

Loaded by path (the callers run under `python3 -I`, which drops the script directory from sys.path)."""

import importlib.util
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]


def runtime_submodule_files(crabpot):
    """J105-RTS (RFR m2): the runtime submodule files (`_regex.py`, ...) `crabpot --emit-runtime` writes beside the core,
    sorted: what the compiler under test ships, so a new submodule needs no edit in any gate script."""
    import tempfile

    with tempfile.TemporaryDirectory(prefix="crabpot-rt-") as tmp:
        core = Path(tmp) / "_core.py"
        subprocess.run([str(crabpot), "--emit-runtime", str(core)], check=True, capture_output=True)
        return sorted(p.name for p in Path(tmp).glob("*.py") if p != core)


def load_sibling(name):
    sys.dont_write_bytecode = True  # leave no __pycache__ beside the scripts
    spec = importlib.util.spec_from_file_location(f"corpus_{name}", HERE / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def interpreter(argument):
    """The Python that imports the generated modules: --python, else CRABPOT_PYTHON, else this one."""
    return argument or os.environ.get("CRABPOT_PYTHON") or sys.executable


def run_python(python, args, *, seed, timeout, cwd=None):
    """Run `python -P -B -s ARGS` with PYTHONHASHSEED=seed. NOT `-I`: `-I` implies `-E`, which ignores PYTHONHASHSEED (J105-CGR M2),
    so two runs would differ by chance and look like two seeds. `-P -B -s` is what diff.py runs; the PYTHON* variables of the
    caller are dropped, the seed is the only one set."""
    env = {k: v for k, v in os.environ.items() if not k.startswith("PYTHON")}
    env.update(PYTHONHASHSEED=str(seed), PYTHONDONTWRITEBYTECODE="1")
    return subprocess.run([python, "-P", "-B", "-s", *map(str, args)], capture_output=True, env=env, timeout=timeout, cwd=cwd)


def python_version(python):
    done = subprocess.run([python, "-c", "import platform; print(platform.python_version())"],
                          capture_output=True, text=True)
    return done.stdout.strip() if done.returncode == 0 else "unknown"


IMPORT_PROBE = r"""
import importlib, json, os, sys, traceback
sys.dont_write_bytecode = True
parent, package, names = sys.argv[1], sys.argv[2], json.loads(sys.argv[3])
sys.path.insert(0, parent)
failed = []
for name in names:
    try:
        importlib.import_module(f"{package}.{name}" if name else package)
    except BaseException as error:  # a module that cannot import is data, not a crash
        last = traceback.extract_tb(error.__traceback__)[-1:]
        where = f"{os.path.basename(last[0].filename)}:{last[0].lineno}" if last else "?"
        failed.append({"module": name, "error": f"{type(error).__name__}: {error}"[:300], "where": where})
print(json.dumps({"imported": len(names) - len(failed), "failed": failed}))
"""


def import_all(out_dir, package, modules, python, work):
    """Import every module of `out_dir` as `package.<module>` in ONE fresh interpreter (hash seed 0, no .pyc).

    Returns {"imported": n, "failed": [{module, error, where}], "python": version}. A crash of the interpreter itself
    counts every module as failed."""
    parent = Path(work) / "importcheck"
    if parent.exists():
        shutil.rmtree(parent)
    shutil.copytree(out_dir, parent / package)
    init = parent / package / "__init__.py"
    if not init.exists():
        init.write_text("", encoding="utf-8")
    raw = run_python(python, ["-c", IMPORT_PROBE, parent, package, json.dumps(modules)], seed=0, timeout=600)
    done = subprocess.CompletedProcess(raw.args, raw.returncode, raw.stdout.decode("utf-8", "replace"),
                                       raw.stderr.decode("utf-8", "replace"))
    version = python_version(python)
    try:
        report = json.loads(done.stdout.strip().splitlines()[-1])
    except (IndexError, ValueError):
        tail = (done.stderr.strip().splitlines() or ["?"])[-1]
        report = {"imported": 0, "failed": [{"module": m, "error": f"interpreter failed: {tail}"[:300], "where": "?"}
                                            for m in modules]}
    report["python"] = version
    return report
