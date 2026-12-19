# DR (#48): runs a corpus (the cases of tests/fixtures/dr/pin.mjs) against the runtime and prints one
# JSON line per case, in the shape pin.mjs prints for Node:
#   python -I exec_cases.py <runtime dir> <cases.json>
# Beside Node's shapes it prints {"refused": true} for a case the runtime refuses (a
# `TypeError("crabpot: ...")`), and "message": null when the SyntaxError's message is refused (a
# reason outside table M).
import json
import sys

sys.path.insert(0, sys.argv[1])
import _crabpot_runtime as rt  # noqa: E402

REFUSED = {"refused": True}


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


def run(case):
    op = case.get("op", "exec")
    try:
        flags = rt._js_regexp_flags(case.get("f", ""))
        rt._js_regexp_parse(case["p"], flags)
        if op == "new":
            return {"flags": flags}
        raise SystemExit("exec_cases: op " + op + " needs the engine, which a later task adds")
    except rt._JsRegExpSyntaxError as error:
        return syntax_error(error)
    except TypeError as error:
        if refusal(error):
            return REFUSED
        raise


def main():
    with open(sys.argv[2], encoding="utf-8") as handle:
        cases = json.load(handle)
    out = [rt._js_json_stringify(run(case)) for case in cases]
    sys.stdout.buffer.write(("\n".join(out) + "\n").encode("utf-8", "surrogatepass"))


main()
