#!/usr/bin/env python3
"""The verdict of a trial run (bantamkit_trial.sh): every failing test NAME against a list of expected ones.

    trial_verdict.py --expected FILE.toml --gates DIR [--regen-rc N]
    trial_verdict.py --record --expected FILE.toml --gates DIR
    trial_verdict.py --selftest

DIR holds `summary.txt` (one `<gate> pid=.. rc=N ..` line per gate) and `<gate>.log`. FILE says which gates there are and
their runner (`[gates]`, "node" = the conformance runner, "pytest") and lists the expected failures (`[[expected]]`: class,
owner, reason, gates, names; optional `needs`, a text that must appear in that failure's own text, so that the same name
failing for another reason is not expected: the case's indented lines (node); the `E ` lines of its section and the text
after ` - ` on its summary line (pytest)).

`[passed]` in FILE records, per gate, how many tests (pytest) or cases minus failures (node) passed. A gate with fewer
passed than that, or none, is BROKEN; more is a NOTE. A test that is now skipped is not passed; skips are counted and
shown (the node runner has none). Never write these numbers by hand: take them from the logs of a full trial run whose
verdict you have read, with

    python3 scripts/corpus/trial_verdict.py --record --expected scripts/corpus/bantamkit-expected.toml --gates DIR/gates

where DIR is that run's `bantamkit_trial.sh --scratch`. It refuses a gate that gave no verdict, and prints old -> new.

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
NODE_END = re.compile(r"^(?:PASS|FAIL): (\d+) cases, .*?(\d+) failures\s*$")
PY_END = re.compile(r"\b(?:passed|failed|errors?|skipped|no tests ran)\b.* in [\d.]+s")
PY_NAME = re.compile(r"^(FAILED|ERROR) ([^\[ ]+(?:\[.*?\](?= - |$))?)(?: - .*)?$")


PY_SECTION = re.compile(r"^_+ (.+?) _+$")
PY_RULE = re.compile(r"^=+ .* =+$")


class BadList(Exception):
    pass


def load(path, recording=False):
    with open(path, "rb") as f:
        spec = tomllib.load(f)
    gates = spec.get("gates", {})
    if not gates or any(kind not in ("node", "pytest") for kind in gates.values()):
        raise BadList("[gates] must map each gate to \"node\" or \"pytest\"")
    passed = spec.get("passed", {})
    if not recording and (set(passed) != set(gates) or any(type(n) is not int or n < 1 for n in passed.values())):
        raise BadList("[passed] must record a number above 0 for every gate of [gates]; refresh it with --record")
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
    return gates, passed, expected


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
            end = int(match[2])
    if end is None:
        return found, "no PASS/FAIL summary line"
    if end != len(found):
        return found, f"the summary says {end} failures, {len(found)} are named"
    return found, None


def pytest_sections(lines):
    """[(title, lines)] of the ERRORS and FAILURES sections."""
    sections, body = [], None
    for line in lines:
        if match := PY_SECTION.match(line):
            body = []
            sections.append((match[1], body))
        elif PY_RULE.match(line):
            body = None
        elif body is not None:
            body.append(line)
    return sections


def pytest_cause(sections, name, message):
    """The text of one failure: its summary message and the `E ` lines of its own section (never the quoted source)."""
    error = name.startswith("ERROR ")
    path, _, test = name.removeprefix("ERROR ").partition("::")
    if test:
        base, bracket, params = test.partition("[")
        title = base.replace("::", ".") + bracket + params
        titles = (f"ERROR at setup of {title}", f"ERROR at teardown of {title}") if error else (title,)
        bodies = [body for head, body in sections if head in titles]
        if len(bodies) > 1:  # the same test name in two files
            bodies = [body for body in bodies if any(os.path.basename(path) + ":" in line for line in body)]
    else:
        bodies = [body for head, body in sections
                  if head.startswith("ERROR collecting ") and path.endswith(head.removeprefix("ERROR collecting "))]
    return "\n".join([message] + [line for body in bodies for line in body if line == "E" or line.startswith("E ")])


def pytest_end(lines):
    return next((line for line in reversed(lines) if PY_END.search(line)), None)


def pytest_count(end, word):
    return int(m[1]) if (m := re.search(rf"(\d+) {word}\b", end)) else 0


def pytest_failures(lines):
    end = pytest_end(lines)
    start = max((i for i, line in enumerate(lines) if "short test summary info" in line), default=len(lines))
    sections = pytest_sections(lines[:start])
    found, errors, failed = [], 0, 0
    for line in lines[start:]:
        match = PY_NAME.match(line)
        if match:
            error = match[1] == "ERROR"
            errors, failed = errors + error, failed + (not error)
            name = ("ERROR " if error else "") + match[2]
            found.append((name, pytest_cause(sections, name, line[match.end(2):].removeprefix(" - "))))
    if end is None:
        return found, "no pytest summary line"
    want = (pytest_count(end, "failed"), pytest_count(end, "errors?"))
    if want != (failed, errors):
        return found, f"the summary says {want[0]} failed, {want[1]} errors; {failed} and {errors} are named"
    return found, None


def counts(kind, lines):
    """(passed, cases, skipped) from the gate's own summary line, or None; skipped is None where the runner has none."""
    if kind == "node":
        end = next((m for line in reversed(lines) if (m := NODE_END.match(line))), None)
        return None if end is None else (max(int(end[1]) - int(end[2]), 0), int(end[1]), None)
    end = pytest_end(lines)
    if end is None:
        return None
    words = ("passed", "failed", "errors?", "skipped", "xfailed", "xpassed")
    return pytest_count(end, "passed"), sum(pytest_count(end, w) for w in words), pytest_count(end, "skipped")


def read_gates(gates_dir):
    with open(os.path.join(gates_dir, "summary.txt"), encoding="utf-8", errors="replace") as f:
        return {m[1]: int(m[2]) for line in f if (m := re.match(r"(\S+) pid=\d+ rc=(\d+)\b", line))}


def read_log(gates_dir, gate):
    with open(os.path.join(gates_dir, f"{gate}.log"), encoding="utf-8", errors="replace") as f:
        return f.read().split("\n")


def record(expected_path, gates_dir, out=print):
    """Rewrite [passed] in the list from the logs of one run."""
    gates, old, _ = load(expected_path, recording=True)
    rcs = read_gates(gates_dir)
    new = {}
    for gate, kind in gates.items():
        if gate not in rcs or not os.path.isfile(os.path.join(gates_dir, f"{gate}.log")):
            raise BadList(f"{gate}: did not run; nothing recorded")
        lines = read_log(gates_dir, gate)
        found, why = (node_failures if kind == "node" else pytest_failures)(lines)
        got = counts(kind, lines)
        if why or rcs[gate] not in (0, 1) or (rcs[gate] == 1 and not found) or not got or not got[0]:
            raise BadList(f"{gate}: no verdict ({why or f'exit {rcs[gate]}, counts {got}'}); nothing recorded")
        new[gate] = got[0]
    with open(expected_path, encoding="utf-8") as f:
        text = f.read()
    table = "[passed]\n" + "".join(f"{gate} = {n}\n" for gate, n in new.items())
    text, done = re.subn(r"(?m)^\[passed\]\n(?:\w+ = \d+\n)*", table, text)
    if not done:
        at = text.find("[[expected]]")
        text = text[:at] + table + "\n" + text[at:] if at >= 0 else text + "\n" + table
    with open(expected_path, "w", encoding="utf-8") as f:
        f.write(text)
    for gate, n in new.items():
        out(f"{gate}: {old.get(gate, '-')} -> {n}" + ("  LOWER: explain why tests are gone" if n < old.get(gate, 0) else ""))
    return 0


def judge(expected_path, gates_dir, regen_rc=0, out=print):
    gates, recorded, expected = load(expected_path)
    rcs = read_gates(gates_dir)
    broken, unlisted, matched, seen, notes, totals = [], [], {}, set(), [], []
    if regen_rc:
        broken.append(f"regenerate: a command reported refusals or errors (exit {regen_rc}), so some files are not the compiler's")
    for gate in sorted(set(rcs) - set(gates)):
        broken.append(f"{gate}: ran but is not in [gates]")
    for gate, kind in gates.items():
        path = os.path.join(gates_dir, f"{gate}.log")
        if gate not in rcs or not os.path.isfile(path):
            broken.append(f"{gate}: did not run")
            continue
        lines = read_log(gates_dir, gate)
        found, why = (node_failures if kind == "node" else pytest_failures)(lines)
        if why:
            broken.append(f"{gate}: {why}")
        if rcs[gate] not in (0, 1) or (rcs[gate] == 1 and not found):
            broken.append(f"{gate}: exit {rcs[gate]} (timeout or crash), {len(found)} names")
        if got := counts(kind, lines):
            passed, cases, skipped = got
            want = recorded[gate]
            totals.append((gate, passed, want, "-" if skipped is None else skipped))
            line = f"{gate}: {passed} passed of {cases} cases, {want} passed recorded"
            if not cases or passed < want:
                broken.append(line)
            elif passed > want:
                notes.append(f"{line} (more: refresh with --record)")
        for name, detail in found:
            entry = expected.get((gate, name))
            if entry is None:
                unlisted.append(f"{gate}: {name}")
                continue
            seen.add((gate, name))
            if entry.get("needs", "") not in detail:
                unlisted.append(f"{gate}: {name}  (listed, but its failure does not say {entry['needs']!r})")
                continue
            row = matched.setdefault(entry["class"], [0, f"{entry['reason']} [owner: {entry['owner']}]"])
            row[0] += 1
    stale = [f"{gate}: {name}" for gate, name in expected if (gate, name) not in seen]
    out(f"{'gate':<10} {'passed':>7} {'recorded':>8} {'skipped':>7}")
    for gate, passed, want, skipped in totals:
        out(f"{gate:<10} {passed:>7} {want:>8} {skipped:>7}")
    out(f"{'class':<10} {'count':>5}  reason")
    for cls in sorted(matched):
        out(f"{cls:<10} {matched[cls][0]:>5}  {matched[cls][1]}")
    out(f"{'UNLISTED':<10} {len(unlisted):>5}  a failing name that is not on the list (red)")
    out(f"{'BROKEN':<10} {len(broken):>5}  a gate or the regeneration gave no verdict (red)")
    out(f"{'STALE':<10} {len(stale):>5}  a listed name that did not fail (take it off the list)")
    for title, rows in (("UNLISTED", unlisted), ("BROKEN", broken), ("STALE", stale), ("NOTE", notes)):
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
[passed]
n = 8
m = 9
p = 600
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
[[expected]]
class = "C"
owner = "o"
reason = "r"
gates = ["p"]
names = ["d/t.py::c"]
needs = "known cause"
"""

    def node(*names, detail="known cause", count=None, cases=9):
        body = "".join(f"\n  \u2716 {n}\n      {detail}\n" for n in names)
        total = len(names) if count is None else count
        return f"{body}\n{'FAIL' if total else 'PASS'}: {cases} cases, 0 structural, {total} failures\n"

    def py(*rows, passed=600, skipped=0, cause="known cause", source=""):
        failed = sum(r.startswith("FAILED") for r in rows)
        errors = len(rows) - failed
        parts = [f"{failed} failed"] * bool(failed) + [f"{passed} passed"] + [f"{skipped} skipped"] * bool(skipped)
        parts += [f"{errors} error"] * bool(errors)
        section = ["== FAILURES ==", "____ c ____", f"    {source}", f"E   {cause}", "", "d/t.py:1: Error"]
        return "\n".join([*section, "== short test summary info ==", *rows, f"{', '.join(parts)} in 1.00s", ""])

    listed_rows = ("FAILED t.py::a[x - y] - boom", "ERROR u.py - why", "FAILED d/t.py::c")
    good = {"n": (1, node("s/one")), "m": (0, node()), "p": (1, py(*listed_rows))}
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
        ("no test ran", {"p": (0, py(passed=0))}, 0, 1, "BROKEN p: 0 passed of 0 cases, 600 passed recorded"),
        ("a gate that did not run", {"m": None}, 0, 1, "BROKEN m: did not run"),
        ("a failed regeneration", {}, 1, 1, "BROKEN regenerate"),
        # J105-G1R2's eight attacks on the verdict (verdict_attack.txt), then a node gate with 0 cases
        ("attack 1: the run as it is", {"p": (1, py(*listed_rows, "FAILED t.py::new[MsgPropSet--]"))}, 0, 1,
         "UNLISTED p: t.py::new[MsgPropSet--]"),
        ("attack 2: that failure repaired", {"p": (1, py(*listed_rows, passed=601))}, 0, 0, "NOTE p: 601 passed of 604"),
        ("attack 3: a new pytest failure", {"p": (1, py(*listed_rows, "FAILED t.py::test_x[a - b] - q"))}, 0, 1,
         "UNLISTED p: t.py::test_x[a - b]"),
        ("attack 4: a new node failure", {"m": (1, node("s/new"))}, 0, 1, "UNLISTED m: s/new"),
        ("attack 5: a listed name, a crash as new cause",  # the old text is still elsewhere in the log
         {"p": (1, py(*listed_rows, cause="panicked", source="'known cause'"))}, 0, 1, "UNLISTED p: d/t.py::c  (listed"),
        ("attack 6: all passing tests but one gone", {"p": (1, py(*listed_rows, passed=1))}, 0, 1,
         "BROKEN p: 1 passed of 4 cases, 600 passed recorded"),
        ("attack 7: no node case ran", {"m": (0, node(cases=0))}, 0, 1, "BROKEN m: 0 passed of 0 cases, 9 passed recorded"),
        ("attack 8: 500 tests now skipped", {"p": (1, py(*listed_rows, passed=100, skipped=500))}, 0, 1,
         "BROKEN p: 100 passed of 603 cases, 600 passed recorded"),
        ("a node gate with 0 cases", {"n": (0, node(cases=0))}, 0, 1, "BROKEN n: 0 passed of 0 cases, 8 passed recorded"),
        ("a node gate that lost a case", {"m": (0, node(cases=8))}, 0, 1, "BROKEN m: 8 passed of 8 cases, 9 passed recorded"),
        ("skips are shown", {"p": (1, py(*listed_rows, skipped=7))}, 0, 0, "p              600      600       7"),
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
        # --record writes the numbers of the first case's logs over wrong ones, and refuses a run with no verdict
        with open(path, "w", encoding="utf-8") as f:
            f.write(listed.replace("p = 600", "p = 5"))
        record(path, os.path.join(top, "0"), lambda line: None)
        if load(path)[1] != {"n": 8, "m": 9, "p": 600}:
            bad.append(f"--record: wrote {load(path)[1]}")
        try:
            record(path, os.path.join(top, str([c[0] for c in cases].index("a timeout"))), lambda line: None)
            bad.append("--record: took the numbers of a run with a timeout")
        except BadList:
            pass
    for row in bad:
        print(row)
    print(f"trial verdict selftest {'FAILED' if bad else 'OK'}: {len(cases)} cases")
    return int(bool(bad))


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--expected")
    parser.add_argument("--gates")
    parser.add_argument("--regen-rc", type=int, default=0)
    parser.add_argument("--record", action="store_true", help="rewrite [passed] in --expected from the logs in --gates")
    parser.add_argument("--selftest", action="store_true")
    args = parser.parse_args()
    if args.selftest:
        return selftest()
    if not args.expected or not args.gates:
        parser.error("need --expected and --gates (or --selftest)")
    try:
        sys.stdout.reconfigure(errors="backslashreplace")
        if args.record:
            return record(args.expected, args.gates)
        return judge(args.expected, args.gates, args.regen_rc)
    except (BadList, OSError, tomllib.TOMLDecodeError) as e:
        print(f"trial_verdict.py: {e}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
