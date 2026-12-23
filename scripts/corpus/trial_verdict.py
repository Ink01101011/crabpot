#!/usr/bin/env python3
"""The verdict of a trial run (bantamkit_trial.sh): every failing test NAME against a list of expected ones.

    trial_verdict.py --expected FILE.toml --gates DIR [--regen-rc N]
    trial_verdict.py --selftest

DIR holds `summary.txt` (one `<gate> pid=.. rc=N ..` line per gate) and `<gate>.log`. FILE says which gates there are and
their runner (`[gates]`, "node" = the conformance runner, "pytest") and lists the expected failures (`[[expected]]`: class,
owner, reason, gates, names; optional `needs`, a text that must appear in the failing case's own lines (node) or in the
log (pytest), so that the same name failing for another reason is not expected).

A name is matched exactly and per gate: no prefixes, no wildcards. A pytest collection or setup error is named `ERROR <id>`.
Exit 0 only when every failing name is expected and every gate is readable: it ran to its own summary line, with exit
0 or 1, and the names found add up to that line's counts. An expected name that did not fail is printed as STALE (it does
not turn the verdict red). Exit 1 red, 2 a bad list or directory.
"""
import argparse
import os
import re
import sys
import tempfile
import tomllib

FIELDS = {"class", "owner", "reason", "gates", "names", "needs"}
NODE_END = re.compile(r"^(?:PASS|FAIL): \d+ cases, .*?(\d+) failures\s*$")
PY_END = re.compile(r"\b(?:passed|failed|errors?|skipped|no tests ran)\b.* in [\d.]+s")
PY_NAME = re.compile(r"^(FAILED|ERROR) ([^\[ ]+(?:\[.*?\](?= - |$))?)(?: - .*)?$")


class BadList(Exception):
    pass


def load(path):
    with open(path, "rb") as f:
        spec = tomllib.load(f)
    gates = spec.get("gates", {})
    if not gates or any(kind not in ("node", "pytest") for kind in gates.values()):
        raise BadList("[gates] must map each gate to \"node\" or \"pytest\"")
    expected = {}
    for entry in spec.get("expected", []):
        if set(entry) - FIELDS or (FIELDS - {"needs"}) - set(entry) or not entry["names"] or not entry["gates"]:
            raise BadList(f"an [[expected]] entry needs exactly {sorted(FIELDS)} (needs is optional): {sorted(entry)}")
        for gate in entry["gates"]:
            if gate not in gates:
                raise BadList(f"unknown gate {gate!r}")
            for name in entry["names"]:
                if (gate, name) in expected:
                    raise BadList(f"listed twice: {gate} {name}")
                expected[gate, name] = entry
    return gates, expected


def node_failures(lines):
    """[(name, the case's own lines)], and why the log is not a verdict (or None)."""
    found, end = [], None
    for i, line in enumerate(lines):
        if line.startswith("  \u2716 "):
            block = []
            for more in lines[i + 1:]:
                if not more.startswith("      "):
                    break
                block.append(more)
            found.append((line[4:], "\n".join(block)))
        match = NODE_END.match(line)
        if match:
            end = int(match[1])
    if end is None:
        return found, "no PASS/FAIL summary line"
    if end != len(found):
        return found, f"the summary says {end} failures, {len(found)} are named"
    return found, None


def pytest_failures(lines):
    end = next((line for line in reversed(lines) if PY_END.search(line)), None)
    start = max((i for i, line in enumerate(lines) if "short test summary info" in line), default=len(lines))
    log = "\n".join(lines)
    found, errors, failed = [], 0, 0
    for line in lines[start:]:
        match = PY_NAME.match(line)
        if match:
            error = match[1] == "ERROR"
            errors, failed = errors + error, failed + (not error)
            found.append((("ERROR " if error else "") + match[2], log))
    if end is None:
        return found, "no pytest summary line"
    count = lambda word: int(m[1]) if (m := re.search(rf"(\d+) {word}\b", end)) else 0
    want = (count("failed"), count("errors?"))
    if want != (failed, errors):
        return found, f"the summary says {want[0]} failed, {want[1]} errors; {failed} and {errors} are named"
    if not count("passed") and not failed:
        return found, "no test ran"
    return found, None


def judge(expected_path, gates_dir, regen_rc=0, out=print):
    gates, expected = load(expected_path)
    with open(os.path.join(gates_dir, "summary.txt"), encoding="utf-8", errors="replace") as f:
        rcs = {m[1]: int(m[2]) for line in f if (m := re.match(r"(\S+) pid=\d+ rc=(\d+)\b", line))}
    broken, unlisted, matched, seen = [], [], {}, set()
    if regen_rc:
        broken.append(f"regenerate: a command reported refusals or errors (exit {regen_rc}), so some files are not the compiler's")
    for gate in sorted(set(rcs) - set(gates)):
        broken.append(f"{gate}: ran but is not in [gates]")
    for gate, kind in gates.items():
        path = os.path.join(gates_dir, f"{gate}.log")
        if gate not in rcs or not os.path.isfile(path):
            broken.append(f"{gate}: did not run")
            continue
        with open(path, encoding="utf-8", errors="replace") as f:
            lines = f.read().split("\n")
        found, why = (node_failures if kind == "node" else pytest_failures)(lines)
        if why:
            broken.append(f"{gate}: {why}")
        if rcs[gate] not in (0, 1) or (rcs[gate] == 1 and not found):
            broken.append(f"{gate}: exit {rcs[gate]} (timeout or crash), {len(found)} names")
        for name, detail in found:
            entry = expected.get((gate, name))
            if entry is None or entry.get("needs", "") not in detail:
                unlisted.append(f"{gate}: {name}")
                continue
            seen.add((gate, name))
            row = matched.setdefault(entry["class"], [0, f"{entry['reason']} [owner: {entry['owner']}]"])
            row[0] += 1
    stale = [f"{gate}: {name}" for gate, name in expected if (gate, name) not in seen]
    out(f"{'class':<10} {'count':>5}  reason")
    for cls in sorted(matched):
        out(f"{cls:<10} {matched[cls][0]:>5}  {matched[cls][1]}")
    out(f"{'UNLISTED':<10} {len(unlisted):>5}  a failing name that is not on the list (red)")
    out(f"{'BROKEN':<10} {len(broken):>5}  a gate or the regeneration gave no verdict (red)")
    out(f"{'STALE':<10} {len(stale):>5}  a listed name that did not fail (take it off the list)")
    for title, rows in (("UNLISTED", unlisted), ("BROKEN", broken), ("STALE", stale)):
        for row in rows:
            out(f"{title} {row}")
    red = bool(unlisted or broken)
    out("VERDICT: RED" if red else "VERDICT: GREEN")
    return int(red)


def selftest():
    listed = """[gates]
n = "node"
m = "node"
p = "pytest"
[[expected]]
class = "A"
owner = "o"
reason = "r"
gates = ["n"]
names = ["s/one"]
needs = "known cause"
[[expected]]
class = "B"
owner = "o"
reason = "r"
gates = ["p"]
names = ["t.py::a[x - y]", "ERROR u.py"]
"""

    def node(*names, detail="known cause", count=None):
        body = "".join(f"\n  \u2716 {n}\n      {detail}\n" for n in names)
        total = len(names) if count is None else count
        return f"{body}\n{'FAIL' if total else 'PASS'}: 9 cases, 0 structural, {total} failures\n"

    def py(*rows, passed=3):
        failed = sum(r.startswith("FAILED") for r in rows)
        errors = len(rows) - failed
        parts = [f"{failed} failed"] * bool(failed) + [f"{passed} passed"] + [f"{errors} error"] * bool(errors)
        return "\n".join(["== short test summary info ==", *rows, f"{', '.join(parts)} in 1.00s", ""])

    good = {"n": (1, node("s/one")), "m": (0, node()), "p": (1, py("FAILED t.py::a[x - y] - boom", "ERROR u.py - why"))}
    cases = [
        ("expected only", {}, 0, 0, "STALE          0"),
        ("an unlisted name", {"n": (1, node("s/one", "s/two"))}, 0, 1, "UNLISTED n: s/two"),
        ("an unlisted pytest name", {"p": (1, py("FAILED t.py::b - boom"))}, 0, 1, "UNLISTED p: t.py::b"),
        ("a listed name in another gate", {"m": (1, node("s/one"))}, 0, 1, "UNLISTED m: s/one"),
        ("a listed name, another cause", {"n": (1, node("s/one", detail="other"))}, 0, 1, "UNLISTED n: s/one"),
        ("a listed failure turned error", {"p": (1, py("ERROR t.py::a[x - y] - boom"))}, 0, 1, "UNLISTED p: ERROR t.py::a[x - y]"),
        ("a stale entry", {"n": (0, node())}, 0, 0, "STALE n: s/one"),
        ("a timeout", {"m": (124, node())}, 0, 1, "BROKEN m: exit 124"),
        ("exit 1 without a name", {"m": (1, node())}, 0, 1, "BROKEN m: exit 1"),
        ("a cut log", {"m": (1, "  \u2716 s/one\n")}, 0, 1, "BROKEN m: no PASS/FAIL"),
        ("a count that does not add up", {"n": (1, node("s/one", count=2))}, 0, 1, "BROKEN n: the summary says 2"),
        ("no test ran", {"p": (0, py(passed=0))}, 0, 1, "BROKEN p: no test ran"),
        ("a gate that did not run", {"m": None}, 0, 1, "BROKEN m: did not run"),
        ("a failed regeneration", {}, 1, 1, "BROKEN regenerate"),
    ]
    bad = []
    with tempfile.TemporaryDirectory() as top:
        path = os.path.join(top, "expected.toml")
        with open(path, "w", encoding="utf-8") as f:
            f.write(listed)
        for number, (title, change, regen, want, text) in enumerate(cases):
            gates_dir = os.path.join(top, str(number))
            os.mkdir(gates_dir)
            summary = []
            for gate, value in {**good, **change}.items():
                if value is None:
                    continue
                summary.append(f"{gate} pid=1 rc={value[0]} secs=1 :: x")
                with open(os.path.join(gates_dir, f"{gate}.log"), "w", encoding="utf-8") as f:
                    f.write(value[1])
            with open(os.path.join(gates_dir, "summary.txt"), "w", encoding="utf-8") as f:
                f.write("\n".join(summary) + "\n")
            said = []
            got = judge(path, gates_dir, regen, said.append)
            if got != want or text not in "\n".join(said):
                bad.append(f"{title}: exit {got} (want {want}), looked for {text!r} in:\n" + "\n".join(said))
    for row in bad:
        print(row)
    print(f"trial verdict selftest {'FAILED' if bad else 'OK'}: {len(cases)} cases")
    return int(bool(bad))


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--expected")
    parser.add_argument("--gates")
    parser.add_argument("--regen-rc", type=int, default=0)
    parser.add_argument("--selftest", action="store_true")
    args = parser.parse_args()
    if args.selftest:
        return selftest()
    if not args.expected or not args.gates:
        parser.error("need --expected and --gates (or --selftest)")
    try:
        sys.stdout.reconfigure(errors="backslashreplace")
        return judge(args.expected, args.gates, args.regen_rc)
    except (BadList, OSError, tomllib.TOMLDecodeError) as e:
        print(f"trial_verdict.py: {e}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
