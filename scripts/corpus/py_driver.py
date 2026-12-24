"""Python side of the corpus differential harness (scripts/corpus/diff.py).

    python3 -I py_driver.py <plan.json>

plan.json: {"parent": dir holding the compiled package, "package": its name, "cases": [{"key", "module", "call",
"py_call", "args", "new", "program"}]}. For each case this prints `<key>\\t<canonical text>` (to the
file `"answers"` of the plan, if it has one), the same grammar as node_driver.mjs. Python builds are expected to differ from JS only where the compiled code is wrong, so the printer
knows only the shapes JS can print and marks anything else `<unknown:Type>`, which never equals Node's text.
"""

import decimal
import importlib
import json
import os
import math
import re
import sys

plan = json.load(open(sys.argv[1], encoding="utf-8"))
# J105-LM2b: `crabpot dict verify` reads the answers from a file, for a case may write to stdout itself.
answers = open(plan["answers"], "w", encoding="utf-8", newline="", buffering=1) if "answers" in plan else sys.stdout
sys.path.insert(0, plan["parent"])
try:
    runtime = importlib.import_module(plan["package"] + "._crabpot_runtime")
except ImportError:  # J105-HP1: package mode (CRABPOT_RUNTIME_PACKAGE), the installed crabpot_runtime
    runtime = importlib.import_module("crabpot_runtime")
UNDEFINED = runtime._JS_UNDEFINED
HOLEY = runtime._JS_HOLEY_CLASS


def escape(s):
    out = ['"']
    data = s.encode("utf-16-le", "surrogatepass")
    for i in range(0, len(data), 2):
        c = data[i] | (data[i + 1] << 8)
        if c == 0x22:
            out.append('\\"')
        elif c == 0x5C:
            out.append("\\\\")
        elif c == 0x0A:
            out.append("\\n")
        elif c == 0x0D:
            out.append("\\r")
        elif c == 0x09:
            out.append("\\t")
        elif c < 0x20 or c > 0x7E:
            out.append("\\u%04x" % c)
        else:
            out.append(chr(c))
    out.append('"')
    return "".join(out)


def num(x):
    """`Number#toString` of a Python int or float (shortest round-trip digits, JS exponent rules).

    JS has one number type, Python two, and a caller can see the difference (`str(1.0)`, `list[1.0]`). So the text tells them
    apart: an int prints exactly (no rounding through float above 2**53: Node's `2**53+1` is `9007199254740992`, an exact
    Python 9007199254740993 therefore MISMATCHES it), and an integral float within +-2**53 prints as `float:<repr>`
    (`float:1.0`), which can never equal Node's `1` (crabpot returns an int there; a float is a leak). A float beyond 2**53 is
    an integral double in JS too and prints as JS prints it (`1.5e+21`). -0, NaN and the infinities print as JS prints them."""
    if isinstance(x, int):
        return str(x)
    if x != x:
        return "NaN"
    if x in (math.inf, -math.inf):
        return "Infinity" if x > 0 else "-Infinity"
    if x == 0 and math.copysign(1.0, x) < 0:
        return "-0"
    if x == math.floor(x) and abs(x) <= 2**53:
        return "float:" + repr(x)
    t = decimal.Decimal(repr(abs(x))).as_tuple()
    digits = "".join(map(str, t.digits)).rstrip("0") or "0"
    n = len(t.digits) + t.exponent
    k = len(digits)
    if k <= n <= 21:
        body = digits + "0" * (n - k)
    elif 0 < n <= 21:
        body = digits[:n] + "." + digits[n:]
    elif -6 < n <= 0:
        body = "0." + "0" * (-n) + digits
    else:
        e = n - 1
        body = digits[0] + ("." + digits[1:] if k > 1 else "") + "e" + ("+" if e >= 0 else "-") + str(abs(e))
    return ("-" if x < 0 else "") + body


# J105-NG1: the runtime's host objects, each printed as one opaque value (node_driver.mjs prints Node's the same way).
HOST_OBJECTS = {
    "_JsNodeProcess": "<process>",
    "_JsNodeEnv": "<process.env>",
    "_JsNodeNavigator": "<navigator>",
    "_JsNodeConsole": "<console>",
}


def proto_tag(v):
    """J105-PM1: node_driver.mjs's tag of an object: `NullProto` with no prototype, nothing with
    `Object.prototype`, else its constructor's name read along the chain (`Object` without one)."""
    proto = v._js_proto
    if proto is None:
        return "NullProto"
    if proto is runtime._JS_OBJECT_PROTOTYPE:
        return ""
    found = runtime._js_ob_chain_find(proto, "constructor")
    name = None if found is None or found[1].accessor else runtime._js_get(found[1].value, "name")
    return name if isinstance(name, str) and name else "Object"


def canon(v, seen=()):
    if v is UNDEFINED:
        return "undefined"
    if v is None:
        return "null"
    if isinstance(v, bool):
        return "true" if v else "false"
    if isinstance(v, (int, float)):
        return num(v)
    if isinstance(v, str):
        return escape(v)
    if v is runtime._JS_GLOBAL_THIS:  # J105-VR2: the global object, one opaque value in the subset
        return "<globalThis>"
    host = HOST_OBJECTS.get(type(v).__name__)  # J105-NG1: the host objects, as node_driver.mjs prints them
    if host is not None:
        return host
    if isinstance(v, runtime._JsTimeBase):  # J105-DT1: a Date, as node_driver.mjs prints it
        t = v._js_time()
        return "Date(" + ("Invalid" if t != t else runtime._js_date_to_iso(t)) + ")"
    if isinstance(v, runtime._JsViewBase):  # J105-VR3: binary data, as node_driver.mjs prints it
        kind = v._js_kind
        if kind in ("ArrayBuffer", "Crypto", "URL", "URLSearchParams"):  # no own keys: `<constructor name>{}` (J105-NG2: URL)
            return kind + "{}"
        if kind == "Function":  # J105-NG2: `URL` / `URLSearchParams` read as a value
            return "<function>"
        if kind == "DataView":  # `Array.from` of a DataView is empty
            return "DataView[]"
        return kind + "[" + ",".join(canon(x) for x in v) + "]"
    # J105-FM4: a class (a compiled one, a builtin Error read as a value) is a function too.
    if callable(v) and not isinstance(v, (BaseException, dict, list)) and (isinstance(v, type) or not hasattr(v, "_js_name")):
        return "<function>"
    if id(v) in seen:
        return "<cycle>"
    seen = seen + (id(v),)
    if type(v) is getattr(runtime, "_JsSymbol", None):  # J105-CM1: a symbol prints as Node's driver prints one
        return "<symbol>"
    if type(v) is getattr(runtime, "_JsRegExp", None):  # J105-PMX: `RegExp("/src/flags")`, as node_driver.mjs prints one
        return f"RegExp({escape(runtime._js_str(v))})"
    if isinstance(v, runtime._JsBigInt):  # J105-DX3a: a BigInt prints as Node prints it (`12n`)
        return f"{v.value}n"
    if isinstance(v, runtime._JsMap):  # J105-DX3a: `Map[[k,v],...]` in insertion order
        return "Map[" + ",".join(f"[{canon(k, seen)},{canon(x, seen)}]" for k, x in v) + "]"
    if isinstance(v, runtime._JsSet):  # J105-DX3a: `Set[v,...]` in insertion order
        return "Set[" + ",".join(canon(x, seen) for x in v) + "]"
    # J105-NG1: no own keys, as Node's driver prints one. J105-LM2c: and a WeakRef.
    if type(v) in (runtime._JsWeakSet, runtime._JsWeakMap, runtime._JsWeakRef):
        return type(v).__name__.removeprefix("_Js") + "{}"
    if isinstance(v, runtime._JsLiveIter):  # J105-DX3b: `m.keys()` and `matchAll` print as Node's iterator does
        return "Iterator{}"
    if isinstance(v, runtime._JsPrototype):  # J105-DX3b: a prototype stand-in prints as Node prints that prototype
        return {"Object.prototype": "NullProto{}", "Array.prototype": "[]"}.get(v.name, "{}")
    if isinstance(v, BaseException):
        name = getattr(v, "name", type(v).__name__)
        message = getattr(v, "message", str(v))
        return f"Error({escape(str(name))},{escape(str(message))})"
    if isinstance(v, (list, tuple)):
        parts = []
        holes = getattr(v, "_js_hole_at", None) if type(v) is HOLEY else None
        for i, x in enumerate(v):
            parts.append("<hole>" if holes is not None and i < len(holes) and holes[i] == 1 else canon(x, seen))
        return "[" + ",".join(parts) + "]"
    if type(v).__name__ == "_JsObWrapper":  # J105-RF2: `Object(primitive)` prints as node_driver.mjs prints a wrapper
        value = v._js_value
        return v._js_wrapper_tag() + "{" + ",".join(f"{escape(str(i))}:{escape(runtime._js_get(value, i))}" for i in range(runtime._js_len(value) if isinstance(value, str) else 0)) + "}"
    if type(v) is getattr(runtime, "_JsObj", None):  # J105-RF1: a promoted object prints its enumerable own keys, as Node's `Object.keys`
        return proto_tag(v) + "{" + ",".join(f"{escape(k)}:{canon(runtime._js_get(v, k), seen)}" for k in runtime._js_own_property_names(v)) + "}"
    if isinstance(v, dict):
        if type(v) is getattr(runtime, "_JsNullProto", None):  # J105-PM1: no prototype, as node_driver.mjs tags it
            return "NullProto{" + ",".join(f"{escape(k)}:{canon(x, seen)}" for k, x in v.items()) + "}"
        if type(v) is not dict:
            return f"<unknown:{type(v).__name__}>"
        # J105-DX3b: read in OrdinaryOwnPropertyKeys order (array indices ascending first), as every observer
        # of the runtime's dicts does (`Object.keys`, JSON): the dict itself keeps insertion order.
        named = {k if isinstance(k, str) else str(k): x for k, x in v.items()}
        return "{" + ",".join(f"{escape(k)}:{canon(named[k], seen)}" for k in runtime._js_own_keys(named)) + "}"
    if hasattr(v, "_js_name"):
        fields = {k: x for k, x in vars(v).items() if not k.startswith("_")}
        return f"{v._js_name}{{" + ",".join(f"{escape(k)}:{canon(x, seen)}" for k, x in fields.items()) + "}"
    return f"<unknown:{type(v).__name__}>"


def decode(a):
    if isinstance(a, list):
        return [decode(x) for x in a]
    if isinstance(a, dict):
        if "$" in a:
            tag = a["$"]
            if tag == "undefined":
                return UNDEFINED
            if tag == "num":
                return -0.0 if a["v"] == "-0" else float(a["v"])
            if tag == "date":  # J105-DT1: epoch ms ("NaN": an invalid Date), as node_driver.mjs reads it
                return runtime._js_dt_new(float(a["v"]) if isinstance(a["v"], str) else a["v"])
            if tag == "local":  # J105-DT1: [year, monthIndex, day, ...] in local time (TZ)
                return runtime._js_dt_new(*a["v"])
            if tag == "bigint":  # J105-G1B: decimal digits, as node_driver.mjs reads it (`BigInt(a.v)`)
                return runtime._js_bigint(a["v"])
            raise RuntimeError("corpus harness: unsupported argument tag " + tag)
        return {k: decode(x) for k, x in a.items()}
    if isinstance(a, float) and a.is_integer() and abs(a) <= 2**53:
        return int(a)
    return a


def snake(name):
    s = re.sub(r"([a-z0-9])([A-Z])", r"\1_\2", re.sub(r"([A-Z]+)([A-Z][a-z])", r"\1_\2", name))
    return s.lower()


def js_name(exc):
    if hasattr(exc, "_js_name") and isinstance(exc, runtime._JsError):
        return getattr(exc, "name", exc._js_name), getattr(exc, "message", "")
    return type(exc).__name__, str(exc)


for c in plan["cases"]:
    if plan.get("streams"):
        # J105-LMF3: a mark on both streams, so that what a case writes to them is told apart.
        for stream in (sys.stdout, sys.stderr):
            stream.flush()
            os.write(stream.fileno(), f"\0{c['key']}\0".encode())
    try:
        module = importlib.import_module(plan["package"] + "." + c["module"])
        if c.get("program"):
            value = module.main()
        else:
            path = c.get("py_call") or ".".join(snake(p) for p in c["call"].split("."))
            target = module
            for part in path.split("."):
                # J105-NGX: a step into a plain JS object (a dict) reads its key: a CommonJS module's
                # `module.exports = {...}` is such an object (`py_call` "_jsd_init.valid").
                # J105-PMX: a step into a compiled function reads its own property (an expando:
                # picomatch's `module.exports = picomatch` with `picomatch.isMatch`).
                if type(target) is dict:
                    target = target[part]
                elif type(target) is getattr(runtime, "_JsObj", None):
                    # J105-G1C: a promoted object (rule P: semver's index in a unit that names
                    # `Symbol`) reads its property as JS does.
                    target = runtime._js_get(target, part)
                elif type(target).__name__ == "function" and not hasattr(target, part):
                    target = runtime._js_get(target, part)
                else:
                    target = getattr(target, part)
            args = [decode(a) for a in c.get("args", [])]
            value = target(*args) if callable(target) else target
        # J105-AS1 (async-model.md 5): a JsPromise is what node_driver.mjs's Promise is; only a case
        # marked `"async": true` answers one, and the agent runs until it settles (`result()`).
        promised = type(value).__name__ == "_JsPromise"
        if promised != bool(c.get("async")):
            raise RuntimeError(
                "a promise answered a case not marked async" if promised else "a case marked async answered no promise"
            )
        if promised:
            value = value.result()
        text = canon(value)
    except BaseException as exc:  # noqa: BLE001 - every outcome is data
        if type(exc).__name__ in ("JsRejected", "_JsThrownValue"):
            # A rejection with, or a throw of (J105-GF3), no Error: node_driver.mjs's `throw(typeof, String)`.
            reason = exc.reason if type(exc).__name__ == "JsRejected" else exc.value
            text = f"throw({escape(runtime._js_typeof(reason))},{escape(runtime._js_str(reason))})"
        elif isinstance(exc, (AttributeError, ImportError, RuntimeError)) and not isinstance(exc, runtime._JsError):
            text = f"harness-error({escape(type(exc).__name__ + ': ' + str(exc))})"
        else:
            try:
                name, message = js_name(exc)
            except TypeError as refusal:
                # An error whose message the subset does not model (a JSON.parse SyntaxError's):
                # reading it stops loudly, so the case is a refusal, not a crash of the harness.
                name, message = "TypeError", str(refusal)
            text = f"throw({escape(name)},{escape(message)})"
    answers.write(c["key"] + "\t" + text + "\n")
