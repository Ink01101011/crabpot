# DR (#48): runs a corpus (the cases of tests/fixtures/dr/pin.mjs) against the runtime and prints one
# JSON line per case, in the shape pin.mjs prints for Node:
#   python -I exec_cases.py <runtime dir> <cases.json> [engine] [--memo <mode>] [--scope] [--cpu <seconds>]
# With `engine` every case runs on the ECMAScript engine (`force_engine`), whatever the fast path says.
# `--memo <mode>` sets `_JS_RE_MEMO_MODE` (DR19: 0 off, 1 auto, 2 always) before any pattern compiles;
# `--scope` prints, in place of the answers, one line per case: 1 when the pattern is in memoization
# scope on the engine, 0 when it is not, - when it does not compile. `--cpu <seconds>` ends the run, as a
# failure, once it has used that much CPU time (not wall-clock time: a loaded machine changes nothing).
# Beside Node's shapes it prints {"refused": true} for a case the runtime refuses (a
# `TypeError("crabpot: ...")`), and "message": null when the SyntaxError's message is refused (a
# reason outside table M).
import json
import sys

ARGS = sys.argv[:]
MEMO = None
if "--memo" in ARGS:
    at = ARGS.index("--memo")
    MEMO = int(ARGS[at + 1])
    del ARGS[at : at + 2]
SCOPE = "--scope" in ARGS
if SCOPE:
    ARGS.remove("--scope")

if "--cpu" in ARGS:
    at = ARGS.index("--cpu")
    CPU = int(ARGS[at + 1])
    del ARGS[at : at + 2]
    try:
        import resource
        import signal
    except ImportError:
        pass  # no CPU limit on Windows
    else:

        def over(_signal, _frame):
            sys.exit(f"over {CPU} s of CPU time")

        signal.signal(signal.SIGXCPU, over)
        resource.setrlimit(resource.RLIMIT_CPU, (CPU, resource.getrlimit(resource.RLIMIT_CPU)[1]))

sys.path.insert(0, ARGS[1])
import _crabpot_runtime as rt  # noqa: E402

if MEMO is not None:
    rt._JS_RE_MEMO_MODE[0] = MEMO

REFUSED = {"refused": True}
FORCE_ENGINE = len(ARGS) > 3 and ARGS[3] == "engine"


def refusal(error):
    return isinstance(error, TypeError) and str(error).startswith("crabpot:")


def syntax_error(error):
    try:
        message = error.message
    except TypeError as inner:
        if not refusal(inner):
            raise
        message = None
    return {"error": "SyntaxError", "message": message}


def undefined_to_none(value):
    return None if value is rt._JS_UNDEFINED else value


def answer(r, op, subject):
    """One `exec` or `test` line, in the shape pin.mjs prints."""
    if op == "test":
        found = rt._js_m_test(r, subject)
        return {"t": found, "li": r.last_index}
    m = rt._js_m_exec(r, subject)
    if m is None:
        return {"m": None, "li": r.last_index}
    groups = m.groups
    if groups is rt._JS_UNDEFINED:
        groups = None
    else:
        # read the way compiled code reads an object: its keys, then each value
        groups = {key: undefined_to_none(rt._js_get(groups, key)) for key in rt._js_object_keys(groups)}
    pairs = rt._js_get(m, "indices")
    out = {
        "m": [undefined_to_none(item) for item in m],
        "index": m.index,
        "groups": groups,
        "indices": None if pairs is rt._JS_UNDEFINED else [undefined_to_none(item) for item in pairs],
    }
    if pairs is not rt._JS_UNDEFINED:
        # `indices.groups`, read the way compiled code reads it
        pair_groups = rt._js_get(pairs, "groups")
        if pair_groups is rt._JS_UNDEFINED:
            out["ig"] = None
        else:
            out["ig"] = {
                key: undefined_to_none(rt._js_get(pair_groups, key))
                for key in rt._js_object_keys(pair_groups)
            }
    out["li"] = r.last_index
    return out


def subject_of(case):
    """`s`, or `rep` = [unit, count, tail]: the unit repeated `count` times, then the tail."""
    if "rep" in case:
        unit, count, tail = case["rep"]
        return unit * count + tail
    return case.get("s", "")


def run(case):
    """The lines of one case: one, or one per subject of a `seq` case."""
    op = case.get("op", "exec")
    count = len(case["seq"]) if "seq" in case else 1
    try:
        if op == "new":
            flags = rt._js_regexp_flags(case.get("f", ""))
            rt._js_regexp_parse(case["p"], flags)
            return [{"flags": flags}]
        if FORCE_ENGINE:
            flags = rt._js_regexp_flags(case.get("f", ""))
            r = rt._JsRegExp(rt._js_regexp_program(case["p"], flags, True))
        else:
            r = rt._js_regexp_new(case["p"], case.get("f", ""))
        if case.get("li") is not None:
            r.last_index = case["li"]
        subjects = case["seq"] if "seq" in case else [subject_of(case)]
        return [answer(r, op, subject) for subject in subjects]
    except rt._JsRegExpSyntaxError as error:
        return [syntax_error(error)] * count
    except TypeError as error:
        if refusal(error):
            return [REFUSED] * count
        raise


def scope(case):
    """DR19: whether the case's pattern is in memoization scope on the engine."""
    try:
        flags = rt._js_regexp_flags(case.get("f", ""))
        r = rt._JsRegExp(rt._js_regexp_program(case["p"], flags, True))
    except rt._JsRegExpSyntaxError:
        return "-"
    except TypeError as error:
        if refusal(error):
            return "-"
        raise
    return "1" if rt._js_regexp_memo(r) == "on" else "0"


def main():
    with open(ARGS[2], encoding="utf-8") as handle:
        cases = json.load(handle)
    if SCOPE:
        sys.stdout.write("\n".join(scope(case) for case in cases) + "\n")
        return
    out = [rt._js_json_stringify(line) for case in cases for line in run(case)]
    sys.stdout.buffer.write(("\n".join(out) + "\n").encode("utf-8", "surrogatepass"))


main()
