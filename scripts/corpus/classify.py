"""Classify crabpot refusal lines into the research's construct classes C00-C14 and print the corpus table.

The rules are the generality research's (crabpot-generality-research.md section 3, `tools/classify.py`), unchanged
in meaning: the first matching CLASSES pattern wins, then the built-in name rules (C12a/b/c, C13), else C14 "other".

    python3 -I scripts/corpus/classify.py RESULT.json            # a scripts/corpus/run.py result (packages)
    python3 -I scripts/corpus/classify.py RESULT.json --members  # the members instead (ex-workflow, bantamkit)
    python3 -I scripts/corpus/classify.py RAW_DIR                # the research's raw layout (summary.json + <slug>.txt)
    python3 -I scripts/corpus/classify.py --constructs FILE      # class totals of a "<count> <construct>" list

Python 3.11+ stdlib only.
"""

import argparse
import collections
import json
import os
import re
import sys

BUILTIN = set("""Object Array Date RegExp Map Set WeakMap WeakSet WeakRef Symbol Promise Proxy Reflect JSON Math Number String Boolean
Error TypeError SyntaxError RangeError ReferenceError EvalError URIError AggregateError Uint8Array Uint16Array Uint32Array Int8Array Int16Array Int32Array
Float32Array Float64Array Uint8ClampedArray BigInt64Array BigUint64Array ArrayBuffer SharedArrayBuffer DataView Buffer process console URL URLSearchParams
atob btoa parseFloat parseInt isNaN isFinite globalThis navigator Function crypto TextEncoder TextDecoder setTimeout clearTimeout setInterval
queueMicrotask structuredClone encodeURIComponent decodeURIComponent encodeURI decodeURI escape unescape Intl BigInt Infinity NaN undefined window self document global""".split())
BINARY = {"Uint8Array", "Uint16Array", "Uint32Array", "Int8Array", "Int16Array", "Int32Array", "Float32Array", "Float64Array",
          "Uint8ClampedArray", "ArrayBuffer", "DataView", "Buffer", "atob", "btoa", "TextEncoder", "TextDecoder"}
META = {"Object", "Reflect", "Proxy", "Symbol", "Function", "WeakMap", "WeakSet", "WeakRef", "globalThis"}
C12A = "C12a vocabulary: binary data (typed arrays, ArrayBuffer, DataView, Buffer, atob/btoa)"
C12B = "C12b vocabulary: reflection / meta-object (Object.defineProperty, Reflect, Symbol, Proxy, Function)"
C12C = "C12c vocabulary: other built-ins and Node globals (Date, Math, parseFloat, isNaN, URL, process, console, Error ctors)"
C13 = "C13 cascade: name bound by a refused import/require/var (not an independent gap)"
C14 = "C14 other"
C00 = "C00 syntax error"
CLASSES = [
    ("C01 CommonJS (require / module.exports)", r"^(global (require|module|exports)|top-level statement: (module\.)?exports)"),
    ("C02 ESM forms (export default expr, import * as, export * as, renamed export, default-import mismatch, import cycles)",
     r"^(export default|namespace import|export \* as|renamed export|import of default|re-export of default|module-level use of .*import cycle|module name:|import of \w+ from node)"),
    ("C03 var and module-level mutable state", r"^(var declaration|module-level|assignment to a module-level|C-style for loop init)"),
    ("C04 private #fields, TS declare namespace, other class syntax",
     r"^(expression: this\.#|declaration: declare namespace|static, computed or declared class field|class member key|static or computed method|setter|method \S+ signature|object method or accessor)"),
    ("C05 untyped JS class members (this.x assigned, not declared)", r"^this\.\S+ for a (member|method) the class does not declare"),
    ("C06 function objects / prototype model (this outside class, function expressions, dynamic new, expando props, instanceof, extends)",
     r"^(this outside a class|function expression|new (F|Ctor|this|\S+\.constructor|\S+\.\S+)$|instanceof|extends anything|object method that uses this|top-level statement|new Proxy)"),
    ("C07 operator & expression semantics (==, unary +, void, compound/chained/in-expression assignment, ++ as value)",
     r"^(loose equality|operator |compound assignment|update expression|update of|chained assignment|assignment inside an expression|assignment target)"),
    ("C08 functions as values (method/callback read as value, computed callee, nested/looped fn, .call/.bind/.apply)",
     r"^(method \S+ read as a value|callback that is not|call of a computed callee|nested function declaration|function defined inside a loop|builtin method \.(call|bind|apply)$|a call whose callee|argument count)"),
    ("C09 block scoping & bindings (redeclared names, shadowing, const-in-block leak, destructuring forms, _js prefix)",
     r"^(closure over a block-scoped|local binding that shadows|shadowed binding|assignment to the const binding|destructuring|nested, computed or defaulted destructuring|identifier with the reserved)"),
    ("C10 control flow (for-in, labels, switch fallthrough, for-of on existing binding)",
     r"^(for-in|labelled|switch case that falls|break that does not end|for-of over an existing|try$)"),
    ("C11 async beyond erasure (Promise values, .then, async arrows)", r"^(async |promise method|Promise|Promise-callable)"),
]
LINE = re.compile(r"^\S+:\d+:\d+: (unsupported (.*)|syntax error: (.*))$")


def builtin_class(construct):
    m = re.match(r"^(global|new|builtin call) ([A-Za-z_$][\w$]*)", construct)
    if m:
        name = m.group(2)
        if name in BUILTIN:
            if name in BINARY:
                return C12A
            if name in META:
                return C12B
            return C12C
        return C13
    if (re.match(r"^builtin method \.", construct) or construct.startswith("process.env")
            or construct.startswith("Object.prototype.hasOwnProperty") or construct.startswith("WeakSet with")):
        return C12C
    return None


def classify(construct):
    """The class of one refusal construct (the text after `unsupported `)."""
    for name, rx in CLASSES:
        if re.search(rx, construct):
            return name
    return builtin_class(construct) or C14


def classify_line(line):
    """(class, construct) of a diagnostic line, or None when the line is not a refusal or syntax error."""
    m = LINE.match(line.rstrip("\n"))
    if not m:
        return None
    if m.group(3) is not None:
        return C00, m.group(3)
    return classify(m.group(2)), m.group(2)


def count(lines):
    cnt = collections.Counter()
    other = collections.Counter()
    for line in lines:
        got = classify_line(line)
        if not got:
            continue
        cls, construct = got
        if cls == C14:
            other[construct[:90]] += 1
        cnt[cls] += 1
    return cnt, other


def load_rows(source, members=False):
    """[(name, files, loc, lines)] from a run.py result JSON or the research's raw directory."""
    if os.path.isdir(source):
        summary = json.load(open(os.path.join(source, "summary.json"), encoding="utf-8"))
        rows = []
        for pkg, info in summary.items():
            with open(os.path.join(source, info["slug"] + ".txt"), encoding="utf-8") as handle:
                rows.append((pkg, info["files"], info["loc"], list(handle)))
        return rows
    result = json.load(open(source, encoding="utf-8"))
    return [(r["name"], r["files"], r["loc"], r["refusals"]) for r in result["members" if members else "packages"]]


def table(rows):
    """The research's table text (markdown table, per-class package counts, the C14 list)."""
    out = []
    per = collections.OrderedDict()
    totals = collections.Counter()
    other = collections.Counter()
    info = {}
    for name, files, loc, lines in rows:
        cnt, oth = count(lines)
        per[name] = cnt
        info[name] = (files, loc)
        totals.update(cnt)
        other.update(oth)
    keys = sorted(totals)
    short = {k: k.split()[0] for k in keys}
    out.append("| package | files | LOC | total | " + " | ".join(short[k] for k in keys) + " |")
    out.append("|---|---:|---:|---:|" + "---:|" * len(keys))
    for name, cnt in per.items():
        files, loc = info[name]
        out.append(f"| {name} | {files} | {loc} | {sum(cnt.values())} | " + " | ".join(str(cnt.get(k, 0) or "") for k in keys) + " |")
    out.append(f"| **total** | | | {sum(totals.values())} | " + " | ".join(str(totals[k]) for k in keys) + " |")
    out.append("")
    for k in keys:
        pk = sum(1 for c in per.values() if c.get(k))
        out.append(f"{totals[k]:5}  in {pk:2} pkgs  {k}")
    out.append("\nC14 other:")
    out += [f"{v:4} {k}" for k, v in other.most_common()]
    return "\n".join(out) + "\n"


def constructs_totals(path):
    totals = collections.Counter()
    with open(path, encoding="utf-8") as handle:
        for line in handle:
            m = re.match(r"^\s*(\d+) (.*)$", line.rstrip("\n"))
            if m:
                totals[classify(m.group(2)).split()[0]] += int(m.group(1))
    return totals


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("source", nargs="?", help="run.py result JSON or the research's raw directory")
    parser.add_argument("--members", action="store_true", help="classify the result's members, not its packages")
    parser.add_argument("--constructs", help='a "<count> <construct>" file: print its class totals as JSON')
    parser.add_argument("--line", action="append", help="classify one construct and print its class")
    args = parser.parse_args(argv)
    if args.line:
        for construct in args.line:
            print(classify(construct))
        return 0
    if args.constructs:
        totals = constructs_totals(args.constructs)
        print(json.dumps(dict(sorted(totals.items())), sort_keys=False))
        return 0
    if not args.source:
        parser.error("give a result JSON, a raw directory or --constructs")
    sys.stdout.write(table(load_rows(args.source, args.members)))
    return 0


if __name__ == "__main__":
    sys.exit(main())
