"""Classify crabpot refusal lines into the research's construct classes C00-C14 and print the corpus table.

The rules are the generality research's (crabpot-generality-research.md section 3, `tools/classify.py`), unchanged
in meaning: the first matching CLASSES pattern wins, then the built-in name rules (C12a/b/c, C13), else C14 "other".
`--rules research` keeps the research's rules byte for byte (the 3005-line research table and its pin in
tests/corpus_classify.rs); the default, `--rules gate`, is the research's rules with the C08 change below, plus NAMED
below, used by the gate.
Gate change (J105-CH1): C08's `.call/.bind/.apply` pattern is anchored with `$`, but crabpot prints
`builtin method .call: <expr>`, so those lines fell to C12c; the gate rule also matches `builtin method .call: ...`.
NAMED (J105-MA3): each refusal the research left in C14 "other" that 0.2.0 still refuses, given the named class it
belongs to and a one-line reason (the same class and reason are in docs/compiler/subset.md, "C14 lines given a class").
After job MA, C14 is 0 and stays 0 (gate.py).

    python3 -I scripts/corpus/classify.py RESULT.json [--rules research|gate]   # a scripts/corpus/run.py result (packages)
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
CLASSES_RESEARCH = [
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
C08_RESEARCH = r"builtin method \.(call|bind|apply)$"
C08_GATE = r"builtin method \.(call|bind|apply)(:|$)"
CLASSES_C08 = [(name, rx.replace(C08_RESEARCH, C08_GATE) if name.startswith("C08 ") else rx) for name, rx in CLASSES_RESEARCH]
assert CLASSES_C08 != CLASSES_RESEARCH
C06B = ("C06b prototype model (new of a computed callee that is not a compiled class, new x.constructor, "
        "extends <expr>, F.prototype, expandos)")
# J105-MA3: (class, pattern, reason). Each pattern matches only refusals the research rules leave in C14.
NAMED = [
    ("C03 var and module-level mutable state", r"^(C-style for loop|try): ",
     "a C-style for loop or a try statement at module level is module-level code writing module state (job MS); "
     "inside a function both compile"),
    (C06B, r"^new \(",
     "new of a computed callee (`new (A || B)`, `new (a?.B ?? C)`, `new (x.constructor as T)`): the class is a value "
     "chosen at run time, not a compiled class; the prototype model is after 0.2.0"),
    (C06B, r"^class: class extends ",
     "a class expression that extends an expression (`class extends params.Parent {}`): extends <expr> is the "
     "prototype model, after 0.2.0"),
    ("C09 block scoping & bindings (redeclared names, shadowing, const-in-block leak, destructuring forms, _js prefix)",
     r"^catch binding that shadows a binding",
     "a catch binding that shadows a binding of its function: one Python local per name per function "
     "(DeclSite::resolve, J105-CPR F5), kept refused"),
    ("C10 control flow (for-in, labels, switch fallthrough, for-of on existing binding)",
     r"^default that is not the last, separate switch case",
     "a switch `default` that is not the last case, or shares its case body: switch fall-through order (job CF)"),
    ("C04 private #fields, TS declare namespace, other class syntax", r"^generator method",
     "an async generator method (`async *m()`): an async iterator (job AS); plain generator methods compile "
     "(J105-SY1)"),
    # J105-NK1: not from the research's C14 lines (the corpus has none); a refusal 0.2.0 adds, named from the start.
    ("C09 block scoping & bindings (redeclared names, shadowing, const-in-block leak, destructuring forms, _js prefix)",
     r"^name collision under Python's NFKC ",
     "two source names Python reads as one (it reads identifiers in NFKC: `ﬁx` and `fix`, `ｘ` and `x`) where neither "
     "may be respelled: exported names, which another module imports by their spelling, and class names"),
    # J105-MSX (MSR m1): refusals job MS1 adds, named from the start.
    ("C09 block scoping & bindings (redeclared names, shadowing, const-in-block leak, destructuring forms, _js prefix)",
     r"^var that redeclares a module-level name",
     "a module `var` of the name of a module function, class, `let` or `const`: a redeclared name, a SyntaxError in "
     "an ES module"),
    ("C09 block scoping & bindings (redeclared names, shadowing, const-in-block leak, destructuring forms, _js prefix)",
     r"^var of a name a parameter or a block declaration binds",
     "a function `var` of a parameter's name or of a name a block declaration binds: one Python local per name per "
     "function, the two bindings would be one"),
    # J105-NKX (NKR B2): a refusal 0.2.0 adds, named from the start.
    ("C09 block scoping & bindings (redeclared names, shadowing, const-in-block leak, destructuring forms, _js prefix)",
     r"^class name that shadows a Python builtin",
     "an exported or default class, or a class imported under another name, whose Python name (in NFKC) is a Python "
     "builtin (`len`, `ｌｅｎ`, `sum`): the class keeps its spelling, so it would shadow the builtin the generated "
     "code calls in its module"),
    # J105-GF4: a refusal it adds, named here at the merge of J105-SZ3 (ngx_findings c14).
    ("C09 block scoping & bindings (redeclared names, shadowing, const-in-block leak, destructuring forms, _js prefix)",
     r"^arrow function a method may keep, inside a callback in a loop",
     "an arrow that reads a loop's binding, handed to a method that may keep it, where no `def` can stand: kept, it "
     "would see the binding's last value"),
    # J105-OC8: two refusals it adds, named at its merge.
    ("C04 private #fields, TS declare namespace, other class syntax",
     r"^super\.m\(\.\.\.\) in a static getter or setter",
     "`super.m()` in a static accessor: the accessor does not get the class it was read on, so the method would see "
     "the writing class as `this`"),
    ("C07 operator & expression semantics (==, unary +, void, compound/chained/in-expression assignment, ++ as value)",
     r"^a call whose argument writes the called member",
     "`w.q.push(o.push = 3)` on a receiver not proven a builtin: JS reads the member before the arguments run"),
    # J105-FX1 row 8 (NKR c): a refusal older than 0.2.0 that had no row, so it read as C14.
    ("C09 block scoping & bindings (redeclared names, shadowing, const-in-block leak, destructuring forms, _js prefix)",
     r"^class name that is a Python keyword",
     "a class whose Python name is a Python keyword (`lambda`, `None`, `ｌａｍｂｄａ`): a class keeps its spelling "
     "(the reflective read looks it up by that spelling), so it cannot take the trailing `_` a function or "
     "binding gets"),
    # J105-NGX (NGR M1 rule): ADLC F1's block binding of a mapped global (Python has one local per name per
    # function: the binding would answer for the global after its block), a scoping refusal as C09's.
    ("C09 block scoping & bindings (redeclared names, shadowing, const-in-block leak, destructuring forms, _js prefix)",
     r"^block-scoped binding `[^`]+` shadows a global the compiler maps to a runtime helper",
     "a block binding named like a global the lowering maps: one Python local per function would leak it (ADLC F1)"),
    # J105-NGX (NGR B5): a refusal NGX adds (it was a silent own key before), named from the start.
    (C06B, r"^object literal __proto__ ",
     "an object literal's `__proto__: v` sets the prototype (`{ __proto__: null }` is a null-prototype object): the "
     "prototype model (job PM)"),
    # J105-PMX: an older refusal the prototype model unmasks (lodash-es `_createSet`'s `new Set([,-0])` was behind
    # `this outside a class` and `F.prototype` stops until PM): a hole in an array literal.
    ("C07 operator & expression semantics (==, unary +, void, compound/chained/in-expression assignment, ++ as value)",
     r"^array hole: ",
     "an elision in an array literal (`[, -0]`, `[a, , b]`): a hole there is not modelled (`new Array(n)`'s holes "
     "are, `_JsHoleyArray`); the literal is refused where it is written"),
    # J105-FM2: refusals the function model adds or unmasks (FM1 spec 1.2), named from the start.
    (C06B, r"^assignment to a function's prototype \(prototype model\)",
     "an assignment to `F.prototype` or `F.prototype.m` (events' `EventEmitter.prototype.emit = function ...`): "
     "the prototype model is after 1.0.0; refused where it is written now that function expressions compile"),
    (C06B, r"^property assignment on a function \(expando\)",
     "a function expression assigned to a property of a name proven a function (`EventEmitter.init = function "
     "...`): an expando, after 1.0.0 (QUESTIONS-P1 Q7 ruling); any other expando stops at run time"),
    ("C06 function objects / prototype model (this outside class, function expressions, dynamic new, expando props, "
     "instanceof, extends)", r"^(global arguments|arguments read as a value)(:|$)",
     "`arguments` outside a function, or read as anything but the five strict forms FM2 compiles (`arguments.length`, "
     "`arguments[i]`, `...arguments`, `Array.from(arguments)`, `Array.prototype.slice.call(arguments, ...)`)"),
    ("C06 function objects / prototype model (this outside class, function expressions, dynamic new, expando props, "
     "instanceof, extends)", r"^expression: new\.target",
     "`new.target` where FM2 does not compile it (a function's is `undefined`, a constructor's `new.target.name` "
     "is J103-U4's)"),
    # J105-G1X (G1R B2): named from the start (no corpus line): a sloppy function's mapped arguments object.
    ("C06 function objects / prototype model (this outside class, function expressions, dynamic new, expando props, "
     "instanceof, extends)", r"^the arguments object of a sloppy function that assigns a parameter \(mapped arguments\)",
     "the arguments object read as a value in a sloppy function with simple parameters that may assign one: it is "
     "made when the call starts and would not follow the write (its five forms read the parameters)"),
    # J105-G1B (row 1): a method of `Array.prototype` the value table does not list, read as a value through
    # `Array.prototype` or a module alias of it; named from the start (no corpus line).
    ("C06 function objects / prototype model (this outside class, function expressions, dynamic new, expando props, "
     "instanceof, extends)", r"^Array\.prototype\.[A-Za-z]+ read as a value",
     "`Array.prototype.m` (or `arrayProto.m`, a module alias only read through) read as a value where `m` is not "
     "slice, splice or push (`_JS_XP_ARRAY_METHODS`): the stand-in would answer nothing, so it is refused by name"),
    # J105-FM2b: probe p48, named from the start.
    ("C09 block scoping & bindings (redeclared names, shadowing, const-in-block leak, destructuring forms, _js prefix)",
     r"^function declaration used before a binding it reads is initialized",
     "a hoisted nested function declaration named by a statement before a `const` / `let` / `class` of its body it "
     "reads: JS reads it in its temporal dead zone (a catchable ReferenceError), Python an unbound free variable"),
    # J105-MOX (MOR B1): a refusal older than 0.2.0 that the qs dependency closure (J105-MO1) unmasked, so it read as C14.
    ("C06 function objects / prototype model (this outside class, function expressions, dynamic new, expando props, instanceof, extends)",
     r"^property key: ",
     "a numeric-literal key in an object literal (`{ 8: 'b' }`, `{ 1.5: x }`): its key is the number's ToString and an "
     "integer key reads back in index order, the object-literal model (lift: job FM3)"),
    # J105-MOX (MOR m2): an import Node's package resolver throws for, named from the start.
    ("C02 ESM forms (export default expr, import * as, export * as, renamed export, default-import mismatch, import cycles)",
     r"^import of \S+ from \S+ \(.*\(Node: ERR_[A-Z_]+\)\)$",
     "an import of a mapped package's specifier that Node's resolver throws for (a subpath its `exports` does not "
     "export, an invalid target, an invalid package config): refused with Node's reason and error code"),
    # J105-ASX (ASR M2): job AS's package-mode refusals, named from the start.
    ("C11 async beyond erasure (Promise values, .then, async arrows)",
     r"^(await inside an expression the lowering writes as a lambda|for await (with this destructuring head|over "
     r"anything but a const or let name)|yield\* without an operand|top-level await in a module of an import cycle)",
     "an `await` inside an expression the lowering writes as a Python lambda, a `for await` head that is a nested "
     "pattern or not a `const` / `let` declaration, `yield*` without an operand (unreachable: JS syntax requires "
     "it), and a top-level `await` in a module of an import cycle (J105-ASX: Node's order for a cycle that awaits is "
     "not modelled): the package-mode async model's (job AS) remaining refusals"),
    # J105-MOX (owner ruling Q-MOR-1 (A)): a construct only sloppy mode allows, named from the start.
    ("C01 CommonJS (require / module.exports)",
     r"^sloppy-mode syntax \(",
     "a construct of a CommonJS module without 'use strict' that strict mode rejects (a legacy octal number or "
     "escape, `with`, `delete` of a name, a repeated parameter, `eval` / `arguments` bound, a reserved name, a "
     "function-level 'use strict'): refused where it stands; the rest of the module compiles in sloppy mode"),
    # J105-CFX (CFR m5): a refusal CF added, named from the start.
    ("C10 control flow (for-in, labels, switch fallthrough, for-of on existing binding)",
     r"^(break|continue)(:|$)",
     "a `break` or `continue` with no loop or switch to leave (a `break` in an arrow inside a loop): a JS "
     "SyntaxError the parser lets through; never in valid source"),
    # J105-SC1: refusals job SC adds (or that had no row), named from the start.
    ("C09 block scoping & bindings (redeclared names, shadowing, const-in-block leak, destructuring forms, _js prefix)",
     r"^(array destructuring rest that is a pattern|nested object pattern with no property|nested or defaulted destructuring)",
     "an array rest that is itself a pattern (`[a, ...[b]]`), a nested object pattern with no property to read (V8 "
     "words its TypeError with the enclosing pattern's source), or an array pattern element form left unmodelled"),
    ("C09 block scoping & bindings (redeclared names, shadowing, const-in-block leak, destructuring forms, _js prefix)",
     r"^assignment to `[^`]+` (before its shadowing declaration|in another clause of the switch that declares it)",
     "a write to a name before the block declaration that shadows it has run: Node throws a ReferenceError (its "
     "TDZ), Python would bind the local"),
    # J105-SCX (SCR m4): a catch binding is written in its catch block; from a nested function it is not.
    ("C09 block scoping & bindings (redeclared names, shadowing, const-in-block leak, destructuring forms, _js prefix)",
     r"^assignment to a catch binding from a nested function",
     "a function made in a catch block assigns the catch binding: the local that holds what was caught is not the "
     "function's to rebind"),
    # J105-G1K: five refusals no corpus line has, which read as C14.
    ("C04 private #fields, TS declare namespace, other class syntax", r"^(enum: |declaration: (namespace|module) )",
     "an `enum`, or a `namespace` that holds code: TypeScript-only declarations that emit code"),
    ("C07 operator & expression semantics (==, unary +, void, compound/chained/in-expression assignment, ++ as value)",
     r"^tagged template: ",
     "a tagged template (`String.raw`, `tag`): a call with the array of the strings, the same one each time, which is "
     "not modelled"),
    ("C10 control flow (for-in, labels, switch fallthrough, for-of on existing binding)",
     r"^(yield: |yield, return or jump inside the finally |yield\* read inside )",
     "a `yield` read as a value (`next(v)`), or a place where the Python generator cannot stop (GY1: the `finally` of "
     "a `try` that yields, an expression lowered as a lambda)"),
    # J105-GTP: the two CommonJS spellings of TypeScript, refused since before and read as C14.
    ("C01 CommonJS (require / module.exports)", r"^statement: export = ",
     "`export = a` in a .ts file: TypeScript's spelling of `module.exports = a`, not an ES module form"),
    ("C02 ESM forms (export default expr, import * as, export * as, renamed export, default-import mismatch, import cycles)",
     r"^declaration: import [\w$]+ = require\(",
     "`import x = require('y')` in a .ts file: TypeScript's import of a CommonJS export, not an ES module import"),
    # J105-PT6: `import.meta`, which only a host's row answers.
    ("C02 ESM forms (export default expr, import * as, export * as, renamed export, default-import mismatch, import cycles)",
     r"^import\.meta \(",
     "`import.meta`: only a read of `import.meta.url` is taken, through the host's `[[adapter]]` row of that name"),
    ("C15 nesting (deeper than the compiler or CPython reads)", r"^nesting deeper than ",
     "a program so deep that the parser has no room for it, or that CPython would not load what is written for it"),
]
CLASSES = CLASSES_C08 + [(name, rx) for name, rx, _ in NAMED]
RULESETS = {"gate": CLASSES, "research": CLASSES_RESEARCH}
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


def classify(construct, rules="gate"):
    """The class of one refusal construct (the text after `unsupported `) under the `gate` or `research` rules."""
    for name, rx in RULESETS[rules]:
        if re.search(rx, construct):
            return name
    return builtin_class(construct) or C14


def classify_line(line, rules="gate"):
    """(class, construct) of a diagnostic line, or None when the line is not a refusal or syntax error."""
    m = LINE.match(line.rstrip("\n"))
    if not m:
        return None
    if m.group(3) is not None:
        return C00, m.group(3)
    return classify(m.group(2), rules), m.group(2)


def count(lines, rules="gate"):
    cnt = collections.Counter()
    other = collections.Counter()
    for line in lines:
        got = classify_line(line, rules)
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


def table(rows, rules="gate"):
    """The research's table text (markdown table, per-class package counts, the C14 list)."""
    out = []
    per = collections.OrderedDict()
    totals = collections.Counter()
    other = collections.Counter()
    info = {}
    for name, files, loc, lines in rows:
        cnt, oth = count(lines, rules)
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


def constructs_totals(path, rules="gate"):
    totals = collections.Counter()
    with open(path, encoding="utf-8") as handle:
        for line in handle:
            m = re.match(r"^\s*(\d+) (.*)$", line.rstrip("\n"))
            if m:
                totals[classify(m.group(2), rules).split()[0]] += int(m.group(1))
    return totals


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("source", nargs="?", help="run.py result JSON or the research's raw directory")
    parser.add_argument("--members", action="store_true", help="classify the result's members, not its packages")
    parser.add_argument("--constructs", help='a "<count> <construct>" file: print its class totals as JSON')
    parser.add_argument("--line", action="append", help="classify one construct and print its class")
    parser.add_argument("--rules", choices=sorted(RULESETS), default="gate",
                        help="gate (default): the gate's rules; research: the research's rules byte for byte")
    args = parser.parse_args(argv)
    if args.line:
        for construct in args.line:
            print(classify(construct, args.rules))
        return 0
    if args.constructs:
        totals = constructs_totals(args.constructs, args.rules)
        print(json.dumps(dict(sorted(totals.items())), sort_keys=False))
        return 0
    if not args.source:
        parser.error("give a result JSON, a raw directory or --constructs")
    sys.stdout.write(table(load_rows(args.source, args.members), args.rules))
    return 0


if __name__ == "__main__":
    sys.exit(main())
