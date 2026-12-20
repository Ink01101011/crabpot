# DR-T11 (#48): runs a corpus of operation sequences (the cases of tests/fixtures/dr/pin_ops.mjs)
# against the runtime and prints one JSON line per op, in the shape pin_ops.mjs prints for Node:
#   python -I ops_cases.py <runtime dir> <cases.json> [engine]
# With `engine` every pattern runs on the ECMAScript engine (`force_engine`). A refusal (a
# `TypeError("crabpot: ...")`, at the `lastIndex` write or in an op) prints {"refused": true}, and so
# does every later op of the case (the object's state is no longer Node's).
import json
import math
import sys

sys.path.insert(0, sys.argv[1])
import _crabpot_runtime as rt  # noqa: E402

REFUSED = {"refused": True}
FORCE_ENGINE = len(sys.argv) > 3 and sys.argv[3] == "engine"


def refusal(error):
    return isinstance(error, TypeError) and str(error).startswith("crabpot:")


def num(x):
    if isinstance(x, bool) or not isinstance(x, (int, float)):
        return x
    if isinstance(x, float):
        if x == 0 and math.copysign(1, x) < 0:
            return "-0"
        if x != x:
            return "NaN"
        if x == math.inf:
            return "Infinity"
        if x == -math.inf:
            return "-Infinity"
        if x == int(x):
            return int(x)
    return x


def value(text):
    if isinstance(text, (int, float)):
        return text
    table = {
        "-0": -0.0,
        "NaN": math.nan,
        "Infinity": math.inf,
        "-Infinity": -math.inf,
        "undefined": rt._JS_UNDEFINED,
        "null": None,
        "true": True,
    }
    return table[text] if text in table else text[1:]


def undefined_to_none(item):
    return None if item is rt._JS_UNDEFINED else item


def plain(group_object):
    if group_object is rt._JS_UNDEFINED:
        return None
    return {key: undefined_to_none(rt._js_get(group_object, key)) for key in rt._js_object_keys(group_object)}


def array(m):
    if m is None:
        return None
    pairs = rt._js_get(m, "indices")
    return {
        "m": [undefined_to_none(item) for item in m],
        "index": m.index,
        "groups": plain(m.groups),
        "indices": None if pairs is rt._JS_UNDEFINED else [undefined_to_none(item) for item in pairs],
    }


def op(r, name, s, arg):
    if name == "exec":
        return {"v": array(rt._js_m_exec(r, s))}
    if name == "test":
        return {"v": rt._js_m_test(r, s)}
    if name == "match":
        m = rt._js_m_match(s, r)
        if m is not None and "g" not in r.program.flags:
            return {"v": array(m)}
        return {"v": m}
    if name == "matchAll":
        return {"v": [array(m) for m in rt._js_m_matchAll(s, r)]}
    if name == "replace":
        return {"v": rt._js_m_replace(s, r, arg)}
    if name == "replaceAll":
        return {"v": rt._js_m_replaceAll(s, r, arg)}
    if name == "split":
        return {"v": rt._js_m_split(s, r)}
    if name == "search":
        return {"v": rt._js_m_search(s, r)}
    if name == "props":
        keys = ["source", "flags", "global", "ignoreCase", "multiline", "dotAll", "unicode", "unicodeSets", "sticky", "hasIndices"]
        out = [rt._js_get(r, key) for key in keys]
        out += [rt._js_str(r), rt._js_typeof(r), rt._js_json_stringify(r)]
        return {"v": out}
    raise ValueError(name)


def run(case):
    ops = case["ops"]
    try:
        flags = rt._js_regexp_flags(case.get("f", ""))
        if FORCE_ENGINE:
            r = rt._JsRegExp(rt._js_regexp_program(case["p"], flags, True))
        else:
            r = rt._js_regexp_new(case["p"], case.get("f", ""))
    except rt._JsRegExpSyntaxError as error:
        try:
            message = error.message
        except TypeError as inner:
            if not refusal(inner):
                raise
            message = None
        return [{"error": "SyntaxError", "message": message}] * len(ops)
    except TypeError as error:
        if refusal(error):
            return [REFUSED] * len(ops)
        raise
    s = case.get("s", "")
    out = []
    dead = False
    if "li" in case:
        try:
            rt._js_put(r, "lastIndex", value(case["li"]))
        except TypeError as error:
            if not refusal(error):
                raise
            dead = True
    for name in ops:
        if dead:
            out.append(REFUSED)
            continue
        try:
            line = op(r, name, s, case.get("arg", "#"))
        except (rt._JsTypeError, rt._JsRangeError) as error:
            line = {"error": "TypeError" if isinstance(error, rt._JsTypeError) else "RangeError", "message": str(error)}
        except TypeError as error:
            if not refusal(error):
                raise
            dead = True
            out.append(REFUSED)
            continue
        line["li"] = num(r.last_index)
        out.append(line)
    return out


def main():
    with open(sys.argv[2], encoding="utf-8") as handle:
        cases = json.load(handle)
    lines = [rt._js_json_stringify(line) for case in cases for line in run(case)]
    sys.stdout.buffer.write(("\n".join(lines) + "\n").encode("utf-8", "surrogatepass"))


main()
