# crabpot: the accepted TypeScript subset

`crabpot <input.ts> -o <output.py>` compiles one TypeScript module into one Python module (#314).
`crabpot <a.ts> <b.ts> ... --out-dir <dir> --runtime-module ._crabpot_runtime` compiles several
together, one Python module per input named after its stem (J86, #315; see Modules below).
The parser is `oxc_parser` (exact-pinned in `Cargo.toml`); this crate only lowers its AST.
[Lowering rules](rules.md) summarizes the compiler approach; the detailed historical ledger is linked in migration and provenance.

This file is the contract. A construct that is not listed below is **refused at compile time**:
one line per offence on stderr, exit status 1, no output written.

```
<path>:<line>:<col>: unsupported <construct>: <snippet>
```

`<path>` is the input path relative to the enclosing git checkout, `<line>` and `<col>` are
1-based (the column counts characters), and `<snippet>` is the first line of the offending
source, cut at 80 characters. A syntax error is reported the same way as `syntax error: <message>`.

## 1.0.0 support summary and limitations

| Area | Status |
|---|---|
| Explicitly listed values, variables, expressions, control flow, functions, collections and classes | Supported within the detailed rules below |
| Noncompiled imports and Node globals | By design: require explicit generic adapters |
| Unsupported or unlisted constructs, re-exports other than those the ADLC B3 section lists, side-effect imports, namespace imports of anything but a compiled module of the call or a `node:` builtin, an anonymous `export default function` / `class`, CommonJS beyond the static forms (`require(expr)`, a require inside a function, a construct only sloppy mode allows; J105-MS2, J105-MOX) | By design: refused; no claim of full TypeScript compatibility |
| Async | Promises, `async` / `await` and top-level `await` in Node's order (`docs/compiler/async-model.md`, `tests/as1_promises.rs`, `tests/as2_async_values.rs`); the package-mode forms under *Async functions* are refused |
| JS/Python semantic differences | By design: preserve documented JS behavior using runtime helpers or refuse the operation |
| Separate Python runtime package (`crabpot-runtime`) | Built offline (`tests/runtime_package.rs`), on PyPI at the compiler's version |
| Native binaries | npm packages for macOS and for Linux with glibc, arm64 and x64; Windows and musl are not packaged |

## Values

| JS value | Python value |
|---|---|
| `undefined` | `_JS_UNDEFINED`, a falsy singleton distinct from `None` |
| `null` | `None` |
| boolean | `bool` |
| number | `int` or `float` (a Python `bool` is never a number, see `typeof`); see Numbers below |
| string | `str` |
| array | `list` (only a `list`; a tuple is not an array) |
| plain object | `dict` with `str` keys |
| `Map` / `Set` | `_JsMap` / `_JsSet` (runtime support) |
| regex literal | `_js_regexp_fresh(_JS_REP_<n>)`: a fresh `_JsRegExp` per evaluation over a module constant `_JS_REP_<n> = _js_regexp_program_literal(<source>, <flags>)` (ADLC DR, #48; it was a hoisted `re.Pattern` `_JS_RE_<n>`, with `g` a `_JsGlobalRegExp`, J86) | *Dynamic RegExp* below. `new RegExp(p, f)` is `_js_regexp_new(p, f)`, also a `_JsRegExp` |
| BigInt (J86) | `_JsBigInt`: exact, `typeof` is `bigint`, never equal to a number (`1n !== 1`, distinct `Map` keys) |
| `-0` (J86) | the float `-0.0` (an `int` has no negative zero) |
| class instance (J86) | an instance of the generated class, a subclass of `_JsObject`; fields are attributes spelled as in JS |
| `Error` and subclasses (J86) | `_JsError` (a Python `Exception`); `TypeError` is `_JsTypeError` (also a Python `TypeError`) |
| a hand-written Python object (J103-U1) | **not a value of the subset.** A hand-written Python object reaches compiled code only as a value of the subset (a `dict`, a `list`, a `str`, a number, a `_JsObject`, a declared adapter class, or an adapter link such as `_DrafterLink`); the shim converts at the crossing (a dataclass to a `dict`, a tuple to a `list`, a Python callable that may raise to a link that turns its `Exception` into a `_JsError`, because a generated `catch` takes only what JS could throw). What slips through is refused: `obj.k` raises `TypeError: crabpot: reading 'k' of a <type> (a Python object that is not a value of the subset) is outside the subset`, and `k in obj` the same family (`crabpot: 'k' in a <type> ...`), where `obj.k` answered `undefined`; `Object.keys`, `Object.hasOwn` and a property read of a Python exception already refused. `obj.k` still answers `undefined` for a number, boolean, BigInt, regex, Map, Set, prototype stand-in (J105-G1X: a key its builtin's prototype does not have, `Object.getPrototypeOf(o)` below) and any callable where JS answers `undefined` too. J103-UX (review F4) corrects this line: it said "as JS does" of every key, but JS answers a function's `name` and `length` (and `prototype`, `call`, `apply`, `bind`, `caller`, `arguments`) and a regular expression's `source`, `flags`, `global` (and `ignoreCase`, `multiline`, `sticky`, `unicode`, `unicodeSets`, `dotAll`, `hasIndices`, `lastIndex`), where Python answered `undefined`; those reads now raise `crabpot: reading 'name' of a function is outside the subset` / `crabpot: reading 'source' of a regular expression is outside the subset` (a lowered name and a translated pattern have no faithful reading; ADLC DR, #48: a regex literal and a `new RegExp` value are `_JsRegExp` objects and answer those reads, *Dynamic RegExp* below) |

## Numbers

A JS number is an IEEE-754 double; a Python `int` is exact. The generated code keeps the JS
model without giving up `int`:

- An `int` within +-2^53 is exactly a double, so it stays an `int` and prints as JS prints it
  (`3`, never `3.0`).
- Wherever the lowering does arithmetic or compares numbers (`-`, `+`, unary `-`, `<`, `<=`, `>`,
  `>=`, `===` / `!==`, so also a sort comparator's result), and wherever a number is stringified
  (`JSON.stringify`, template literals, `.join`, a `Map` / `Set` key), an `int` beyond +-2^53 is
  first rounded to the nearest double (ties to even, as `JSON.parse` rounds it; past the double
  range it is +-Infinity) by the runtime helper `_js_num`. The result of `+` / `-` is rounded the
  same way.
- So `9007199254740993 - 9007199254740992` is `0`, `9007199254740992 + 1 === 9007199254740992`,
  and `JSON.stringify(12345678901234567890)` is `12345678901234567000`, as in Node.
- `Number.isInteger` reads its argument as that double too, so an int past the double range (the
  309-digit integer spelling, which `JSON.parse` reads as Infinity) is not an integer, as in JS.
- J86: `*`, `/` and `%` go through `_js_mul` / `_js_div` / `_js_mod`, which compute on the two
  doubles: `/` is IEEE division (`1 / 0` is `Infinity`, `0 / 0` is `NaN`, `1 / -0` is
  `-Infinity`), `%` takes the sign of the dividend (`-7 % 3` is `-1`, `-4 % 2` is `-0`) and is
  `NaN` for a zero divisor or an infinite dividend, `*` keeps the sign of a zero (`0 * -5` is `-0`).
  An integral finite result within 2^53 comes back as an `int` (except `-0`), so it still prints
  as JS prints it. Unary `-` of anything but a non-zero literal is `_js_neg`, so `-x` of `0` is
  `-0`. A result of `*`, `/`, `%` is a known number only when both operands are.
- J86: a BigInt is `_JsBigInt` (literal `5n`, or `BigInt(x)`: an integral number, a boolean, or a
  string in StringToBigInt's grammar, else the RangeError / SyntaxError JS raises). `+`, `-`, `*`,
  `/` (truncating) and `%` (sign of the dividend) on two BigInts are exact; a BigInt divisor of
  `0n` is a RangeError; a BigInt mixed with a number in arithmetic is the TypeError JS raises
  (`Cannot mix BigInt and other types, use explicit conversions`). `<` and friends compare a BigInt
  with a BigInt or a number by exact value. `0n` is falsy. `String(n)` / `n.toString(radix)` print
  it exactly.
- J105-BI1 (docs/compiler/bigint.md, the whole model): `**` of an operand proven a BigInt
  (`_js_pow`: `Exponent must be positive`, `Maximum BigInt size exceeded`); a BigInt compared with
  a string reads it as StringToBigInt (`1n < '2'`; `undefined`, every comparison false, where it is
  none); decimal text of any length both ways (Python's 4,300-digit `int` / `str` limit is not
  JS's); `BigInt.asIntN` / `asUintN`; `BigInt` read as a value (`_JS_BIGINT_FN`: `typeof`
  'function', a call, `name`, `length`, `prototype` with `valueOf` / `toString` / `toLocaleString`
  / `constructor`); `n.valueOf()`; `n.toLocaleString()` with no locale or `'en-US'` (digits grouped
  by threes, as the Date rows read Node's default locale; another locale or options is a run-time
  refusal); `JSON.stringify` of a BigInt is `Do not know how to serialize a BigInt`; `~` and every
  bitwise operator take ToNumeric once (an object whose `valueOf` answers a BigInt is one); a
  `DataView`'s `getBigInt64` / `getBigUint64` / `setBigInt64` / `setBigUint64`. Not yet:
  `BigInt64Array` / `BigUint64Array` (job BY's typed-array model), `.call` of a prototype method
  read as a value (job FM), `Object(1n)` and `x instanceof BigInt` (jobs FM4 / RF / PM).
- J105-BIX (review J105-BIR): V8's deviation in `<` / `<=` / `>` / `>=` is reproduced: when the
  source's right operand is an object whose primitive is a string and the left one's primitive is
  a BigInt, the string is read with ToNumber (`1n < ["1.5"]` is true, `1n < "1.5"` false;
  bigint.md section 2); a non-negative BigInt is an array or string index (`arr[1n]`, `"abc"[1n]`,
  `arr[-0n]`); a sort comparator's answer goes through ToNumber (a BigInt answer is V8's TypeError);
  ToBigInt of a Symbol is V8's `Cannot convert Symbol(x) to a BigInt`; huge BigInts convert to and
  from text near Node's time (no digit-by-digit loop), and `**` past V8's 2**30-bit maximum raises
  its RangeError up front.
- Otherwise a value only read, stored or passed along is not rounded: rounding happens where JS
  would make the difference observable through one of the operations above or a check that
  depends on the double (`Number.isInteger`).

## Strings are compared as UTF-16 code units

A JS string is a sequence of UTF-16 code units; a Python `str` is a sequence of code points. The
two orders agree except where an astral character (U+10000 and up, one surrogate pair in JS)
meets U+E000..U+FFFF: JS puts the astral character first (its lead unit is 0xD800..0xDBFF), Python
last. crabpot lowers every construct that could tell the two apart faithfully rather than refusing
it (J85-R F2, F3):

- `<`, `<=`, `>`, `>=` on anything but two known numbers lower to `_js_lt` / `_js_le` / `_js_gt` /
  `_js_ge`, JS's Abstract Relational Comparison: two strings compare by UTF-16 code unit, so
  `'\uffff' < '😀'` is `false` and `['😀', '\uffff', 'a']` sorted by `(x, y) => x < y ? -1 : ...`
  is `a,😀,\uffff`, as in Node. Any other pair goes through ToPrimitive (an array or object is its
  `String()`) and ToNumber (JS's string-to-number grammar: trimmed JS whitespace, `0x` / `0o` /
  `0b`, `Infinity`, empty is `0`, anything else `NaN`), so `'10' < 9` is `false`, `null < 1` is
  `true`, and a comparison with `NaN` or `undefined` is `false` both ways. Two known numbers (a
  literal, the `.length` of a known string, an arithmetic result) keep the plain Python operator.
- `.length` and `.size` are known numbers only on a receiver known to be a string (a string
  literal, a template, a concatenation of strings; J87: any proven `str`, and `.length` of a proven
  list, Types below). On anything else they are whatever the
  receiver holds: an array's length or a `Map`'s size, but a plain object's own `length` or `size`
  key when it has one, which may be a string or `true`. So they are compared, added and equated
  through the runtime as any unknown value is: `{length: '\uffff'}.length < {length: '😀'}.length`
  is `false` (UTF-16 order), `{length: true}.length === 1` is `false`, and
  `{size: '2'}.size + 1` is `'21'`, as in Node (J85-R2 L1).
- A regex matches UTF-16 code units (code points with `u`, on the engine and fast path of *Dynamic RegExp* below). For a J86 `{n}` template, which is the one form compiled to `re`, crabpot writes an astral literal in the
  pattern as its two surrogates (in a class, two members), and `re.test` / `re.exec` /
  `s.replace` split each astral character of the subject into its surrogates before matching. So
  `.` and a class like `[^x]` match one code unit, and `/^a.b$/.test('a😀b')` is `false` while
  `/^a..b$/.test('a😀b')` is `true`, as in Node.
- J86: every string POSITION is a UTF-16 code unit. `s[i]` reads one unit (an astral character's
  lead or trail surrogate, as in JS), and `.slice`, `.indexOf`, `.lastIndexOf`, `.padStart`,
  `.padEnd`, `.codePointAt`, `.includes`, `.startsWith` and `.split` count and search in units, so
  a separator or needle that is half of a pair is found inside one, and `''.split` gives units.
  A Python `str` holds the canonical spelling of the JS string (every lead+trail pair joined into
  its astral character, lone surrogates kept); every operation that can make two halves meet
  re-canonicalises (`_js_from_units`), so `'a😀b'.slice(0, 2) + 'a😀b'.slice(2) === 'a😀b'`.
  A literal `+` or template junction where a lead surrogate may meet a trail surrogate (neither
  side a literal whose edge is known) is `_js_cat`; every other junction stays a plain `+`.
  Iteration (`for of`, `[...s]`, array destructuring of a string) is by code point, as JS's string
  iterator is.
- `.sort()` without a comparator already ordered by code unit, and `===` is unaffected (equality
  is the same in both models). What remains is searching for half of a surrogate pair (Known
  limits).

## Accepted constructs

One line per construct: TypeScript, its Python lowering, and the JS semantic that is preserved.

### Module level

| Construct | Lowering | Preserved |
|---|---|---|
| `function f(...) {...}` | `def _f(...):` | non-exported names get a leading `_` |
| `export function f(...)` | `def f(...):`, listed in `__all__` | export set = `__all__` (sorted) |
| `export { a, b }` (J86) | `a`, `b` added to `__all__` | a module-level or imported name, exported as itself |
| `export { a as b }`, `export { a as default }` (J105-MA1, C02) | `a`'s binding exported under `b` (a module importing `b` imports `a`'s Python name, `as` its own) | Node answer: the value of `a` (fixture `modules_esm/renamed`) |
| `export { x }` of an imported `x` (J105-MA1, C02: an indirect export) | the module binds the Python name `x`'s module exports it under; a module importing `x` from here imports that name | Node answer: the same function or value as `x`'s module (fixture `modules_esm/reexport_import`) |
| `import { b as c } from './m.js'` | `from .m import <b's Python name> as c` | Node answer: `b`'s value (fixture `modules_esm/renamed`) |
| `export default function f` / `export default class C` (J105-MA1, C02) | the declaration, `f` / `C` spelled as an exported name, exported as `default` | Node answer: a default import calls / constructs it (fixture `modules_esm/default_forms`); an anonymous function or class stays refused |
| `export default <expression>` (J105-MA1, C02; also `export default x` of a `let`, `var` or import) | `_jsd_<module> = <expression>`, evaluated once where the statement stands, exported as `default` | Node answer: the value the expression had then (fixture `modules_esm/default_forms`) |
| `import * as ns from './m.js'` (J105-MA1, C02), `m` compiled in the same call | `ns.x` is `m`'s `x`, imported as `from .m import x as _jsn_ns__x` (every fact of `x` kept: a call, `new`, a constant); `ns` read as a value is `_JsModuleNs({...})`, every value name `m` exports in code-unit order, built where the import stands | Node answer: the member's value; for the object, its keys in code-unit order, `JSON.stringify`, `in`, `typeof`, and Node's TypeError for a write or `delete` (fixture `modules_esm/namespace`). A member `m` does not export (Node: `undefined`) and a namespace of a module in an import cycle read as a value are refused |
| `export * as ns from './m.js'` (J105-MA1, C02) | `import * as ns` of `m` and `ns` exported | Node answer: the namespace object (fixture `modules_esm/export_star_as`) |
| `export * as ns from './m.js'`, `m` not compiled in the same call (J105-EV2) | `ns = _js_ns_absent("./m.js")`, a compile warning | `m` does not run; `ns` is exported and may be passed on, `typeof ns` is `object`; every read, call, write, `in`, `Object.keys`, `JSON.stringify` or `String` of it stops loudly at run time, naming `m`. A program that needs `m`'s side effects must compile it |
| `import { a } from './m.js'` (J86) | `from .m import a` when `m.ts` is compiled in the same run; `from ._crabpot_adapters import a` when `adapters.rs` declares it; else refused, naming the import | Modules below |
| `class C { ... }` / `class E extends Error {}` (J86) | `class C(_JsObject)` / `class E(_JsError)` | Classes below |
| `const f = (...) => ...` (module level) | `def _f(...):` (`return <expr>` for an expression body) | same as a function |
| `const X = <expr>` (module level) | `X = <expr>` | evaluated once, in source order |
| `let X = <expr>` / `export let X = <expr>` (module level, J89-2) | `X = <expr>`, a module global; a module function that assigns it declares `global X` | every function reads it when it runs, as JS reads the live binding; it holds no type facts. J105-MS1: a closure or an object-literal method assigns it too (its nested `def` declares `global X`); `let X;` is `X = _JS_UNDEFINED` where it stands; `let X = () => ...` binds the arrow as a value (a module function may assign another; no typed signature); a read of a `let` that module-time code may reach before its declaration runs (any item before it, or its own initializer, through every function it calls, as J105-MA2 hoists by) is listed in the module's `_JS_TDZ_NAMES`, so the Python `NameError` of that read is Node's `ReferenceError: Cannot access 'X' before initialization` where a JS `catch` sees it (`_js_catch`); such a `let` that a reachable function assigns is refused (`module-level binding X that a function may assign before its declaration runs`: Python would bind it, Node throws) (fixtures `ms1/p16`, `p17`, `p21`, `p23`, `p24`). A module `const` read in its dead zone stays Python's `NameError` (loud; fixture `ms1/p25` is not a test). J105-MSX (MSR B3): a module-level `let`, `const` (a `const` arrow too) or class whose Python name, as Python reads it (NFKC), is a name of Python's `builtins` in 3.10 to 3.15 (`sum`, `format`, `open`, `Warning`, ...; `pyfmt::is_py_builtin`), and that module-time code may read in its dead zone, is refused (`module-level binding X read before its declaration runs, whose Python name X is a Python builtin (...)`): the unbound Python global would find the builtin, not raise (fixtures `ms2/x13`-`x19`). Refusing rather than respelling keeps every exported spelling as it is. Known loud differences (J105-MSX, MSR m4; Python raises, a JS `catch` does not see it): a dead-zone read of a module-level class (`NameError: name '_A' is not defined`, MSR probe q23) and of a function's own `let` from a closure (`NameError: cannot access free variable ...`, probe q27) are Python's `NameError`, not Node's `ReferenceError`, as a module `const`'s is: only a module `let` is in `_JS_TDZ_NAMES`. J105-MA3: another compiled module may import or re-export it (`from .m import X`, a copy of the binding) when its module assigns it nowhere after its declaration, the copy then being the live value (fixture `ma3/t38`). J105-MS1 (row 5): one its module assigns (a module `let` or `var` a function or statement writes, `ModuleExports::live`, found by a first pass of the whole compile, `lib.rs`) is read through its module object at every read (`from . import m as _jsm_m`, then `_jsm_m.X`: the binding's current value, an ES live binding; about 1 ns more per read than a global, `J105-MS1-scripts/bench_live.py`), directly, renamed, through any chain of re-exports and as a namespace member; a module that re-exports it (`export { X } from`, `export *`, `import { X }; export { X }`) binds no copy and serves it from `__getattr__` (`_JS_LIVE`). Still refused: a renamed re-export of one (`module-level let X imported from m, which that module assigns`), a namespace object holding one read as a value, a module-time read when the module is in an import cycle (`module-level use of _jsm_m, imported in an import cycle`), and a write to an imported binding (`assignment to a module-level name`; Node throws `TypeError: Assignment to constant variable.`) (fixtures `ms1/p11`-`p15`, `p32`-`p35`). J105-MOX (driver item 2): a module-level `var` is offered to importers as a `let` is (`export var v`, `export { v }`, also a `var` a module-level block, branch or loop declares): `undefined` until its declaration runs (the binding exists from the start, in an ordered cycle too), then the live value as above (fixtures `mo1/x2_*`); until J105-MOX its import was refused as a name the module does not export |
| `interface`, `type` alias, `import type`, `export type` | erased | type-only |

### Statements (inside a function)

| Construct | Lowering | Preserved |
|---|---|---|
| `const x = e` / `let x = e` / `let x;` | `x = e` / `x = _JS_UNDEFINED` | uninitialised `let` reads as `undefined` |
| `const [a, , b] = e` (J86) | `a, _, b = _js_destructure(e, 3)` | through the iterator: a string gives code points, a short array `undefined`; a value that does not iterate is V8's TypeError worded by its kind (`object null is not iterable (cannot read property Symbol(Symbol.iterator))`, `number 5 ...`, `undefined ...`; a class instance is a run-time refusal; J105-CFX). A declaration's initializer that is a bare name, or a call of one, V8 words by that name (`n is not iterable`, `mk is not a function or its return value is not iterable`): its source text is the third argument (`_js_destructure(n, 1, "n")`, `_js_destructure(mk(), 1, "mk", True)`; a type assertion or `!` is no part of it, parentheses are; J105-CFX2) |
| `const { a, b: c } = e` (J86) | `a = _js_get(e, "a")` ... (`e` evaluated once) | a missing key is `undefined`; `null` / `undefined` a TypeError |
| `const { a = d, b: c = d } = e` (ADLC B3, #27) | `a = _js_get(e, "a")` / `if a is _JS_UNDEFINED: a = d` | the default evaluated, property by property in order, only when the property reads `undefined` (not `null`); a default that names its own binding (`{ a = a }`, a ReferenceError in JS) stays refused. A first property that is an object pattern with a default (J105-GY2): V8 words `null` / `undefined` with that default's text, wherever the pattern stands (`Cannot destructure property 'a' of '{}' as it is null.`). A number key JS prints as written (`{ 0: a }`) is its string |
| `const f = (...) => ...` inside a function (J86) | a nested `def f(..., *_js_extra)`, with `nonlocal` for every enclosing local it assigns | the closure shares the enclosing bindings, as the arrow does; extra arguments are evaluated then ignored; inside a loop it follows R2.9 (JS binds per iteration) |
| `x = e` (statement) | `x = e` | `x` must be a local (a module-level binding is a const or an import) |
| a name declared in two blocks of one function (`if (c) { const v = 1; ... } else { let v = 2; v++; }`, `for (const i of xs)` then `for (let i = 0; ...)`, a block `const v` then the function's own `let v`; J105-CP1) | one Python local | a write is checked against the declaration it reaches in JS (the innermost block that holds it): only a write to a `const` is refused, its `let` twin is assigned as usual; the right side of `&&` / `\|\|` / `??` (a thunk its helper calls at once) reads the binding as a plain read does; a closure over a block's `const`, made after its declaration in its block, binds it as a keyword-only default (`v=v`), its own copy, which is what the `const` holds whenever JS calls it. J105-MA2: when the name is also declared `let` and a closure one shared local cannot answer reads it (a later type-fact round, `Assume::twins`), each `{ ... }` block declaration of it outside the function's loops is its own Python local (`_jsb<n>_<name>`); other twins keep the shared local and their output. So a closure over a block `let`, over the function's own `let` beside a block `const`, or one that assigns its block's binding reads its own binding. A closure made before the declaration it reads ends, and one over a `const` or `let` declared directly in a `switch` case (or a `for` head) that shares the local, stay refused (`closure over a block-scoped binding whose name is declared again in this function`). J105-MAX: the first holds whatever the other declaration is (a block twin with its own local, a loop body's, a `for` head's), since the closure may run in the TDZ, where Node throws and Python would read the loop twin's value. J105-MYC2: a name whose declaration in one of the blocks is a function gets those locals too: mypyc leaves out a second `def` of a name in one statement list |
| a block-scoped binding, `catch` parameter or `var` named like a global J105-NG1 mapped (`escape`, `unescape`, `self`, `global`, `navigator`; J105-NGX, NGR M1) | an ordinary Python local, as before NG1 | JS scoping: the binding answers inside its block. Refused (`local binding that shadows a global the module also reads`, C09) only when the same Python function (its nested closures included) also names the global outside every block that binds it, where one Python local would answer for the global. Another function's read of the global is the global. Other mapped globals (`process`, `console`, `crypto`, ...) keep ADLC F1's refusal |
| a `let` / `const` that shadows an enclosing block's binding or a parameter (`let i` in a block over the function's `i`, a `for (let i ...)` head over an outer `i`), or a module-level name (a function, a class, a `const`, a named or namespace import: `const parse = _parse(e)`), in a block or at the body's level (J105-SC1, C09) | its own Python local `_jsb<n>_<name>`, in force over its block or loop head (`rename_shadows`) | two bindings, as JS has: every other reference keeps the binding it reaches (the outer local, or the module name, parameter defaults included); a module-level name's entries in the module tables are masked over the block, so no lookup by name answers the module's there; a closure reads its own binding (a closure made before the declaration is done stays refused, it could run in the TDZ); a direct read before the declaration is done (its TDZ, own initializer and `typeof` included) is Node's `ReferenceError: Cannot access 'x' before initialization` (`_js_tdz`); J105-SCX (SCR M4): so is a write there (`_JS_TDZ["x"] = v`: the right side runs first, then the ReferenceError, as V8 orders them; a compound write or `++` throws before its right side). J105-SCX (SCR M3): a closure made before the declaration is done reads it through `_js_tdz_read` (the block marks the local `_JS_TDZ_MARK` on entry), so a call in the TDZ throws Node's ReferenceError; a declaration directly in a `switch` body is its own local too (another clause's read goes through `_js_tdz_read`; another clause's write is refused, `assignment to `x` in another clause of the switch that declares it`). J105-SCX (MOR f13 / f02): a function's block-only binding is out of reach after its block (a read there is an undeclared global, refused as any); `typeof` of it there, where Node's `globalThis` has no property of that name (Node v26.13.0, the `node-globals` names list), is `"undefined"` as Node's unresolvable reference, and `module` / `exports` / `require` there are an ES module's missing CommonJS globals (MO1) (fixtures `sc1/s*`, `sc1/t*`, `scx/*`) |
| `catch (e)` where `e` names a local or a module-level name (J105-SC1, C09) | the caught value (`_js_catchN`), with the shadowed binding hidden over the handler (`hide_name`) | inside the handler `e` reads only what was caught, as any catch binding; the outer binding is untouched after it; a block `let e` or a function declaring `e` inside the handler reads its own binding. J105-SCX (SCR m4): an assignment to `e` in the handler writes the caught local; from a function made in the handler it is refused (`assignment to a catch binding from a nested function`), and a loop closure that reads a catch binding the handler assigns is refused (fixtures `sc1/s05`, `s06`, `s17`, `s26`, `t04`, `t13`, `t14`, `scx/e01`-`e04`) |
| `catch ({ message, cause: { code } })`, any pattern (J105-GY5) | each name its own Python local over the handler, the caught value taken apart as a declaration's | as `catch (e)`: the names hide outer ones inside the handler only. V8 words `undefined` with `.catch` (`Cannot destructure property 'a' of '.catch' as it is undefined.`); a thrown `null` stays a run-time refusal |
| `var { a, b: [c] = d } = e`, `for (var [a, { b }] of xs)` (J105-GY5) | the pattern of a `const`, each name written once its value (default included) is whole | the function's or the module's one binding, `undefined` before; a default may read any name of the pattern. Refused: `for (var { a } in o)` |
| `a = b = e` (J86) | `a = b = e` | one value, every target bound to it |
| `x += e`, `x -= e`, `x *= e` (J86; `x` a local or `this.x`) | `x = <x + e>` as the binary operator lowers | `x` read before `e` is evaluated |
| `o.k += e`, `o[k] -= e` (J88-2; `o` a local, `k` a local or a literal) | `_js_put(o, "k", <_js_get(o, "k") + e>)` | the property read before `e` is evaluated, then written back; anything else as the object (`o.a.k += 1`) is refused, since it would be evaluated twice |
| `[a, b] = e` (J86) | `a, b = _js_destructure(e, 2)` | as the declaration |
| `{ __proto__: v, ... }` (J105-NGX, NGR B5; J105-PM1 / J105-PMX: an identifier or string key, not computed and not shorthand) | `_js_ob_build((_JS_OB_PROTO_KEY, v), ...)` | links the new object's prototype, in source order: `{ __proto__: null, ... }` is a null-prototype object (it inherits nothing: `toString`, `constructor`, `hasOwnProperty` are not there), `{ __proto__: p }` reads `p`'s properties, a primitive value is ignored. NGX refused it (C06b, `object literal __proto__ (a prototype link)`) until the prototype model; the classify row stays for old lines. A computed `['__proto__']: v` and a shorthand `{ __proto__ }` are own keys (`pmx_review::proto_literal_key`, `ngx_findings::b5_*`) |
| `o.k = e`, `o[k] = e` (statement) | `_js_put(o, "k", e)` | sets a key on a plain object (`__proto__` is refused at run time: JS would set the prototype); on a class instance (J86) the attribute, a TypeError on a frozen one |
| `xs.length = n`, `xs.length -= k`, `xs.length--` on an array (ADLC B3, #27, X5) | `_js_put(xs, "length", n)` | `n` converted by ToNumber (a primitive; an object is outside the subset) must be a whole number in [0, 2^32 - 1], else `RangeError: Invalid array length`; a shorter length cuts the array in place (aliases see it), the same one changes nothing, a longer one adds holes: exact on an array `new Array(n)` made, outside the subset at run time on any other; a frozen array keeps its `TypeError` |
| an `if`, `while`, `do-while`, C-style `for`, `for-of`, `for-in` (J105-CF1), `try`, `switch`, labelled (J105-CF1), block, `throw` or expression statement at module level (J105-MS1, C03) | `def _js_top<n>():` holding the statement as a function body, called at once where the statement stands (`_js_top<n>()`) | it runs in source order with the module's other items (a function it calls is hoisted above it, J105-MA2; a `let` is not); its block-scoped bindings are that function's locals, with every rule a function body's have (R2.9 for closures in loops); a module `let` or `var` it assigns is declared `global` there; a read of an import in a cycle is refused as a module initializer's is; a host callback in it is outside a function (J103-UM3's refusal); in a CommonJS module, `exports.x = ...` and `module.exports... = ...` are such statements (J105-MS2) (fixtures `ms1/p01`, `p02`, `p05`, `p09`, `p10`, `p18`, `p26`) |
| `var X = <expr>` / `var X;` (module level, J105-MS1) | `X = _JS_UNDEFINED` for every module `var` before the module's first item (JS hoists it), then `X = <expr>` where each declaration with a value stands (`var X;` emits nothing there); a module `let` in every other respect | read before its assignment it is `undefined` (also through `typeof`); a `var` declared again is the same binding; a `var` of the name of a module function, class, `let` or `const` is refused (`var that redeclares a module-level name`: a SyntaxError in an ES module) (fixture `ms1/p22`, `ms1/p03`) |
| `var x = e` / `var x;` inside a function (J105-MS1, C03; also a `for (var i = ...; ...)` head) | the function's one Python local, `x = _JS_UNDEFINED` at the body's start, then `x = e` where each declaration with a value stands (`var x;` emits nothing) | function-scoped as Python's locals are: visible after its block, `catch` or `switch`; one binding shared by every closure and every loop iteration (closures made in a loop all see the final value: no R2.9 copy); redeclaration is the same binding; it proves no type fact. A `var` in a module-level statement is the module's `var`. Refused: a `var` of a parameter's name or of a name a block declaration of the function binds (`var of a name a parameter or a block declaration binds`), a destructuring `var` (J105-CF1 lowers a `for (var x of ...)` and a `for (var k in ...)` head as the function's `var`) (fixtures `ms1/p07`, `p08`, `p19`, `p20`, `p27`-`p29`) |
| `for (x = e; test; update)` (J105-MS1) | `x = e` (the expression statement) before the loop | the init runs once, as JS runs it (fixture `ms1/p30`) |
| `xs[i] = e` on an array (J89-2) | `_js_put(xs, i, e)` | an index inside the array, or exactly its length (an append); a write past the end (a hole) or a non-index key on an array is outside the subset at run time. J105-G1CXe: a `[]` that a write with an unproven key may reach (in TypeScript a key typed `any`; J105-EV3: or `p.value[i] = v` with `i` a parameter of the `function` around it, for every `[]` the module puts in a property `value`) is made `_js_array_holey(0)`, so such a write leaves holes as in Node; a literal with items, `new Array()` and an array of `JSON.parse` stay loud |
| `this.x = e` (J86) | `self.x = e` | a declared member; a TypeError once `Object.freeze(this)` ran |
| `i++;`, `++i;`, `i--;`, `--i;` (ADLC B3, #27; `i` a local) | `i = _js_inc(i)` / `_js_dec(i)` (`_js_num(i + 1)` when `i` is proven a number), as the C-style `for` update | ToNumeric then plus or minus one; afterwards `i` is proven a number at most (never still an index: `i--` may leave `[0, 2**53)`), and nothing when it was not proven a number (it may be a BigInt); an update of anything but a local name, a property or an element (next row; J105-OP2) is refused |
| `o[k]++`, `++o[k]`, `o[k]--`, `--o[k]` (ADLC B3, #27; J105-OP2: any receiver and key, `o[k]!++` with TS's `!` erased; not `this[k]` nor a `Float64Array` element) | `_js_update_at(o, k, ±1, prefix)` | `o` and `k` evaluated once, in order (the call's arguments); the element read once, ToNumeric once (a BigInt is outside the subset), the number plus or minus one put back as `o[k] = …` puts it (an element in range or an append, never a hole), the value the new number (prefix) or the old one (postfix), wherever it stands (J105-OP2) |
| `o.k op= v`, `o[k] op= v` (J88-2; J105-OP2: every compound operator `+= -= *= /= %= **= <<= >>= >>>= &= \|= ^=`, any receiver and key, `o[k]! op= v`) | `_js_put(o, k, <_js_get(o, k) op v>)`, a receiver or key that is not a name or a literal first held in `_js_tN = …` (J105-LM5e: a name too, where the key's code, a getter or a closure may rebind it before its second read; J105-LMX1: an import whose module assigns it too) | JS's order: `o`, `k`, the read, `v`, the write, each once; the operator is the binary operator's lowering (`_js_mod`, `_js_div`, `_js_pow`, `_js_shl`, `_js_ushr`, `_js_bor`, ..., the BigInt helpers for a proven BigInt), so `%`'s sign, `/` by zero, `**`'s NaN and Infinity, int32/uint32 wrapping and `-0` are Node's (fixture `op2/t01`); a `Float64Array` element and `this[k]` stay refused |
| `x ??= v`, `x \|\|= v`, `x &&= v` as statements (J105-OP2; `x` a local, `this.k`, `o.k`, `o[k]`) | `if _js_is_nullish(x): x = v` (`not _js_truthy(x)`, `_js_truthy(x)`); a member's test reads `_js_get(o, k)` and writes `_js_put(o, k, v)`, receiver and key held as above | the target read once; `v` evaluated, and the target written (a setter, a frozen object's TypeError), only when the operator takes it (fixture `op2/t02`) |
| `new Array(n).fill(v)`, `Array(n).fill(v)` (ADLC B3, #27; the builtin `Array`, one argument each) | `_js_array_filled(n, v)` | a number `n` must be an array length (a whole number in `[0, 2**32 - 1]`, else `RangeError: Invalid array length`) and gives `n` copies of `v`, never a hole; any other `n` is `[n]`, filled: `[v]`; `.fill` with a range stays refused |
| `new Array(n)`, `Array(n)` (ADLC B3, #27, owner ruling 2026-12-18; the builtin `Array`, one argument) | `_js_array_holey(n)` | a number `n` must be an array length (else `RangeError: Invalid array length`) and gives `n` holes (a `_JsHoleyArray`, a `list` that counts and marks its holes); any other `n` is `[n]`. A hole reads as `undefined` (an index, a for-of, a spread, `join`, JSON, `Array.from`, `includes`, `find`); `Object.keys`, `Object.entries`, `{...xs}`, `in` and `Object.hasOwn` leave it out, as JS does. What else tells a hole from `undefined` (`forEach`, `map`, `filter`, `reduce`, `some`, `every`, `flatMap`, `indexOf`, `lastIndexOf`, `sort`, `slice`, `reverse`, `splice`, `pop`, ...) raises outside the subset while any hole is left, and answers as on any array once every slot is written (`xs[i] = v`, an index within it, or `o[k]++`). J105-G1CXb: a write past the end of such an array leaves holes before it, as a longer `length` does (2**24 elements at most); on any other array it is `an array write past its end (a hole) is outside the subset`. The value carries no list fact of its own, but the list fact is `isinstance(xs, list)`, so one reaches it through `Array.isArray` narrowing, a return, parameter or element fact (J105-TF1X B1); every inline list path then either tests `type(xs) is list`, so it takes the runtime's helpers, or is hole-correct: the inline `every` / `some` / `filter` comprehension visits only the present indices and the inline `map` raises outside the subset (`tests/holey_array.rs` holds the source × sink table). J105-FM4: `new Array()` and `new Array(a, b, ...)` are the builtin value's `new` (the arguments as the items), and a `const` alias of `Array` is `Array` here |
| `new Array(...xs)`, `Array(a, ...xs)` (J105-GY5) | `(lambda *a: [*a] if a[1:] or not a else _js_array_holey(*a))(...)` | how many arguments there are is known at run time: exactly one is `new Array(n)` (a number is a length with holes, or `RangeError: Invalid array length`), any other count an array of them |
| `xs.k = v`, `xs[k] = v`, `k` no array index (J105-G1CXb) | `_js_put` (`_js_xp_put`, `_rare.py`) | a property of the array's own, kept beside it by identity as a frozen array is (a Python `list` has no place for it; the array is then kept until the program ends), so every reference sees it: reads, `in`, `Object.hasOwn`, `Object.keys` / `entries` / `values`, `for-in`, `{...xs}`, a rest pattern, descriptors, `console.log` and `structuredClone` answer as Node; `JSON.stringify` and a method that makes a new array leave it out. Loud: `a property write on an array is outside the subset` for a name `Array.prototype` or `Object.prototype` has, `toJSON`, `then`, `cause`, a symbol, and a key that starts with a digit or `-`; `delete xs.k`; a descriptor that is not the default one. `k in xs` for any string answers as Node |
| `xs.map(Math.abs)` (ADLC B3, #27; a one-argument `Math` function by name as a callback: `Math.abs`, `Math.floor`, `Math.trunc`) | `lambda _js_a0=_JS_UNDEFINED, *_: _js_abs(_js_a0)` | called with the callback's first argument; the rest ignored, as JS's one-argument `Math` functions ignore them; `Math.max`, `parseInt` and the other statics are handed every argument (J105-GF6, below); a shadowed `Math` is refused |
| `if / else if / else` | `if / elif / else` | condition through ToBoolean (below) |
| `while (c)` | `while c:` | condition through ToBoolean |
| `for (;;)` (J86) | `while True:` | |
| `for (let i = a; test; i++) body` (J89-2: `i++`, `++i`, `i--`, `--i`, `i` a local) | as below, the update `i = _js_inc(i)` / `_js_dec(i)` (`_js_num(i + 1)` when `i` is proven a number) | ToNumeric then plus or minus one: a string `"1"` becomes 2, never `"11"`; an update of anything but a local name is refused |
| `for (let i = a; test; i -= 1) body` (J87-3) | `i = a`, `while test:`, the body, then the update as the body's last statement | the init must be a `let`, `const` or `var` declaration (a `const` is bound once; a write to it is refused), an expression, or absent; the update an assignment (or absent); closures in the body are refused as in any loop |
| the same loop whose body `continue`s it (J89-4a) | `i = a`, `_js_firstN = True`, `while True:`, `if _js_firstN: _js_firstN = False` / `else:` the update, `if not (test): break`, the body | JS's order: a `continue` runs the update, then the test (a Python `continue` reaches the update at the top of the next iteration); the first iteration runs no update |
| `try { ... } finally { ... }`, `try { ... } catch { ... } finally { ... }` (J88-2) | `try:` holding the try (and its catch, as below) / `finally:` the finalizer | Python's `finally` runs where JS's does: a normal end, a `return`, a `break` and a throw; a `return` inside the finalizer replaces the completion in both |
| `try { ... } catch (e?) { ... }` (J87-3) | `_js_caughtN = None` / `try:` / `except Exception as _js_errorN: _js_caughtN = _js_catch(_js_errorN)` / `if _js_caughtN is not None:` the handler | a `catch` sees only what JS could have thrown (`_js_catch`): a JS Error (`_JsError`), any other thrown value but `null` (J105-GF3), an `OSError` an fs adapter raised where Node throws an fs Error, or the runtime's JS-worded `TypeError` (`Cannot read properties of null ...`); a subset refusal (`crabpot: ...`), a `RecursionError` and any other Python exception propagate. The handler runs after the `try` statement, so nothing it raises is chained to what was caught (a JS throw carries no implicit cause). `throw e` is `raise` of the caught object, unchanged; J88-2: `e` may be read as a value (passed on, `e.code`, `typeof e`), and the runtime answers only what JS would read of it: a Python exception's `code` is the errno name of an `OSError` (libuv's spelling) or `undefined`, and any other property of a Python exception (`message`, `errno`, ...) is outside the subset at run time |
| `switch (x) { case a: ... }` (J86) | `x` once into `_js_switchN`, then `if _js_strict_eq(...) / elif / else` | `===` per case, in order; empty cases group (`case a: case b:`); each case group must end in `return` / `throw` or a trailing `break` (dropped); J105-CF1 lowers every other switch as the next row does |
| `switch` with fall-through, a `default` before a case, or a `break` that does not end its clause (J105-CF1, C10) | `x` once, then `if <x === a>: _js_caseN = 0` / `elif <x === b or x === c>: _js_caseN = 2` / `else: _js_caseN = <the default's clause, or past the last>`; each non-empty clause `k` under `if _js_caseN <= k:`; a `break` ending a clause sets `_js_caseN` past the last clause; any other `break` of the switch puts the clauses in `while True:` ... `break` (a `continue` of an enclosing loop then leaves it by a flag, `_js_jumpN`) | JS's order: the discriminant once, the case tests in source order (the `default` skipped) and only until one is strictly equal (`NaN` matches nothing, `0` matches `-0`, objects by identity, `'1'` is not `1`); the `default` only after every test ran, wherever it stands; control falls from the chosen clause into the next ones until a `break`, a `return`, a `throw` or a `continue`; a `break` inside an `if`, a block or a `try` of a clause leaves the switch (the `finally` runs) |
| `throw e` (J86, J105-GF3) | `raise e` for `new X(...)`, `X` a built-in Error or a class whose bases end at the global `Error` (J105-GF1), else `raise _js_throw(e)`, a rethrow of a `catch` binding included | any value is thrown and caught as in Node: an Error is raised as itself, any other value in a `_JsThrownValue`, and a `catch` reads the value itself. **A Python caller** catches `_JsThrownValue` of the runtime the module uses (the module itself when it holds its runtime, else `_crabpot_runtime` beside it) and reads the thrown value from its `.value` (`.result()` of a promise raises `JsRejected` with `.reason`). Uncaught, stderr ends with the line Node prints for the value and the status is 1; a function is only named by Python's traceback. Loud: a `catch` that meets a thrown `null` (`crabpot: catching a thrown null is outside the subset`) |
| `for (const x of xs)` | `for x in xs:`; an iterable not proven an array, a string or a Map (J105-CFX2): `for x in (xs if type(xs) in _JS_FOR_OF_TYPES else _js_for_of(xs, "xs", False)):` (a bare name; any other operand `_js_for_of(<expr>, ...)`, also inside `_js_rows` and for an object pattern) | iterates a list, a `Map` (as `[key, value]` pairs), a `Set`, a string, a generator, an iterator, a typed array; a value that does not iterate throws V8's TypeError as `for (x of xs)` does (`xs is not iterable`, `mk is not a function or its return value is not iterable`); a plain object's keys are not its items. A typed entry whose body differs from its typed twin only by the wrapper stays one body |
| `for (const [i, x] of xs.entries())` | `for i, x in _js_m_entries(xs):` | pairs are exact, so a plain unpack |
| `for (const [a, b] of xs)` (other iterables) | `for _js_itemN in xs:` + `a = _js_get(_js_itemN, 0)` ... | a short element reads `undefined`, not an unpack error; J89-4a: a hole (`[, b]`) binds nothing; J105-CF1: a string element iterates by code point, a Map element by its entries, a Set element by its values, and an element that does not iterate (a number, a boolean, `null`, `undefined`, a BigInt, a plain object, a class instance, a function) throws V8's TypeError, `.for is not iterable`; any other element is a run-time refusal |
| `for (const { a, b: c = d, ...r } of xs)` (J105-MA2) | `for _js_itemN in xs:` + the object pattern a parameter's is (`a = _js_get(_js_itemN, "a")` ...) | an item that is `undefined` / `null` throws V8's TypeError (`Cannot destructure property 'a' of '.for' as it is undefined.`; after a default on the first property, a property read's); defaults only for `undefined`; nested patterns as in a declaration, worded with `.for` (J105-GY2) |
| `for (x of xs)`, `for (var x of xs)`, `x` a `let`, a `var` or a parameter declared outside the loop (J105-CF1, C10) | `for x in xs:` (the binding itself, `global` / `nonlocal` as any assignment of it); an iterable not proven an array, a string or a Map: `for x in _js_for_of(xs, "xs", False):` | the one binding every turn writes: after the loop it holds the last item, the item of a `break`, or its old value when the loop ran no turn; closures made in the loop share it. `_js_for_of` is the iterable itself when it iterates and V8's TypeError when not (`xs is not iterable`; `f is not a function or its return value is not iterable` for a call; a literal operand V8 prints as its value, `true is not iterable`, `5 is not iterable` (J105-CFX: a boolean, `null`, or a number from 1e-6 up to 1e21 or 0, a `-` / `+` of one folded in); a plain object's keys are not its items). A pattern (`for ([a, { b }] of xs)`, J105-GY5): each item held, then taken apart as an assignment does. Refused: a member target (`for-of over an existing binding`), a `const` declared outside. Run-time refusal: a non-iterable operand V8 prints in a form the subset does not model |
| `for (const k in o)`, `for (let k in o)`, `for (var k in o)`, `for (k in o)` (J105-CF1, C10) | `for k in _js_for_in(o):` | the keys JS visits, each a string: own enumerable string keys in `Object.keys` order (integer-like keys below 2^32 - 1 ascending, then the rest in insertion order; an array's indices without its holes; a RegExp match array's indices, then `index`, `input`, `groups` and, under `d`, `indices` (its `indices` array: indices, then `groups`; J105-CFX); a string's UTF-16 indices; a class instance's own fields, never its methods), each visited only if it is still there when its turn comes (a key deleted before then is skipped, a key added during the loop is not visited, as V8 does); `null` / `undefined`, a number, a boolean, a BigInt, a Map, a Set, a RegExp, a function and a compiled class (its methods, static methods and accessors are not enumerable; J105-CFX) visit nothing. A `const` / `let` head binds per iteration (closures as R2.9); a `var` head, a parameter or a `let` declared outside is the one binding every iteration writes (after the loop: the last key, or the old value when no key was visited). Refused at compile time: a member or pattern head (`unsupported for-in`). Run-time refusals: a typed array or `DataView`, a function or class carrying keys of its own, an Error class (V8 visits its inherited `Error.stackTraceLimit`; J105-CFX), any value whose keys the subset does not model |
| `function* g(...) { ... yield v; ... }` (module level, J89-4a) | a Python generator function: `yield v` as a statement, `return;` as `return`; a body with no `yield` ends `yield` (still a generator) | lazy, as a JS generator: the body runs as the consumer pulls. A call that is a for-of's iterable or an array spread's argument is Python's own generator. One held (GY1: kept in a variable, passed, returned, a branch of `?:`), or a function the call's modules read as a value (J105-EV3), is emitted as the expression below is. Refused: a `yield` whose value is read, a generator arrow, a typed body. A generator METHOD (`*m()`) compiles under the same rule (*Class syntax*, J105-SY1 / J105-SYX) |
| `yield* v` (GY1) | `yield from _js_gen_all(v)`; its value is `_js_gen_value((yield from ...))` | any iterable: an array (read live), a string by code points, a `Set`, a `Map`, a generator, an object with `[Symbol.iterator]`. Its value is what the inner generator returned (`return v` is `return (v,)`), `undefined` for the others. Refused where the expression around it is lowered as a lambda or a comprehension |
| `try { yield v; } finally { ... }` in a generator (GY1) | the `finally` body under a guard; in such a module every for-of over a value not proven an array is `with _js_gen_walk(...) as _js_walkN:` | a loop left by `break`, `return` or a throw closes the generator there and then, so its `finally` runs before the next statement; a generator that is only dropped runs none, as in JS. Refused: a `yield`, a `return`, or a jump out, inside that `finally` |
| `function* (...) { ... }` as an expression (J105-EV2), a nested `function*` declaration (GY1) | a `def` that binds its parameters (defaults and patterns run at the call), then answers `_js_gen_obj(_js_ab_...(...))` | a value like any function; its object iterates once, answers `.next()`, and a loop left early or an array pattern ends it. Refused as in a declaration: a `yield` read as a value; also a function made in a parameter's default. At run time refused: `.return`, `.throw`, an iterator helper, a property written on the object, `String` / `JSON` / `Object.keys` of the object, `g.prototype` |
| `break` / `continue` (unlabelled) | `break` / `continue` | |
| `L: <loop>`, `L: switch`, `break L`, `continue L` (J105-CF1, C10) | the loop or switch as it lowers alone; a jump whose target is the innermost Python loop is Python's `break` / `continue`; one that leaves Python loops nested inside its target sets `_js_jumpN = True` and breaks, and after each loop it leaves `if _js_jumpN: break` (still inside the target), or at the target `if _js_jumpN: _js_jumpN = False` / `continue` (`break` for `break L`); `_js_jumpN = False` before the target | a C-style `for`'s update and a do-while's test run on `continue L` (the update or test moves to the top of the loop, as for an unlabelled `continue`); every `finally` between the jump and its target runs, innermost first (Python's `break` runs it); a flag rather than an exception or `for ... else` (`J105-CF1-scripts/bench_labels.py`: an exception costs about twice as much per jump on 3.11, 3.12 and 3.15; `for ... else` reaches one target from directly nested `for` loops only). A jump to a label no enclosing statement carries stays refused (`labelled break` / `labelled continue`), and so does a `break` / `continue` with no loop or switch to leave, a JS SyntaxError the parser lets through (`break` / `continue`, C10; J105-CFX). On Python 3.14 and later a jump inside a `finally` (labelled, as `_js_jumpN = True; break`, or not) makes Python print `SyntaxWarning: 'break' in a 'finally' block` (PEP 765) to stderr when it compiles the module; the answer is unchanged (J105-CFR m4) |
| `L: { ... break L; ... }`, a label on an `if`, a `try`, any other statement (J105-CF1, C10) | `while True:` / the statement / `break`, a Python loop whose `break` is `break L` (the statement alone when no `break L` leaves it) | as above: an unlabelled `break` / `continue` inside still reaches its loop or switch (a flag leaves this loop first) |
| `return e` / `return` | `return e` / `return _JS_UNDEFINED` | a bare return yields `undefined`; J86: a body that can run off its end gets a final `return _JS_UNDEFINED` (Python would return `None`, which is `null`) |
| parameter default `p = d` (J86) | `p=_JS_UNDEFINED`, then `if p is _JS_UNDEFINED: p = d` | applied when the argument is missing or `undefined`, evaluated at call time. What it reads or closes over is never a binding of the body: a `var`, `let`, class or function of the same name there gets its own Python local (`_jsb<n>_<name>`, J105-G1F). One that reads its own parameter or a later one throws Node's ReferenceError; a function in it that runs later may name them (J105-LMX2, `src/lower/dead_zone.rs`) |
| expression statement (a call) | the call | |

### Expressions

| Construct | Lowering | Preserved |
|---|---|---|
| number literal | `int` when integral and below 2^53, else float literal | |
| `i++` / `i--` / `++i` / `--i` as a value (ADLC B3, #27; `i` a local, or a module `let` a function writes, J105-OP2) | postfix `((_js_uN := i), (i := _js_num(_js_uN + 1)))[0]`, prefix `(i := _js_num(i + 1))` when `i` is proven a number; else postfix `((_js_uN := _js_to_numeric(i)), (i := _js_inc(_js_uN)))[0]`, prefix `(i := _js_inc(i))` | JS's order of evaluation and exceptions (the walrus runs where the update does), ToPrimitive once, and the old (ToNumeric) or new value; a BigInt raises the subset's `TypeError` as `i++;` does. J105-OP2: anywhere in a statement (a loop's test, `a[i++] = i`, `i = i++ + ++i`: every other read is evaluated in its place, left to right; fixture `op2/t04`); J105-EX1: on the right side of `&&` / `\|\|` / `??` too, which stays inline (a conditional expression, or Python's `and` / `or` for two proven booleans) instead of a thunk (fixtures `ex1/u01`..`u08`); refused inside a callback, a lambda or a comprehension, where `:=` binds another scope |
| an assignment to a member used as a value (J105-OP2: `f(out[k] = [])`, `(o[k] += 1)`, `(o.k ??= v)`, `a.x = b.y = v`) | `_js_set(o, k, v)` (`_js_put`, answering `v`); compound: `_js_set((_js_uN := o), (_js_uM := k), <_js_get(_js_uN, _js_uM) op v>)`; logical: `(_js_uN if not _js_is_nullish((_js_uN := _js_get(o, k))) else _js_set(o, k, v))` | the value assigned, never a re-read; targets evaluated left to right and written right to left in a chain; inside a callback, a lambda or a comprehension (no walrus there) J105-EX1 writes the compound form `_js_update_with(o, k, lambda c: <c op v>)` and the logical one `_js_logical_with(o, k, "??", lambda: v)`: the member read once, the right side after it (fixtures `op2/t03`, `ex1/m06`) |
| `this.k = v`, `this.k op= v`, `this.k ??= v` used as a value (J105-EX1: `var d = this.d = new X()`) | the statement's write answering its value, `(setattr(self, "k", _js_uN := v) or _js_uN)`; compound `(setattr(self, "k", _js_uN := <self.k op v>) or _js_uN)`; logical `(_js_uN if not _js_is_nullish((_js_uN := self.k)) else <write>)`; `_js_set(self, "k", v)` for a getter-only accessor and where no walrus can stand (a callback: `_js_update_with` / `_js_logical_with`) | the member checked as the statement checks it; a setter runs, a getter-only accessor is Node's TypeError; the value assigned, never a re-read, int-when-exact as the statement's (FX4, fixture `ex1/x05`) (fixtures `ex1/m01`..`m07`) |
| destructuring assignment, as a statement or a value (J105-EX1: `({ a, b = 1, c: o.x, ...r } = e)`, `[a, , b = d, o[k]] = e`, nested patterns, computed and numeric keys) | the right side held (`_js_tN`, or `_js_uN` as a value); an object pattern: `_js_destructure_guard(src, "<text>", "<first key>")` (`_js_read_guard` for a defaulted first key, or a static first key of a nested pattern without a default), then per property its computed key (`_js_property_key`), the target's receiver and key held, `_js_get(src, key)`, the default under `is _JS_UNDEFINED`, the write (`_js_put` / `_js_ta_put`, a name by `local_target`); `...r` is `_js_object_rest`; an array pattern of names and holes `_js_destructure(src, n)`, any other steps `_js_pattern_walk(src)` / `_js_pattern_next(w)`, a rest `_js_pattern_rest(w)`; as a value a tuple of those steps ending with the source: `(..., src)[-1]` | JS's order step by step: the right side first, then per element key, reference, read, default, write (an element written back into its own array source is seen by the next read); V8's TypeError sentences for `null` / `undefined` and for what does not iterate; a default reads its target before the write (`{ a = a }`); the value is the right side itself (fixtures `ex1/d01`..`d12`, `x01`..`x04`). A right side proven a plain object is read key by key with no check (`(t["k"] if "k" in t else _JS_UNDEFINED)`), one proven an array into names, holes and a name rest by index and slice (`t[i] if i < len(t) else _JS_UNDEFINED`, `t[n:]`; fixture `ex1/d13`); a default is int-when-exact (FX4). An array pattern that is a property of the assignment's own object pattern (no default) is checked first, `_js_iterable_guard(v, "<text>")`: V8 words its TypeError with that source text (fixture `ex1/d12`). J105-EXX: every nested object pattern is checked by its place as V8 words it: a property of the assignment's own pattern with a computed or no first key, `_js_destructure_guard(v, "<source text>", "<its key>")` (no key for a computed or index key); with a default, the default's text, applied or not; deeper, in an array pattern or a rest only, `_js_null_guard(v)` (`Cannot read properties of null`); an object literal source is `{(intermediate value)}`; a nested array pattern with a default that is a name or a member chain is `_js_iterable_named(v, "<text>")` (`n is not iterable`, applied or not); fixture `ex1/d14`. A source text V8 prints that the subset does not (a call `get(...)`, `(a ?? b)`, an array literal, a non-canonical number key `1e3`) is a LOUD run-time refusal for a value that fails the check, never a wrong sentence (`crabpot: destructuring a null or undefined value of this expression ...`, `... a value that does not iterate, from this expression / default ...`; fixture `ex1/d15`). A hole is the reserved `_js_hole` (fixture `ex1/x07`); `[a, b] = [b, a]` from an array literal of as many elements, none a spread or a hole, is Python's tuple assignment `a, b = b, a`. Refused: a private member, and as a value inside a callback, a lambda or a comprehension |
| string literal | double-quoted `str`; lone surrogates as `\udxxx` | |
| template literal `` `a${x}b` `` | `"a" + _js_str(x) + "b"` | substitutions stringify as JS `String()`: `3.0` is `3`, `1e21` is `1e+21`, `null` is `null` |
| `true` / `false` / `null` / `undefined` | `True` / `False` / `None` / `_JS_UNDEFINED` | |
| `[a, ...b]` | `[a, *b]` | spread of any iterable above |
| `{ k: v, s }` (static keys, shorthand) | `{"k": v, "s": s}` | insertion order |
| `{ ...x, k: v }` (J86) | `{**_js_spread(x), "k": v}` | x's own enumerable properties; `null`, `undefined` and primitives add none; a later key keeps the first one's position |
| BigInt literal `5n` (J86) | `_JsBigInt(5)` | Numbers above |
| `Infinity`, `NaN` (J86) | `_JS_INFINITY`, `_JS_NAN` | |
| `Number.MAX_SAFE_INTEGER` (J87-3), `Number.MIN_SAFE_INTEGER`, `POSITIVE_INFINITY`, `NEGATIVE_INFINITY`, `NaN`, `EPSILON`, `MAX_VALUE`, `MIN_VALUE` (ADLC B3) | `9007199254740991`, `(-9007199254740991)`, `_JS_INFINITY`, `(-_JS_INFINITY)`, `_JS_NAN`, the double's shortest repr | a known number (where the module binds no `Number`) |
| the same constants, `Object.prototype` and the functions of `Object.prototype` that have a row, read through a `const` alias of the builtin (`const N = Number; N.NaN`; J105-LM1b) | the row's text after a read of the alias: `(_N, _JS_NAN)[1]` | as the direct read; before the alias is initialized it is a loud stop (Node: a `ReferenceError`). An alias of an alias, a `let` or `var`, an imported alias and `N["NaN"]` stop loudly at run time |
| `a ** b` (J87-3), both non-negative integer literals | the exact power, folded (`2 ** 53` is `9007199254740992`) | only when the result is an integer of at most 2^53 |
| `a ** b`, `a **= b`, any other operands (J105-BIX, owner ruling 2026-12-22; it was refused, J87-3) | `_js_pow(a, b)` | ToNumeric of each; two BigInts exactly, a BigInt with anything else the mixing TypeError; two numbers V8's `math::pow` bit for bit: NaN for a NaN exponent and `(+-1) ** +-Infinity`, `x * x` for `x ** 2`, `sqrt(x + 0)` for `x ** 0.5`, else the host's C `pow` (Node's `std::pow` on the same libm). Proven on 1,816,907 double pairs by float64 bits, 0 differences on 3.11.15 / 3.12.13 / 3.15.2 (bigint.md section 4) |
| `o?.k`, `o?.[k]` (J87-3) | `_js_opt_get(o, k)` | `undefined` when `o` is `null` / `undefined`, else the read `_js_get` makes |
| `o?.k.j`, `o?.k?.j`, `o?.k?.join(",")` (ADLC B3, #27: member reads and method calls after optional links) | `_js_opt_then(o, lambda p: <the rest, p for o>)`, nested once per optional link | the whole chain `undefined`, nothing more evaluated (an argument neither), when the object of an optional link is `null` / `undefined`, as JS short-circuits it; an optional call (`f?.()`, `o.m?.()`) is accepted as R2.6 describes |
| `v.m(<args>)`, `v` null or undefined (J105-LMF5) | `_js_m_x(v if v is not None and v is not _JS_UNDEFINED else _js_get(v, "m"), <args>)`, `_js_o1 if (_js_o1 := <v>) is not None and ... else _js_get(_js_o1, "m")` for a receiver that is no name (J105-LMF5b), `_js_recv(<v>, "m")` in a comprehension's iterable | JS's TypeError before an argument runs. Written only where nothing proves `v` defined (a type fact, `new`, a literal, an earlier member read or guard of a binding nothing assigns: `lower/receiver_flow.rs`) and an argument can act or throw |
| `process.env[k]`, `process.env.K` (J87-3, a read) | `process_env(k)` from the adapter module when the host declares one; else (J105-NG1) `_js_get(_JS_NODE_ENV, k)` | the process environment; `undefined` when unset (`adapters.rs`). J105-NG1: without a host row, `_JsNodeEnv`, a live view of `os.environ`: a write stores ToString of a string, number or boolean (any other value is refused), `in`, `delete`, `Object.keys`, `JSON.stringify` and `String` as Node answers them |
| `this` (J86, in a class) | `self` | J105-FM3: in a non-arrow function, its `_js_this` (*Functions as values*); refused in a static member and in a class body outside an instance member |
| `this.x`, `this.m(...)` (J86) | `self.x`, `self.m(...)` | refused unless the class (or Error) declares the member; J88-2: `this.f(...)` of a FIELD holding a function (a clock the constructor was given) calls it without `this` (a field value crabpot compiles never reads `this`) |
| `C.m(...)` (J88-2) | `C.m(...)`, a `@staticmethod` the class declares | a static method's body has no `this` |
| `x.constructor` (J88-2, read for its `name`; J105-FM4 as a value) | `_js_constructor_of(x)` | J105-FM4 (FM1 spec 7.2): a compiled instance's class, a builtin Error's class, and for a builtin's value (a string, number, boolean, array, plain object, Map, Set, Date, RegExp, ArrayBuffer, DataView, Uint8Array) the builtin read as a value, so `x.constructor === Date` / `Array` / `Object` is exact; an own `constructor` property is that property; a null-prototype object's is `undefined`; any other value (a function, a Symbol, a BigInt, a Uint32Array) stops loudly at run time. `new (x.constructor)(...)` is `_js_new(_js_constructor_of(x), text, ...)`: the builtin's `new` row, or the class constructed with JS's arguments; a value that is no function is V8's `<x.constructor> is not a constructor`; a plain function stops loudly (the prototype model, C06b) |
| `process.pid`, `process.env` as a value (J88-2) | `process_pid()`, `process_env_all()` (a snapshot of the environment, only ever read) when the host declares them; else (J105-NG1) `_js_node_pid()` and `_JS_NODE_ENV` | each runtime its own process |
| `process`, `process.platform`, `process.version`, `process.stdout.isTTY` / `.fd`, `process.stderr.isTTY` / `.fd`, `process.emitWarning` (J105-NG1, C12c) | `_JS_NODE_PROCESS` (`_JsNodeProcess`, read through `_js_get`) | host values from the running process (Node's platform name of the OS, a terminal's `isTTY` true else `undefined`), Node-identity values pinned (`version` is `v26.13.0`, owner ruling Q-P6-4); `typeof` `'object'`, `String` `[object process]`. `process.emitWarning(...)` is refused at run time after its arguments ran (Node prints on a later tick); J105-NGX (NGR L5): written against the event loop's tick queue (`_async`'s `_js_p_next_tick`, an integration item for AS2; J105-ASX: `_js_p_tick_queue`, the queue where a later tick will run: inside the loop, or in a compiled program, whose entry runs the loop when it calls `process.emitWarning`; a synchronous call from Python keeps the run-time refusal), it is then scheduled with Node's lines (`(node:<pid>) [<code>] <type>: <message>`, the detail, the one-time `--trace-warnings` hint), and so is the FORCE_COLOR beside NO_COLOR warning, once. J105-NGX: `process.versions` / `process.release` are the pinned Node's (Q-P6-4; `_JsNodeRecord`): read-only properties (assigning one, or `process.versions` itself, is V8's strict-mode TypeError `Cannot assign to read only property 'node' of object '#<Object>'`), extensible, keys in Node's order, JSON and `console.log` as a plain object. `process.argv` / `process.exitCode` by mode (Q-NGR-1 = A): in a compiled program entry (a module that reads `process.argv` or names `process.exitCode`, run as `python -m pkg.main`; its trailer `if __name__ == "__main__": _js_program_end()`) `argv` is Node's `[execPath, scriptPath, ...args]` from `sys.executable`, the absolute `sys.argv[0]` and the rest of `sys.argv` (one array), and `exitCode` is validated as Node's setter (a string of an integer is the number; `null` / `undefined` clear it; else ERR_INVALID_ARG_TYPE / ERR_OUT_OF_RANGE with Node's texts and `code`) and is the exit status modulo 256 when the module ends (an uncaught exception: 1); in a package imported by Python both are refused at run time, and so is an `exitCode` set while the entry names neither; a host file may declare `process.argv` (a function row, `process_argv()`). Any other member (`cwd`, `exit`, `execPath`, ...) is refused at compile time as `global process`, and at run time when read dynamically. `process.stdout.write(chunk)` / `process.stderr.write(chunk)` as a whole statement (J105-NGX, NGR L1) is `_js_node_stream_write(fd, chunk)`: a string's UTF-8 (a lone surrogate as U+FFFD), a Uint8Array's or Uint32Array's bytes, in order with `console.log`; `null` is Node's `ERR_STREAM_NULL_VALUES` TypeError, any other chunk its `ERR_INVALID_ARG_TYPE` TypeError (texts and `code` recorded); an encoding or a callback argument and a DataView are refused at run time. Read as a value (`const ok = process.stdout.write(s)`) it stays refused at run time: the answer says whether the reader has drained the data, which the subset does not know |
| `navigator`, `navigator.userAgent`, `.platform`, `.hardwareConcurrency` (J105-NG1) | `_JS_NODE_NAVIGATOR` | `userAgent` `Node.js/26` (pinned), `platform` as Node maps the OS (`MacIntel`, `Win32`, `Linux x86_64`, `Linux arm64`), `hardwareConcurrency` on macOS (J105-NGX B4: `sysconf(_SC_NPROCESSORS_ONLN)`, libuv's, not Python's `os.cpu_count()` override), any other name `undefined`. J105-NGX (Q-NGR-2 = A): `language` / `languages` (one frozen array) are ICU's default locale as the process started: the first of `LC_ALL`, `LC_MESSAGES`, `LANG` that is set (even empty: `und`); none, `C`, `c` or `POSIX` (any codeset) is `en-US`; else `language[_Script][_REGION]` in any case, codeset and an empty `@` dropped, when it is one of the 949 locales Node v26.13.0's ICU 78.3 ships (pinned table, proven against Node under 1,969 environments); any other form (an `@modifier`, an alias ICU rewrites such as `iw_IL` or `de_DD`, an unshipped locale, Windows) is refused at run time. `locks` (a lock manager), `hardwareConcurrency` off macOS (libuv reads affinity and cgroups) and `platform` on another OS are refused at run time; an `Object.prototype` name is an inherited read (refused) |
| `global`, `self`, `typeof self` (J105-NG1) | `_JS_GLOBAL_THIS`; `_js_node_not_defined_self()`; `"undefined"` | `global === globalThis`; reading `self` throws `ReferenceError: self is not defined` as Node does; `typeof self` is `'undefined'` without reading it. J105-NGX (NGR m4): `global.process` / `.console` / `.navigator` (and on `globalThis`) are the globals' own objects, `global.global` / `.globalThis` the global object, `global.self` `undefined` |
| `escape(s)`, `unescape(s)`, either read as a value (J105-NG1, Annex B) | `_js_node_escape`, `_js_node_unescape` | over UTF-16 code units, upper-case hex; a value is the function itself (a `replace` replacer: `s.replace(re, unescape)`), extra arguments ignored |
| `crypto.randomUUID()`, `crypto.randomUUID` as a value (J105-NG1) | `_js_node_random_uuid` (`os.urandom`), `_js_node_random_uuid_detached` | a version 4 UUID, lower-case; arguments are not read (the global `crypto` is Web Crypto's); the value is truthy and `typeof` `'function'`, and called apart from `crypto` throws Node's `Value of "this" must be of type Crypto` |
| `a << b` (J88-2) | folded for two small non-negative integer literals (`1 << 20` is `1048576`), else `_js_shl(a, b)` | ToInt32 of the left, the count mod 32, the result wrapped to Int32 |
| `a >> b` (J89-4a) | `_js_sar(a, b)` | ToInt32 of the left, the count's low five bits, the sign-propagating shift (Python's `>>` of an Int32 int); a BigInt operand at run time takes the BigInt row below (J105-OPX, J105-BI1) |
| `a & b`, `a \| b`, `a ^ b`, `~a`, `a >>> b` (J103-U6, B4) | folded for two whole literals in Int32 range (`&`, `\|`, `^`), else `_js_band` / `_js_bor` / `_js_bxor` / `_js_bnot` / `_js_ushr` | ToInt32 of each operand (ToNumber first: a string, `null`, `undefined`, a bool, an array), the answer an int in Int32 range; `>>>` ToUint32 of the left and the count's low five bits, an int in [0, 2**32). J105-BI1: an operand that is not a primitive number, string, boolean, `null` or `undefined` takes ToNumeric once (`_js_bitwise_slow`), so a BigInt (or an object whose `valueOf` answers one) answers as the BigInt row below |
| the same five, and `<<` / `>>`, with an operand PROVEN a BigInt (J103-U6, B4: a BigInt literal, `BigInt(x)`, a BigInt operator's answer; J103-UX2: the negation of one, so `x ^ -1n` takes this helper) | `_js_big_and` / `_js_big_or` / `_js_big_xor` / `_js_big_not` / `_js_big_shl` / `_js_big_sar` / `_js_big_ushr` | two BigInts exactly (Python's unbounded two's complement ints, `>>` flooring); a BigInt and anything else throw JS's TypeError (`Cannot mix BigInt and other types, use explicit conversions`), `>>>` always throws (`BigInts have no unsigned right shift, use >> instead`); a left shift whose answer has more than 2**30 bits of magnitude throws V8's RangeError (`Maximum BigInt size exceeded`: `BigInt::kMaxLengthBits`, J103-UX2; it was refused past 2**20 bits). An operand not proven a BigInt (a parameter typed `bigint`) takes the number helper, which answers a BigInt exactly through ToNumeric (`_js_bitwise_slow`, J105-BI1) |
| `new Date().toISOString()` (J89-4a) | `_js_date_to_iso(_js_now())` | `new Date(Date.now())`'s spelling, as `new Date(ms).toISOString()` (J88-2) |
| `new C(...)` (J86) | `C(...)` for a compiled class; `_JsError(...)` / `_JsTypeError(...)` / `_JsRangeError(...)` (J88-2) for `Error` / `TypeError` / `RangeError`; an adapter class (`new TextDecoder(...)`, `new Date()`) from the adapter module | extra arguments ignored, as JS ignores them |
| `new RegExp(`...${n}...`)` (J86) | `_js_regexp_dynamic("<pattern>", n, ...)` | the template is checked against the whitelist grammar at compile time with each substitution as a whole `{n}` repeat count, and `n` must be an integer in 0..65535 at run time (else a refusal); the answer is a fresh `_JsRegExp` over the JS pattern text, as `new RegExp(p)` makes it, so every method and property works. A substitution anywhere else, or a flags argument, takes the run-time `_js_regexp_new` path of *Dynamic RegExp* below |
| `x instanceof C` (J86) | `isinstance(x, C)` | `C` a compiled class or a builtin Error (`Error`, `TypeError`, `RangeError`, `SyntaxError`, and since J105-FM4 `EvalError`, `ReferenceError`, `URIError`, `AggregateError`, or a `const` alias of one); a primitive is never an instance |
| `x instanceof B`, `B` a builtin (J105-FM4, FM1 spec 7.3): `Object`, `Function`, `String`, `Number`, `Boolean`, `Array`, `Set`, `ArrayBuffer`, `DataView`, `Uint8Array`, `Uint32Array` (unshadowed, or a `const` alias) | `_js_instanceof_builtin(x, 'B')` | a primitive (a Symbol too) is no instance of anything (`'s' instanceof String` is `false`: the subset has no wrapper objects); `Object` is every object but a null-prototype one and `Object.prototype`; `Function` every function; any other the runtime class of `x`. `Map`, `Date` and `RegExp` keep their own rows. Still refused: `instanceof Promise` (C11), a host class (`File`, `Buffer`), a function that is not a compiled class and any other expression (C06b) |
| a builtin read as a value (J105-FM4, FM1 spec 7.1): `String`, `Number`, `Boolean`, `Array`, `Object`, `Date`, `RegExp`, `Map`, `Set`, `ArrayBuffer`, `DataView`, `Uint8Array`, `parseInt`, `parseFloat`, `isNaN`, `isFinite`, `encodeURI`, `encodeURIComponent`, `decodeURI`, `decodeURIComponent`, the seven Error constructors and `AggregateError`, and the statics `Array.isArray`, `Object.keys` / `values` / `entries` / `freeze` / `isFrozen` / `getPrototypeOf` / `hasOwn` / `fromEntries` / `assign` / `is`, `Number.isInteger` / `isNaN` / `isFinite` / `isSafeInteger` / `parseInt` / `parseFloat`, `String.fromCharCode` / `fromCodePoint`, `Date.now` / `parse` / `UTC`, `ArrayBuffer.isView`, `Math.max` / `min` / `floor` / `ceil` / `trunc` / `round` / `sign` / `pow` | the value row's `_JS_V_<NAME>` (a `_JsBuiltin`; an Error constructor is its class) | one object per builtin, so `===` is identity (`Number.parseInt === parseInt`); `typeof` is `function`; called (through a binding, a property, a callback slot, `.call` / `.apply` / `.bind`) it runs the builtin's call-row helper with JS's arguments (a missing one `undefined`, an extra one dropped); `new` of it is its `new` row (`Map`, `Set`, `Date`, `RegExp`, `Array`, `Object`, the binary ones); `Map()` / `Set()` / `ArrayBuffer()` / ... without `new` are V8's `TypeError: Constructor Map requires 'new'`; `name` and `length` are Node's; `String(f)` is V8's `function <name>() { [native code] }`; JSON skips it. A `const` bound to one (`const O = Object`, module level or local) carries the builtin's facts: `O.keys(x)`, `new O()`, `x instanceof O` are the builtin's own. `<B>.prototype` of `Number`, `String`, `Boolean`, `Array`, `Function`, `Date`, `RegExp`, `Map`, `Set` is written only as an operand of `===` / `!==` (a stand-in that `Object.getPrototypeOf` answers for that builtin's values). Refused at compile time (`global B`, as before): any other member of a builtin (`Array.prototype.push`, `Symbol.iterator`); `new String(...)` / `new Number(...)` / `new Boolean(...)` (wrapper objects, C12b). Run-time refusals: a member of a builtin value the value rows do not name (`(A as any).from` through a parameter), `in` of such a key, `Object.keys` of one, `Object(primitive)`, `new` of a value without a `new` row, `.length` of an Error class |
| `f(x)`, `f` a parameter or variable that may hold a class (J105-G1CXe), or a class of a function by its own name (J105-G1F) | `f(x)`; where a class can get to it, `(f if <f is no compiled class> else <throws>)(x)` | V8's `TypeError: Class constructor C cannot be invoked without 'new'`, after the arguments run. Written per call (`Flow::class_calls`): only where a class of the module flows to `f`, or `f` is a value the walk does not follow in a unit that hands a class on. The same check stands where `f` may hold a class of another compile unit (J105-G1IN): any value the walk does not follow in JavaScript (a parameter always is one), one whose written type is lost (`any`, `unknown`, a cast) in TypeScript, and what is read out of such a value or answered by it (`const K = l.C; K(1)` with `l: any`, J105-G1K). A class called as a member (`o.C()`), through `?.()`, `.call` / `.apply`, or as a callback throws the same at run time (`_js_cls_no_new`); a callable class that is not compiled stays loud there |
| a function declaration of a TypeScript module, handed by another module of the call to where its written type is lost (J105-G1CXe): `const g: any = f`, `f as any`, a parameter `any` or `unknown`, `import * as ns`, or used in a JavaScript module | `def f(a=_JS_UNDEFINED, *_js_extra)`, as a function its own module reads as a value (J105-FMX) | a missing argument is `undefined`, an extra one dropped. A function only ever handed to typed places keeps its parameters. A function or class another compile unit calls with too few arguments is still Python's TypeError |
| `k in o` (J86) | `_js_in(k, o)` | own keys, plus the names `Object.prototype` gives a plain object or instance (`'toString' in {}` is true); an array index; a TypeError on a primitive |
| `Object.prototype` (J86) | `_JS_OBJECT_PROTOTYPE` | compared by identity with `Object.getPrototypeOf` |
| `o.k`, `o[k]` | `_js_get(o, "k")`, `_js_get(o, k)` | missing key / out-of-range index reads `undefined`; reading a property of `null`/`undefined` raises `TypeError` |
| `x.length` | `_js_len(x)` | string length in UTF-16 code units, array length, else the receiver's own `length` value; a known number only when `x` is a known string |
| `x.size` | `_js_size(x)` | `Map` / `Set` size, else the receiver's own `size` value; never a known number |
| `typeof x` | `_js_typeof(x)` | `typeof true === 'boolean'`, never `'number'`; `typeof null === 'object'` |
| `a === b` / `a !== b` | `_js_strict_eq(a, b)`; `a is None` / `a is _JS_UNDEFINED` against a `null`/`undefined` literal; plain `==` when one side is a string or both are known numbers | `true !== 1`; numbers by value as doubles, objects by identity; `null !== undefined` |
| `x == null` / `x != null` (either side `null` or `undefined`) | `_js_is_nullish(x)` / `not _js_is_nullish(x)` | a missing key (`undefined`) and `None` alike |
| `a == b` / `a != b` (J105-OP1, the `op:==` / `op:!=` rows of `dictionary/ecma/operator.toml`) | `a == b` / `a != b` when both are proven strings, numbers or booleans; else `_js_loose_eq(a, b)` / `_js_loose_ne(a, b)` | IsLooselyEqual: `null == undefined` and nothing else is; a number against a string or boolean by ToNumber (`'' == 0`, `'0' == false`, `'0x10' == 16`); a BigInt by exact value (`1n == '1'`, `1n == 1`); an object against a primitive through ToPrimitive (`[] == ''`, `[1,2] == '1,2'`, a class's `valueOf`); two objects by identity; `NaN == NaN` false |
| `+x` (J105-OP1, `op:unary+`) | `_js_pos(x)` | ToNumber through ToPrimitive (hint number): `+''` 0, `+' 12 '` 12, `+'1_000'` NaN, `+'0b11'` 3, `+'-0'` -0, `+[]` 0, `+[5]` 5, `+{}` NaN, `+null` 0, `+undefined` NaN; `+1n` is Node's TypeError; an integral answer within 2^53 is an `int` |
| `void x` (J105-OP1, `op:void`) | `(x, _JS_UNDEFINED)[1]`, or `_JS_UNDEFINED` when `x` has no effect | `x` is evaluated, the answer is `undefined` |
| `a ?? b` | `_js_coalesce(a, lambda: b)`, or `_js_coalesce_value(a, b)` when `b` is side-effect free | `b` only when `a` is `null`/`undefined`; `0`, `""`, `false` kept |
| `a \|\| b`, `a && b` | `a or b` / `a and b` when both are known booleans; else `_js_or` / `_js_and` (lazy like `??`) | JS truthiness, and the operand value (not a bool) is returned |
| `!x` | `not x` (known boolean) or `not _js_truthy(x)` | ToBoolean: `[]` and `{}` are truthy, `0`/`NaN`/`""` falsy |
| `c ? a : b` | `a if c else b` | condition through ToBoolean |
| `a < b`, `<=`, `>`, `>=` | two known numbers: same operator, each operand through `_js_num` unless it is a literal, a known string's length or already rounded; anything else: `_js_lt` / `_js_le` / `_js_gt` / `_js_ge` | numbers as doubles (Numbers above); strings by UTF-16 code unit; mixed operands through ToPrimitive and ToNumber (Strings above) |
| `a - b`, unary `-a` | `_js_num(_js_num(a) - _js_num(b))` when each operand is proven a number or a BigInt or is an arithmetic helper's answer, else (J105-FX3 row 4) `_js_sub(a, b)`: ToNumeric of each side, so `"12" - 1` is 11, `null - 1` is -1 and a Set operand NaN, where Python's `-` raised or took a set difference; `-<non-zero literal>`, else `_js_neg(a)` (J86) | numbers as doubles; `-0`; BigInts exactly (Numbers above) |
| `a * b`, `a / b`, `a % b` (J86) | `_js_mul(a, b)`, `_js_div(a, b)`, `_js_mod(a, b)` | Numbers above |
| `a + b` | `_js_num(...)` of `a + b` when both are known numbers, `a + b` when both known strings (`_js_cat(a, b)` when neither edge is a known-safe literal, J86), else `_js_add(a, b)` | string concatenation via `String()` when either side is a string (two surrogate halves meeting form one character); numbers as doubles; two BigInts exactly |
| `f(args)` (a module function or a local) | `f(args)` | |
| `new Map(entries?)`, `new Set(items?)` | `_JsMap(...)`, `_JsSet(...)` | insertion order; SameValueZero keys, so `true` and `1` are different keys and `1.0` and `1` the same; a `-0` key or item is stored as `0`, as JS stores `+0` (J90-RF2) |
| `/pattern/flags` (J86; ADLC DR, #48) | `_js_regexp_fresh(_JS_REP_<n>)`, `_JS_REP_<n> = _js_regexp_program_literal(<source>, <flags>)`, with a third argument, the pattern whose `\p{...}` are written out, when there is one (the J86 `_JS_RE_<n> = re.compile(<translated>, re.ASCII)` and `_JsGlobalRegExp` are retired) | flags `d g i m s u y`; every literal is a `_JsRegExp`, the fast path or the engine of *Dynamic RegExp* below decides how it matches, and `.test`, `.exec`, `lastIndex` and the properties answer as Node. A literal Node rejects is a compile-time syntax error; `v`, a `\p` under `u` that names what Node does not know and nesting past 256 groups are refused at compile time (*Refusals, as emitted*). The J86 whitelist grammar (`translate_regex`) now serves only the fast path and the `{n}` template |
| an arrow used as a value (J88-2): passed to a function or method (`exclusive(p, (held) => {...})`), a block-bodied callback, or bound by `let` | a nested `def _js_fnN(p=_JS_UNDEFINED, ..., *_)` emitted just before the statement, closing over the enclosing locals (`nonlocal` for each it assigns) | a JS function called with fewer arguments sees `undefined`, with more ignores them; inside a loop it follows R2.9 (accepted when it captures nothing, or only per-iteration `const` / `let` bindings) and inside a concise callback, whose lambda such a `def` could not see, the callback becomes a `def` itself, as it does where it assigns a name (J105-OC1; so a block-bodied callback may stand in another callback, and in a module's or a static field's initializer). ADLC B3 (#27): in a module-level `const` / `let` initializer (an object literal's member or an array element, exsorted's `ERROR_MESSAGES`) it is a module-level `def` written before the binding; it reads module bindings when it is called and may not assign a module-level `let` (as any closure). Calling it as a property (`o.f(x)`) stays refused: bind it first (`const f = o.f; f(x)`) |
| a module function named as a callback (J88-2, `rows.map(dumpsLine)`) | `lambda _js_a0=_JS_UNDEFINED, ..., *_: f(_js_a0, ...)` with as many arguments as `f` declares | JS binds the first N of `(item, index, array)` to a function of N parameters |
| `(params) => expr` **as a callback argument** of the methods below | `lambda params, *_: expr` | JS passes `(item, index, array)`; extra arguments are absorbed. J86: a parameter may be an array pattern of names, `([k]) => e` is `lambda _js_argN, *_: (lambda k: e)(*_js_destructure(_js_argN, 1))`. J105-GY2: an arrow whose parameters a lambda's head cannot bind (an object pattern, a nested pattern `([k, { v }]) => e`, an array rest, a default) is a nested `def` before the statement, unpacked as a function's parameters are; inside another callback, that callback is a `def` too |
| `as T`, `x!`, `satisfies T`, `<T>x`, `f<T>(...)`, generics, `readonly`, parameter and return annotations, `p?:` | erased (`p?:` becomes `p=_JS_UNDEFINED`); J87: a parameter annotation may give its function a typed body behind a guard (Types below) | a missing optional argument is `undefined` |

### Builtins

| Call | Lowering | Preserved |
|---|---|---|
| `Array.isArray(x)` | `_js_is_array(x)` | a `list` only |
| `Number.isNaN(x)` (J86) | `_js_number_is_nan(x)` | a number that is NaN; no coercion |
| `Number(x)`, `String(x)`, `BigInt(x)`, `parseInt(s, radix?)` (J86) | `_js_number`, `_js_str`, `_js_bigint`, `_js_parse_int` | ToNumeric / `String()` / StringToBigInt / parseInt's prefix grammar (JS whitespace, sign, `0x`); a parseInt past 2^53 in a radix V8 rounds approximately is outside the subset |
| `Math.floor`, `Math.abs`, `Math.max(...)`, `Math.min(...)` (J86) | `_js_floor`, `_js_abs`, `_js_max`, `_js_min` | NaN, the infinities and `-0` kept; any NaN argument makes max/min NaN; +0 beats -0 for max; no argument is -Infinity / Infinity; J87-3: a spread argument (`Math.min(...xs)`) only of a value proven a list |
| `Math.trunc(x)`, `Number.isFinite(x)` (J87-3) | `_js_trunc`, `_js_number_is_finite` | ToNumber then toward zero, NaN / the infinities / the sign of a zero kept (`Math.trunc(-0.5)` is `-0`); a number that is not NaN or an infinity, no coercion |
| `encodeURI(s)`, `encodeURIComponent(s)`, `decodeURI(s)`, `decodeURIComponent(s)` (J105-FM4, driver note 3) | `_js_encode_uri`, `_js_encode_uri_component`, `_js_decode_uri`, `_js_decode_uri_component` | ToString of the argument (none is `'undefined'`); encode keeps ASCII letters, digits and `-_.!~*'()` (encodeURI also `;/?:@&=+$,#`) and writes every other code point as the `%XX` of its UTF-8 bytes in upper-case hex; decode turns each `%XX` run spelling one UTF-8 code point into it (decodeURI keeps an escape of `;/?:@&=+$,#`); a lone surrogate, a bad escape, an overlong or truncated sequence, an encoded surrogate or a code point past U+10FFFF is `URIError: URI malformed`. Each is a value too (`_JS_V_ENCODEURI`, ...) |
| `AggregateError(errors, m)` with and without `new` (J105-FM4, driver note 3) | `_JsAggregateError`, a `_JsError` | `message` as Error's, `errors` a new array of what `errors` iterates (an array, a string, a Map, a Set); `undefined`, `null`, a number, a boolean or a plain object is V8's `TypeError: <x> is not iterable (cannot read property Symbol(Symbol.iterator))`; `instanceof AggregateError` / `Error` and `x.constructor` hold; the class is a value. A third argument is Error's options (`cause`) |
| `parseFloat(s)`, `isNaN(x)`, `isFinite(x)` (J105-VR1) | `_js_parse_float`, `_js_global_is_nan`, `_js_global_is_finite` | parseFloat: ToString, JS whitespace skipped, the longest decimal prefix (`'3.5px'`, `'.5'`, `'Infinityx'`; `'0x10'` is 0, `'-0'` is -0, `'1e1000'` is Infinity, no prefix NaN); isNaN / isFinite: ToNumber of the argument first (unlike `Number.isNaN` / `Number.isFinite`), a BigInt is a TypeError |
| `s.substring(a, b)`, `s.substr(a, n)`, `s.charAt(i)`, `s.trimStart()`, `s.trimEnd()` (J105-VR1) | `_js_m_substring`, `_js_m_substr`, `_js_m_charAt`, `_js_m_trimStart`, `_js_m_trimEnd` | by UTF-16 code unit (an astral character can be cut in two); substring clamps both bounds into 0..length (NaN and a negative bound are 0) and swaps them; substr's negative start counts from the end and its length is clamped; charAt out of range is `''`; trimStart / trimEnd use JS whitespace (U+FEFF and U+2028 are in it, U+180E is not) |
| `Math.ceil(x)`, `Math.pow(x, y)`, `Math.clz32(x)`, `Math.sign(x)`, `Math.random()` (J105-VR1) | `_js_ceil`, `_js_math_pow`, `_js_clz32`, `_js_sign`, `_js_random` | ceil: `Math.ceil(-0.5)` is -0; pow: `pow(NaN, 0)` is 1, `(+-1) ** +-Infinity` is NaN, `(-8) ** (1/3)` is NaN, `0 ** -1` is Infinity, `x ** 2` is `x * x` and `x ** 0.5` is `sqrt(x)` as V8 answers them, the rest is the platform's `pow` (probed equal to Node's on one platform only, see *Known limits*); clz32: ToUint32 then leading zero bits; sign keeps -0 and NaN; random: a double in [0, 1), nondeterministic (its proof compares properties) |
| `Math.sqrt cbrt hypot imul exp log log2 log10 sin cos tan atan atan2` and the constants `Math.PI`, `Math.E`, ... (J105-OC2) | `_math`, `_modern` | to the last bit of the Node of the same machine (arm64 and x64 variants); `sin` / `cos` / `tan` of 823,550 or more stop loudly |
| `Math.asin acos expm1 log1p sinh cosh tanh asinh acosh atanh` (J105-OC4) | `_math` | as above; not checked on a real x64 or Linux arm64 Node |
| every `Math` function with a call row, read as a value; `const { sqrt, max } = Math` (J105-OC4) | value rows | in a function or a module-level `const`. Refused: a module-level `let` / `var` pattern, a default in the pattern, `Math as any` |
| a static of `Math`, `Number`, `Object`, `String`, `Date` or `Array.isArray` given as a callback (J105-GF6) | its value row | called with all the arguments the builtin passes, as in Node; a parameter or local of the name wins. Loud: `Math?.max`, `Object.assign` in a `reduce` |
| `xs.toSorted toReversed toSpliced with findLast findLastIndex reduceRight` (J105-OC2) | method rows | loud on typed arrays, on arrays with holes, and the callback ones on a `Proxy` |
| `x.toPrecision(n)`, `Number.parseFloat`, `Object.groupBy`, `Map.groupBy`, the seven `Set` operations (`union` and family) (J105-OC2) | method and static rows | a `Set` operation with a set-like object stops loudly |
| `process.nextTick(f)` (J105-OC2) | `_async` | the tick runs before the promise job in a CommonJS module and after it in an ES module, as Node, once the module is past an `await`; at an ES module's top level, and where no loop will run, it stops loudly |
| `new Function(...)`, `Function(...)`, `eval(...)` (J105-VR2, the owner's eval-class ruling) | `_js_code_fn(...)` for `Function`, `_js_code_generation_disallowed(...)` for `eval` | NOTHING is evaluated: the arguments are (`Function` then converts each with ToString, in order), then an `EvalError` `Code generation from strings disallowed for this context` is thrown (catchable; `e instanceof Error`, `e.name`, `String(e)` as Node), as Node does under `--disallow-code-generation-from-strings`; any argument, none at all (`Function()`, `eval(42)`), the same. A warning `<path>:<line>:<col>: warning: uses ...: behaves as Node with code generation from strings disallowed` is printed at each site (exit status unchanged). J105-EV: `eval` and `Function` read as values (`_JS_CODE_EVAL`, `_JS_CODE_FUNCTION`; `globalThis.eval`, `globalThis.Function` are the same objects): a call or `new` of the value throws the same error (`Function`'s after ToString of each argument), and prints the same warning where the name is read. `f.constructor` of a function is `Function` (`===`), of an async, generator or async generator function that kind's own constructor (`AsyncFunction`, ...), whose call throws too; `Object.getPrototypeOf` of one is that kind's prototype. Refused: `new` of the `eval` value and `x instanceof F` with `F` a binding of `Function` (run-time stops), a spread argument in a direct call |
| `Error.captureStackTrace`, `.stackTraceLimit`, `.isError`, `.prototype` and any other member of a builtin Error constructor (J105-EV2) | `_js_get(_JS_V_ERROR, "...")`; a call `_js_call_member(...)` | the class holds them, a subclass inherits them and a program may write them; `captureStackTrace(e)` of an Error answers `undefined` (reading `e.stack` stays a loud stop); at run time refused: `captureStackTrace` of any other object, or of an Error whose `stack` the program defined or froze, a call of `prepareStackTrace` |
| `globalThis.__name` read and written (J105-EV2) | `_js_get(_JS_GLOBAL_THIS, "__name")`, `_js_put(...)` | a program's own global, `undefined` until written: no property of Node's global object has a name that begins with `__` but those of `Object.prototype`, which stay refused, as any other name does. Refused: the bare name `__name`, `in`, `delete`, `Object.keys`, `Object.defineProperty` on `globalThis` |
| `File` read as a value, `x instanceof File` (J105-EV2) | `_JS_FILE`, `_js_instanceof_builtin(x, "File")` | one function object (`===`, `typeof`, `.name`, `.length` 2); no value of the subset is a File, so the test is `false` (a Proxy's trap runs). Refused: `new File(...)`, a direct `File(...)`, `extends File`; at run time `new` of the value, `String(File)`, `Object.getPrototypeOf(File)`, `globalThis.File` |
| `Function('return this')` (J105-VR2, the fixed phrase, one space, one string literal, no other spelling), `globalThis` read as a value | `_js_function_return_this`, `_JS_GLOBAL_THIS` | the global object is ONE opaque value: it is `===` to itself, `typeof` is `"object"`, it can be bound, passed and returned (the harness prints it `<globalThis>`); a property read, `in`, `String()`, `JSON.stringify`, `Object.keys` of it is a run-time refusal (`crabpot: ... outside the subset`), because the attributes of the real global are the host's. Read off it (`_JS_GLOBAL_THIS_KEYS`; J105-VR3, J105-NGX, J105-G1X from J105-G1B): `crypto`, `process`, `console`, `navigator`, `global` / `globalThis` (itself), and `Object`, `Symbol`, `Map`, `Set`, `Date`, `DataView`, `Uint8Array`, `Buffer` (the very values the global names read as, so `global.Object === Object`), and `Promise` and `WeakMap` as builtin values (J105-G1X from J105-G1C: Node's name and length; `Promise.resolve`, `.reject`, `.all`, `.allSettled`, `.race` read off it; `new` of either runs its `new` row; calling `Promise` without `new` stops loudly, since V8's sentence differs from the `Constructor X requires 'new'` one; a `.then` job needs the event loop that only a module naming `Promise` gets, so a module that reaches promises only through `root.Promise` stops loudly at exit with its jobs unrun); `self` and `__core-js_shared__` are `undefined` (no such property in Node); `globalThis.String`, `.Number`, `.Boolean`, `.parseInt`, `.parseFloat`, `.isNaN` and `.isFinite`, written so, are the builtins, called or read, whatever the program binds to the bare name (J105-OC3); any other name stops loudly. A builtin constructor read through a value (`v.constructor`) answers `prototype` for `Object` (`Object.prototype`) and for `Number`, `String`, `Boolean`, `Array`, `Date`, `RegExp`, `Map`, `Set` (the prototype stand-in `X.prototype` reads as), and `instanceof` against it walks the value's chain (J105-G1X from J105-G1C). `Object`'s value also answers `create`, `defineProperty` and `getOwnPropertySymbols` (lodash-es `getNative(Object, 'create')`; `create` and `getOwnPropertySymbols` are the objects `Object.create` reads as). The phrase's answer is a function the lowering calls through a binding (`const f = Function('return this'); f()`); `Function('return this')()` in one expression is a call of the value (`_js_call_value`, J105-FM3; it was refused as a call of a computed callee). Each evaluation of the phrase makes a fresh function that accepts any arguments, as in Node (`Function('return this') === Function('return this')` is `false`). Any other string takes the eval-class rows |
| `Object.defineProperty(o, ...)`, `Object.setPrototypeOf(o, p)`, `o[sym] = v`, `o` a plain object that another compile unit made | the runtime's check | a unit makes a `dict` of a literal that no reflective write of its own can reach, so a second unit's reflective write on that object stops loudly (rule R, `an object created as a plain dict`), never a wrong answer (J105-G1F) |
| `Error(m, options)`, `TypeError(m)`, `RangeError(m)` (J105-VR2, the call form), `SyntaxError(m)`, `EvalError(m)`, `ReferenceError(m)`, `URIError(m)` with and without `new` | the class: `_JsError(m, options)`, `_JsTypeError`, `_JsRangeError`, `_JsSyntaxError`, `_JsEvalError`, `_JsReferenceError`, `_JsUriError` | the message is ToString of the argument (`null` is `'null'`, an array joins, `-0` is `'0'`), `undefined` or no argument is no message (`String(new TypeError())` is `TypeError`); `.name`, `.message`, `String(e)`, `e instanceof Error`, thrown and caught across functions as Node. `new Error`, `new TypeError` and `new RangeError` are the lowering's own (J86). J105-OC5: `{ cause }` in the second argument (also through `super(m, options)`) is an own, non-enumerable `e.cause`, there only when the options have one (`_js_cls_error_cause`: the error gets a side record); `console.log` of any Error and the `[cause]: ...` block Node adds to an uncaught one are not reproduced. Refused: `e.stack` (a run-time refusal: the host's text), `delete e.cause`, (J105-FM4: `e instanceof EvalError`, `ReferenceError` and `URIError` are the classes' own tests); `this.cause` in a class that extends `Error` and does not declare it is `_js_object_get(self, "cause")` (J105-OC9) |
| `console.log(...)`, `console.info(...)`, `console.debug(...)` (stdout), `console.error(...)`, `console.warn(...)` (stderr) (J105-VR2, J105-NG1) | `_js_console_log`, `_js_console_info`, `_js_console_debug`, `_js_console_error`, `_js_console_warn`; objects through the lazily loaded `_inspect` submodule | Node's `util.formatWithOptions`: a lone string as it is; `%s %d %i %f %j %o %O %c %%` as Node substitutes them; every other argument `util.inspect`ed with Node's defaults (depth 2, breakLength 80, compact 3, maxArrayLength 100, maxStringLength 10000): arrays (holes, more than six entries in columns, `... n more items`), plain and null-prototype objects (quoted keys, `<ref *1>` / `[Circular *1]`), class instances (`Foo { a: 1 }`), Map, Set, WeakMap / WeakSet (`<items unknown>`), RegExp, Date, match arrays; a spread argument is iterated as JS iterates it. In Node's colors when the stream is a terminal with more than 4 colors or `FORCE_COLOR` says so (Node's `getColorDepth`, ported); J105-NGX (NGR L4): an array of more than six entries is grouped by ICU 78.3's column widths (`_unidata`, generated by `scripts/gen-unidata.py` and proven equal to Node's over every code point; NFC after the first non-ASCII character); NGR L6: a RegExp in color is Node's `highlightRegExp`, ported (groups by depth, assertions, classes, escapes, quantifiers, alternation, flags). Run-time refusals, before anything of the call is printed: a function or class, an Error (its stack), a symbol-keyed property, a host object (`process.versions` / `.release` print as plain objects), `%o` of an object, `FORCE_COLOR` beside `NO_COLOR` (Node's start-up warning), colors on Windows |
| `console.dir(value, options)` (J105-NG1) | `_js_console_dir` | `util.inspect(value, { customInspect: false, ...options })` on stdout: `depth` (`null` / `Infinity` / `undefined` no limit), `breakLength`, `compact` (a whole number of at least 1), `maxArrayLength`, `maxStringLength`, `colors`; options that are a primitive, string or array add nothing (a spread of one); `showHidden`, `sorted`, `getters`, `numericSeparator` other than false, and options that are another object, are refused at run time |
| `console` as a value, `console.log` read as a value (J105-NG1) | `_JS_NODE_CONSOLE` | `typeof` `'object'`, `String` `[object console]`, `console && console.warn` truthy, a member read is the function the call runs; any other member is refused at run time. J105-G1C row 5: `console.log` / `.info` / `.debug` / `.error` / `.warn` `= fn` (events' tests capture a warning): every later call of that method, the static ones too, calls `fn` with `console` as `this` (`_console`'s `_JS_CONSOLE_OWN`), and a read answers `fn`; the original method assigned back ends it. Assigning `console.dir`, another member, or a value that is no function is refused at run time |
| `atob(s)`, `btoa(s)` (J105-VR2) | `_js_atob`, `_js_btoa` | ToString of the argument; `btoa` of a character above U+00FF (an astral character or a lone surrogate too) and `atob` of a character outside the alphabet, `=` before the end or more than two `=`, `=` with a length that is not a multiple of four (`Invalid character`) or a count of one more than a multiple of four without the `=` (`The string to be decoded is not correctly encoded.`) throw a `DOMException` named `InvalidCharacterError` (`code` 5, `constructor.name` `DOMException`, `e instanceof Error`); ASCII whitespace (space, tab, LF, FF, CR) is dropped by `atob`, leftover bits are dropped. `atob` was checked equal to Node on 24,000 random inputs. Refused: `e instanceof DOMException` |
| `JSON.parse(text)` (J87-3, one argument) | `_js_json_parse` | the JSON grammar exactly (CPython's strict decoder, the bare `NaN` / `Infinity` it accepts refused); numbers as JS numbers (`3000000.0` is the int `3000000`, a long integer rounds to the double, past the range is Infinity); a repeated key keeps its first position and its last value; `__proto__` an ordinary own key; a malformed text is a SyntaxError whose `message` is outside the subset (V8's wording is not reproduced) and whose Python text is CPython's decoder message; J88-2: a text nested past CPython's recursion limit is read by an iterative parser over the same grammar (`_js_json_parse_deep`, strings by `json.decoder.scanstring`), as V8 reads any depth |
| `JSON.parse(text, reviver)` (J105-OC2, J105-GF6) | the reviver row | `(k, v) =>`, bound two-parameter functions, `String` and `isNaN` answer as Node. Loud: a reviver that can see the third argument (a third parameter, a rest, `arguments`, a builtin that takes more than two, a class) or its own `this`, or that removes an array element |
| `Object.keys(o)`, `Object.entries(o)` (J86) | `_js_object_keys`, `_js_object_entries` | own enumerable keys in JS order (array indices ascending first); an instance's fields in definition order |
| `Object.hasOwn(o, k)`, `Object.fromEntries(entries)` (J87-3F); `Object.prototype.hasOwnProperty.call(o, k)` (ADLC B3, #27; `k` proven a string or a number, so the two's other conversion order is unseen; J105-TF1: any other `k` is `_js_has_own`, which converts the key first, an object key through its `toString`, so it runs before a nullish `o` throws, and a symbol key is never own) | `_js_object_has_own`, `_js_has_own`, `_js_object_from_entries` | an OWN property only, never what `Object.prototype` gives (J105-TF1: a compiled class instance owns its fields, what `Object.keys` lists; J105-TF1X: an Error owns `stack` always, `message` once passed or assigned and `cause` once its options passed one, besides its fields; a RegExp owns `lastIndex` only; a Map, Set or Date owns nothing; a function stays outside the subset, its own `name` / `length` / `prototype` waiting on the function model (job RF); `__proto__` is own when the object holds it; an array or a string owns its indices in range and `length`; a number, boolean or BigInt owns nothing; `null` / `undefined` throw TypeError); `fromEntries` of an array of `[key, value]` arrays, each key an own data property (CreateDataProperty, so `__proto__` is a key), a repeated key keeping its first position and its last value, a missing value `undefined`; any other receiver, iterable, entry or a non-primitive key is outside the subset J103-UX2 (row c): `Object.hasOwn(x, 'k')`, `x` a name and `'k'` a string literal, is `("k" in x if type(x) is dict else _js_object_has_own(x, "k"))`, the helper's own answer for a plain object, without the call |
| `Object.freeze(this)` (J86) | `_js_freeze(self)` | later writes raise JS's TypeError; freezing a plain object or array is outside the subset |
| `Object.getPrototypeOf(o)` (J86) | `_js_get_prototype_of(o)` | `Object.prototype` for a plain object, the class for an instance, a distinct stand-in for anything else. J105-G1X (G1R M1): a member read of a builtin's stand-in (`Object.getPrototypeOf([]).splice`) is `_js_member_stand_in`: `slice`, `splice`, `push` of `Array.prototype` are the values `Array.prototype.m` reads as, `typeof` of a method of `Array`, `String`, `Number`, `Boolean`, `Map`, `Set` or `RegExp`'s prototype is `function`, `length` of `Array.prototype` / `String.prototype` is 0, a key Node does not find there is `undefined`; any other member Node finds (another method as a value, `constructor`, an inherited `Object.prototype` name, a symbol) and every key of another stand-in stop loudly (`reading 'k' of Array.prototype is outside the subset`) |
| `String.fromCodePoint(...cps)` (J86) | `_js_from_code_point` | each an integer in 0..0x10FFFF, else RangeError; two halves passed separately form one character |
| `s.codePointAt(i)` (J86) | `_js_m_codePointAt` | UTF-16 position; a lead surrogate followed by a trail gives the astral code point, otherwise the unit; out of range is `undefined` |
| `s.indexOf(x, from?)`, `s.lastIndexOf(x, from?)` (J86) | `_js_m_indexOf`, `_js_m_lastIndexOf` | UTF-16 positions, `from` clamped as JS clamps it (a NaN `from` of lastIndexOf is +Infinity); strings only |
| `s.padStart(n, f?)`, `s.padEnd(n, f?)`, `s.repeat(n)` (J86) | `_js_m_padStart`, `_js_m_padEnd`, `_js_m_repeat` | length in UTF-16 units; the filler cut to fit; a negative or infinite count is RangeError |
| `s.toLowerCase()`, `s.toUpperCase()` (J86) | `_js_m_toLowerCase`, `_js_m_toUpperCase` | ASCII exactly; a non-ASCII string raises (CPython and V8 follow different Unicode versions); J88-2: `toLowerCase` of a non-ASCII string is `str.lower()` unless it holds one of the 55 code points whose mapping the two tables differ on, or U+03A3 (final sigma is contextual), which raise; J89-7: the 55 are mapped to Node 26.13's answer before `str.lower()`, and a U+03A3 raises only when its Final_Sigma walk (over CPython's Case_Ignorable) reaches a code point CPython has as `Cn`, or U+0295 / U+1171E, the only places the two tables classify a sigma context apart; J89-7b: nothing raises: a U+03A3 is lowered by the Final_Sigma walk itself, over Node's Case_Ignorable / Cased for the 307 code points CPython 3.11's table classifies apart (fewer on later versions) and CPython's own elsewhere, and the 55 are translated only when a precompiled class finds one; J105-PY2: the lowercase mapping, Case_Ignorable and Cased are Unicode 17.0's tables in `_unidata` (`scripts/gen-unidata.py`), so CPython 3.10 (Unicode 13.0) answers as Node too: the Final_Sigma walk reads the tables on every Python, and a Python whose Unicode is not 17.0 translates first the code points it lowers otherwise (`tests/dr_core_unicode.rs`: every code point against Node on 3.10, 3.12 and 3.15); J105-G1CXc: `toUpperCase` of a non-ASCII string is `str.upper()` with the case pairs newer than CPython's Unicode mapped first (`_unidata`'s `_js_unidata_upper`; `tests/g1cxc_lodash.rs`: every code point against Node) |
| `s.startsWith(p, i)`, `s.endsWith(p, e)` (J103-U6, B1a) | `_js_m_startsWith`, `_js_m_endsWith` | the position (end) ToIntegerOrInfinity (a BigInt throws JS's TypeError), clamped to [0, length] in UTF-16 units, the needle compared by unit from there (to there) |
| `Array.from(items, mapFn?)` (J103-UX2, audit B2e) | `_js_array_from` | an array, a string (by code point), a `Set` or a `Map` iterated as for-of iterates it; a plain object as an array-like (ToLength of `length`, each index key, a missing one `undefined`; past 2**32 - 1 V8's RangeError `Invalid array length`); a number, boolean or BigInt `[]`; `mapFn` is a callback as `.map`'s is (J103-UX3, review 2 M3): an inline arrow, or a module function by name called with as many of `(value, index)` as it declares, so a one-parameter function is called with one argument, as JS binds them; J105-FM2: a function expression, a function value by name (a parameter, a local: `_js_callback`, a loud stop on a non-function) and `String`/`Number`/`parseInt`/`parseFloat`/`isNaN`/`isFinite` by name are accepted too (*Functions as values*); any other form there is refused at compile time (`callback that is not an inline arrow function`); `null` / `undefined` items throw JS's TypeError (`... is not iterable ...`); any other value is outside the subset. A `Set` or `Map` the mapFn adds to is walked live, as for-of walks it (X6). `Uint16Array.from` stays refused: a list is not a typed array as a value (J105-VR3 makes `Uint8Array.from` and `Uint32Array.from` rows of their own, next row). The mapFn arrow is a hoisted function, so at module top level it is refused as every arrow value there outside a `const` / `let` initializer |
| `String.fromCharCode(...codes)` (J103-U6, B2a) | `_js_from_char_code` | ToUint16 of each (ToNumber; NaN and the infinities 0, a fraction truncated, modulo 2**16), one UTF-16 unit each: a lone surrogate stays one, a lead then a trail form one astral character; a BigInt throws JS's TypeError |
| `Number.isSafeInteger(x)`, `Object.is(a, b)` (J103-U6, B2b) | `_js_number_is_safe_integer`, `_js_object_is` | a number (never a bool or BigInt) that is an integer of magnitude at most 2**53 - 1; SameValue: `===` except that NaN is itself and -0 is not 0 |
| `Number.parseInt(s, radix?)` (J103-U6, B2c) | `_js_parse_int` | the global `parseInt` (the same function in JS); the radix ToInt32 (NaN 0, `16.9` 16, `2**32 + 16` 16) |
| `Math.fround(x)` (J103-U6, B2d) | `_js_fround` | the nearest float32 (ties to even, subnormals kept), as a double; past the float32 range an infinity; NaN and -0 kept |
| `a.unshift(...xs)` (J103-U6, B3) | `_js_m_unshift` | an array: the items in front, in order; the new length |
| `m.clear()` (J103-U6, B3) | `_js_m_clear` | a `Map` or `Set` emptied in place (a loop over it ends); `undefined` |
| `s.matchAll(re)` (J103-U6; ADLC DR, #48) | `_js_m_matchAll` | a `_JsRegExp` with `g`, or a string made `new RegExp(x, "g")`: every match array (`exec`'s, `index` and `input` included) over UTF-16 units (code points with `u`), lazily, from a copy that starts at the regex's `lastIndex`, the next search from the end of the last, one unit (one code point under `u`) further after an empty match; a regex without `g` throws JS's TypeError at the call; a stored iterator is consumed by `next()`, a for-of, a spread or `Array.from`, and `.length`, `[i]` and array methods on it refuse at run time |
| `s.replaceAll(a, b)` (J103-U6; ADLC DR, #48) | `_js_m_replaceAll` | every occurrence of a string `a`'s UTF-16 units, left to right, never overlapping (an empty `a` is every position, both ends), or every match of a regex `a`; a regex without `g` throws JS's TypeError; `b` is as for `replace` |
| `x.toExponential()` (J103-U6, B3: no digits argument) | `_js_m_toExponential` | the shortest digits that read back as `x` (those `repr` and `String(x)` write) as `d.ddde+N`; `-0` is `0e+0` |
| `s.trim()`, `s.endsWith(x)` (J88-2) | `_js_m_trim`, `_js_m_endsWith` | JS's WhiteSpace and LineTerminator (U+FEFF trimmed, U+001C-U+001F and U+0085 not: not `str.strip()`); by UTF-16 unit |
| `m.values()` (J88-2) | `_js_m_values` | a Map's values, a Set's items (ADLC B3, #27, X6: walked live as the loop runs, so an entry added meanwhile is visited) or an array's elements (a fresh list) |
| `m.keys()` (J89-4a) | `_js_m_keys` | a Map's keys, a Set's items (walked live, as `values`) or an array's indexes (a fresh list) |
| `a.forEach(cb)` (J89-4a) | `_js_m_forEach` | an array: `cb(item, index, a)` for each index below the length read at the start that is still present when reached (a pushed element is not visited, a popped one is skipped); answers `undefined`; a `thisArg` is refused (arity). A Map's `cb(value, key, m)` or a Set's `cb(item, item, s)` walks live as V8 does (ADLC B3, X5): an entry added meanwhile is visited, one deleted before it is reached is not, one deleted and added again is visited again at the end, `clear()` ends the walk |
| `a.copyWithin(t, s, e?)` (J89-4a) | `_js_m_copyWithin` | an array: each bound ToIntegerOrInfinity, a negative one from the end, clamped; the count the smaller of the source's and the target's room; an overlap copied as through a temporary; answers the array |
| `a.splice(i, n, ...xs)` (J89-4a) | `_js_m_splice(a, i, n, *xs)` | a spread argument proven a list (a string, a Map or anything unproven is refused) |
| `new Date(ms).toISOString()` (J88-2) | `_js_date_to_iso(ms)` | TimeClip then toward zero; `+YYYYYY` / `-YYYYYY` outside years 0-9999; a value past 8.64e15 or not finite is the RangeError `Invalid time value`; J105-DT1: a string, a Date or another object is `new Date(x)`'s (below) |
| `Date.now()` (J88-2) | `_js_now()` | whole milliseconds, `time.time_ns() // 1_000_000` |
| `new Date()`, `new Date(x)`, `new Date(y, m[, d, h, mi, s, ms])` (J105-DT1; rows `global.Date.new.now`, `global.Date.new`) | `_js_dt_new(...)` (the lazily loaded `_date` submodule) | a `_JsDate` (its time value, TimeClip'd); one argument: a Date's time value, a string through `Date.parse` (a local date-time in local time), anything else ToNumber; fields in local time (a year 0..99 is 1900 + year, months and days run over, a NaN field is an invalid Date, V8's year 1e6 and month 1e7 limits). Local time: `TZ=UTC`, or `TZ=America/New_York` for local years 1970..2037 (a gap moves forward, an overlap takes the earlier instant, as V8); any other zone, `TZ` unset or empty, or that zone outside the range is refused at run time. `docs/compiler/architecture.md`, "`_date`" |
| `Date()` called, `Date.UTC(...)` (J105-DT1; rows `global.Date.call`, `date.UTC`) | `_js_dt_call()`, `_js_dt_utc(...)` | `Date()` is the clock's `toString()`, arguments ignored; `Date.UTC` the fields in UTC (no argument is NaN), TimeClip'd |
| `d.getFullYear()` ... `.getMilliseconds()`, the `getUTC*` set, `.getTimezoneOffset()` (J105-DT1, rows J105-DT2 `method.get*`), `d.set<Part>(...)` / `setUTC<Part>(...)` with every optional argument, `.setTime(v)` (J105-DT2, rows `method.set*`), `.toUTCString()`, `.toDateString()`, `.toTimeString()`, `.toLocaleDateString()` / `.toLocaleTimeString()` / `.toLocaleString()` with no argument, `.toString()` (J105-DT2, rows `method.to*`) | `_js_m_<name>(d, ...)` (the `_date` submodule; `_js_m_toString(d)`) | the Date answers: local fields in `TZ` (NaN for an invalid Date); a setter changes the Date and answers the new time value (ToNumber of each argument in order, a field not given kept, overflow carried, a NaN argument or a time past TimeClip makes the Date invalid; on an invalid Date a setter stays NaN except `setFullYear`, which starts from time 0; local setters follow the DST rules of the constructor); `toString`/`toTimeString` print ICU's zone name (only UTC's and New York's two are held, any other is refused, never guessed); `toLocale*String` answer in en-US only, with no argument, and only when `LC_ALL`/`LC_MESSAGES`/`LANG` say `C`, `POSIX`, `en_US` or nothing (Node reads the locale from them): any other locale or an argument is refused at run time. A non-Date receiver is refused at run time unless it is a plain object holding a function of that name (the call runs it; a non-number or non-string answer is refused). `getYear`, `setYear`, `toGMTString`, `toLocale*String` with arguments and any property read are refused at run time. `new Date(x).getHours()` (a method called straight on `new Date(...)`) compiles through the rows |
| `x instanceof Date` (ADLC B3; J105-DT1), `Date` not a local or a compiled class | `_js_is_date(x)` | true for a `_JsDate` (no host value is lifted to one) |
| `new URL(input[, base])`, `URL.canParse(...)`, `URL.parse(...)`, `URL` / `URL.canParse` / `URL.parse` read as values, `new URLSearchParams(init)` (J105-NG2; rows of `url.toml`) | `_js_url_new(...)`, `_js_url_can_parse(...)`, `_js_url_parse(...)`, `_JS_URL`, `_js_url_params_new(...)` (the lazily loaded `_url` submodule) | the WHATWG URL Standard as Node 26.13.0's Ada answers it: every getter and setter (`href`, `origin`, `protocol`, `username`, `password`, `host`, `hostname`, `port`, `pathname`, `search`, `hash`, `searchParams`; `origin` and `searchParams` have no setter: Node's TypeError), `toString()`, `toJSON()`, `String(u)` and `JSON.stringify(u)`; errors `Invalid URL` (`code`, `input`, `base`), `ERR_MISSING_ARGS`. URLSearchParams from a string, pairs, a plain object, a Map or another URLSearchParams; `append`, `delete`, `get`, `getAll`, `has`, `set`, `sort`, `toString`, `forEach`, `keys`, `values`, `entries`, `size`, for-of, spread; a URL and its `searchParams` stay one. `x instanceof URL` / `URLSearchParams`. `docs/compiler/architecture.md`, "`_url`" |
| `x.getTime()`, `x.toISOString()` of any other receiver (ADLC B3), no compiled class declaring the method | `_js_date_method(x, "getTime")` | J105-DT1: a Date's own method (`toISOString` of an invalid Date is the RangeError `Invalid time value`); any other receiver is refused at run time (`TypeError: crabpot: .getTime() of dict is outside the subset (a Date value)`) |
| `x.valueOf()` (J105-DT1, row `method.valueOf`) | `_js_m_valueOf(x)` | a Date's time value; a number, string or boolean itself; any other receiver refused |
| a Date as a value (J105-DT1): `String(d)`, `` `${d}` ``, `d + x`, `d == x`; `+d`, `Number(d)`, `isNaN(d)`, `d < e`; `JSON.stringify(d)`; `typeof d`, `d === e` | `_js_str`, `_js_add`, `_js_loose_eq`; `_js_pos`, `_js_number`, `_js_global_is_nan`, `_js_lt`; `_js_json`; `_js_typeof`, `_js_strict_eq` | ToPrimitive: the string hint for the default (`toString`), the number hint (`valueOf`) for unary `+`, `Number`, `isNaN` and the comparisons; JSON is `toJSON` (the ISO string, `null` when invalid); `object`; identity. `d - e` of two `any` values is lowered as Python's own `-`, which the Date answers through `__sub__` / `__rsub__` (J105-DT2: ToNumeric of both, as `_js_sub`); `*`, `/`, `%`, unary `-`, `+` and the comparisons have their own helpers (`_js_mul`, ...) and read the Date's time value |
| `Object.assign(target, ...sources)` (J88-2) | `_js_object_assign` | each source's own enumerable keys [[Set]] on a plain object or an instance (an Error given a `code`); any source gives its own enumerable properties, each read then written in turn (an instance's fields, an array's or a string's indices, a proxy's through its traps; a number or a boolean none; a key gone by its turn is skipped; a typed array or a RegExp match is a run-time refusal: J105-GY5). J105-GY2: a spread argument, anywhere in the list, is iterated as JS iterates it (`Object.assign({}, ...xs, { k: 1 })`); no target at all, `null` or `undefined` is V8's TypeError; an array or a primitive as target is a run-time refusal |
| `new Uint8Array(...)`, `new Uint32Array(...)`, `Uint8Array.from` / `.of`, `Uint32Array.from` / `.of`, `new ArrayBuffer(n)`, `ArrayBuffer.isView(x)`, `new DataView(buffer, offset, length)`, `crypto` / `globalThis.crypto`, `crypto.getRandomValues(view)` (J105-VR3, C12a core) | `_js_bin_*`, `_JS_BIN_CRYPTO` (the lazily loaded `_binary` submodule) | as Node 26.13 answers them (`docs/compiler/architecture.md`, "`_binary`"; the rows and proofs in `dictionary/ecma/buffer.toml`): a typed array is a view of a fixed-length buffer, element writes convert by ToUint8 / ToUint32, `.length`, `.byteLength`, `.byteOffset`, `.buffer`, `.subarray` (shares), `.slice` (copies), `.set`, `.fill`, for-of, spread, `Array.from`, `String`, `JSON.stringify` (`{"0":1}`), `Object.keys`; a DataView's integer getters and setters with the endianness argument; `getRandomValues` fills from `os.urandom` (more than 65,536 bytes is `QuotaExceededError`). Every other typed-array method (`.map`, `.join`, `.indexOf`, ...), the float and BigInt DataView accessors, `console.log` / `structuredClone` / `Object.freeze` of one and `in` stop loudly at compile or run time |
| `Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms)` (J88-2) | `_js_sleep_ms(ms)` | the one spelling of a synchronous sleep (nothing can notify a fresh buffer); a wait that never ends is outside the subset; any other `Atomics.wait` is refused |
| `Buffer.from(x, encoding?)`, `Buffer.alloc(n, fill?, encoding?)`, `Buffer.allocUnsafe(n)`, `Buffer.allocUnsafeSlow(n)`, `Buffer.isBuffer(x)`, `buf.toString(encoding, start, end)`, `Buffer` / `Uint8Array` / `atob` / `btoa` read as values, `Uint8Array.fromBase64(s, options?)`, `u8.toBase64(options?)`, `new TextEncoder()` (`encode`, `encodeInto`), `new TextDecoder(label?, options?)` (`decode`) (J105-BY1, C12a binary data) | `_js_bin_buffer_*`, `_JsBinBuffer`, `_JsBinTextEncoder`, `_JsBinTextDecoder` (the `_binary` submodule) | as Node 26.13 answers them (`dictionary/ecma/buffer.toml`, `docs/compiler/dictionary.md` 5.4b4a): a Buffer is a `Uint8Array` view; utf8, utf16le / ucs2, latin1 / binary, ascii, hex, base64 and base64url, both ways, with Node's lenient decoding (invalid characters skipped, `=` stops, a lone last character dropped); `Buffer.from` copies a string, array, array-like or typed array and shares an `ArrayBuffer` (Node's RangeError words); Node's small-Buffer pool (offset, shared `.buffer`); Node's `ERR_*` errors with their codes. `Buffer.allocUnsafe(n, alignment)`, a fractional `allocUnsafe` size, a buffer over 2**28 bytes, a streaming `TextDecoder`, a WHATWG label other than utf-8 / utf-16le (a label outside WHATWG's table is Node's `ERR_ENCODING_NOT_SUPPORTED`), and `new Uint8Array(x)` or `new DataView(...)` through an imported binding stop loudly. J105-BYX: `buf.fill(value, offset, end)` reads its arguments as lib/buffer.js `_fill` (a string in its encoding, a view's bytes repeated, offset and end validated); `Buffer` / `Uint8Array` read as values answer their statics (`Buffer.poolSize`, `BYTES_PER_ELEMENT`, `name`, `length`, `B.from(...)` through an alias, `Buffer.from` read unbound; `Uint8Array.from` / `of` read unbound and called, `f?.(x)` too, throw V8's `undefined is not a constructor`), any other static stops loudly. J105-BYX (M1): `Uint8Array.fromBase64` is simdutf 7.7.0's decoder ported (`maximal_binary_length_from_base64` sizes the output, `base64_to_binary_safe` decodes the first `outlen / 3 * 4` characters as whole chunks, then the rest), so a text with both ASCII whitespace and `=` gets V8's value or `SyntaxError` |
| Buffers (J88-2) a host's adapter makes | `bytes` / `bytearray` / `memoryview` (`subarray`, sharing the bytes as Node's does) | `buf.length`, `buf[i]` (`undefined` out of range), `buf.toString('utf8' / 'hex')`, `buf.toString(encoding, start, end)` with lib/buffer.js's range rules (J105-BYX); a host's own `Buffer.from` / `Buffer.alloc` / `Buffer.allocUnsafe` adapter is selected before the core rows of the row above (`docs/compiler/dictionary.md` 4.1 point 2, ruling Q-BY-1 (a)); `Buffer.concat` only through the adapter seam |
| `s.charCodeAt(i)` (J89-2) | `_js_m_charCodeAt` | the UTF-16 code unit at `i` (half of an astral pair), NaN outside the string; `i` ToIntegerOrInfinity (missing or NaN is 0) |
| `s.match(re)` (J89-2; ADLC DR, #48: a regex literal or a `new RegExp` value) | `_js_m_match` | with `g`: `lastIndex` is set to 0, then every match's text over UTF-16 code units, each search from the end of the last and one unit (one code point under `u`) further after an empty match, `null` when none, `lastIndex` left at 0; without `g`: what `re.exec(s)` answers (`index`, `input`, `groups`, and `indices` under `d`); a sticky regex is matched at its `lastIndex` only. `s.replace(re, str)` with a `g` regex takes the same matches. Any other argument without a `Symbol.match` method is the source of a RegExp (J105-SZ2) |
| `x.toFixed(f)` (J89-2) | `_js_m_toFixed` | Number.prototype.toFixed: the integer nearest `x * 10**f` on x's EXACT binary value, the larger on a tie (so a tie rounds away from zero: `(0.0009765625).toFixed(9)` is `0.000976563`, where Python's `format` rounds half to even); `-0` is `0`; NaN, the infinities and `|x| >= 1e21` are the number's `String()`; `f` outside 0..100 is RangeError; a receiver that is not a number calls its own `toFixed` (J105-BIX); one with none (a BigInt, a string), whose Node TypeError is worded by the source text, is outside the subset |
| `buf.indexOf(byte, offset?)` (J89-2, a Buffer, `byte` a number) | `_js_m_indexOf` | `byte >>> 0` truncated to eight bits; the offset ToNumber (NaN or missing is 0), negative from the end, truncated toward zero |
| `k in m` (J89-2, `m` a Map or Set) | `_js_in` | false for every key but what `Map.prototype` / `Set.prototype` / `Object.prototype` hold (`'get' in m`, `'size' in m`), as JS's prototype chain answers |
| `s.replace(p, r)` (J86; ADLC DR, #48) | `_js_m_replace` | a string `p` replaces its first occurrence, a regex its first match, a `g` regex every match (empty matches as JS steps over them); `r` is a string, whose `$$ $& $\` $' $n $nn $<name>` patterns are expanded as GetSubstitution does, or a function called as `(match, ...captures, position, string[, groups])`; any other value goes through ToString. A class as `r` is refused at run time |
| `re.exec(s)` (J86) | `_js_m_exec` | `null` on no match; else an array of the match and groups (`undefined` for a group that did not take part) with `index` and `input` |
| `x.toString(radix?)` (J86; J103-U6, B1c: V8's RangeError sentence `toString() radix argument must be between 2 and 36`; J103-UX2: a fraction, and an integer past 2**53, in a radix other than 10 are V8's `DoubleToRadixCString` digits, `_js_double_to_radix`: they were refused) | `_js_m_toString` | an instance's own `toString`; `Error.prototype.toString` (`name: message`); a number (an integer up to 2**53 exactly, anything else as V8 writes it: zeros for the digits past 2**53, fraction digits while they tell the double apart, rounded half to even) or BigInt in radix 2..36 |
| `a.reverse()`, `a.pop()`, `a.filter(cb)` (J86) | `_js_m_reverse`, `_js_m_pop`, `_js_m_filter` | in place / `undefined` when empty / callback through ToBoolean |
| `a.splice(start, count?, ...items)`, `a.reduce(cb, init?)` (J87-3) | `_js_m_splice`, `_js_m_reduce` | in place, the removed elements returned, `start` / `count` clamped as JS clamps them; left to right over the length read at the start, JS's TypeError for an empty array with no initial value |
| `x.m(...)` for a method a compiled class declares (J86) | `_js_invoke(x, "m", ...)`; when a builtin above has the same name, `_js_dispatch(x, "m", _js_m_m, ...)` | the receiver decides, as JS's prototype lookup does: an instance runs its own method, anything else the builtin; with no builtin of the name, the function any other receiver holds there (a plain object, a proxy, an instance of another class; J105-OC7), with JS's `this` and arguments. No function there, or a call with arguments whose member a getter or a `get` trap answers (JS runs it before the arguments), is a loud stop |
| `x.m(...)` an argument of which itself assigns, updates or deletes a member `m` of any object, also in a function called on the spot (J105-OC8) | `_js_call_member(x, "m", "x.m", 1)(...)`, which reads the member before the arguments run, as JS does; for a builtin's name, only where `x` is an object of the program at run time | with a builtin's name, a receiver that is neither a name nor proven a builtin is refused (`a call whose argument writes the called member`). A member that a function called by name writes is not seen: the call runs the new one |
| `x.m(...)` of a builtin method `m` that an object of the compile may declare itself (`{ toString(k) {...} }`, `o.toString = f`, `[K]: f`, `[o.toString] = [f]`, `Object.defineProperty`, `Reflect.set`, `Object.fromEntries`, a key of a constant text given to `JSON.parse`; J105-LM7c, J105-LMF6), whatever the property holds, `x` not proven a primitive, an array or a Map, where the builtin's helper would call the object's function with other arguments than the call passed or not at all (`toString(16)`, `hasOwnProperty`, `propertyIsEnumerable`, `call`, `apply`, `bind`, `set(k)`, more arguments than the row takes) | `(_js_call_member(x, "m", "x.m", 1)(...) if isinstance(x, dict) else _js_m_m(x, ...))`; for a name of `Object.prototype` the test is `("m" in x if type(x) is dict else isinstance(x, dict))`, so a plain object without its own costs no read (J105-LMF6b); a receiver that is no name is bound by the test's first read (`isinstance(_js_o1 := <v>, dict)`); where the arguments are long or no `:=` may stand, `(lambda _js_o: _js_call_member(_js_o, "m", "x.m", 1) if <test> else lambda *_js_a: _js_m_m(_js_o, *_js_a))(x)(...)` | the receiver decides at run time. A write through a key not known (`o[k] = f`, `k` neither a number nor a `const` string) may be any name, so every such call of the compile asks (`lower/object_names.rs`, `lower/object_methods.rs`). A name such a write gives may also be an instance's or a function's (`o.has = f` on an instance; `this[k] = f`): where the helper takes calls it does not hand on (`has`, `set`, `delete`), the test goes on `or (isinstance(x, _JsObject) or callable(x)) and _js_object_has_own(x, "m")` (J105-LMX3). `JSON.parse` of a text not written there declares the names of `Object.prototype`, the only ones a parsed object answers wrongly. Not seen: a property of an object made outside the compile |
| `x.m(...)` of any builtin method `m` that an object of the compile is given as a function (`{ test: (s) => ... }`, `o.test = f`; J105-OC3) | the test of the row above, also where the builtin's helper would stop at any object (`.test() on dict`) | `x`'s own function is called with every argument passed, a `thisArg` included; a callback slot takes any value (`_js_callback(v)` for the builtin alone, J105-OC1), and an arrow in it is `lambda p=_JS_UNDEFINED, *_: ...`, since the object's or class's own function may keep it and call it with none |
| `x.m(...)` above a function-local class that declares `m` (J105-LM7c) | `_js_dispatch` for a builtin's name, else `_js_invoke` when the receiver's class declares `m` and `_js_call_member` for anything else | as JS: where the class stands in the module does not matter, nor for a builtin's name in which module (J105-OC3) |
| `x.m(...)` as above, `x` proven an array (J105-TF2 row 2), for ANY builtin method row whose name a compiled class declares (`shift`, `concat`, `indexOf`, `join`, `map`, `filter`, `slice`, `includes`, `reverse`, ...) | `_js_m_m(x, ...)`, the builtin's helper with no `_js_dispatch`: no class instance is an array. The answer then carries the row's return fact as any builtin call's does, so later reads of it take their proven forms (`len(w)`, `_js_list_at(w, 1)`). The proof is a fresh array, a local or imported callee whose every return is one (`export_rets`), an `Array.isArray` narrowing, a match array; only where the arguments fit the builtin's arity (the dispatch drops extra ones). A string, number or `Map` receiver keeps the dispatch until the owner rules on a narrow G6 class for the lines it would move | the dispatch as above |
| `Number.isInteger(x)` | `_js_number_is_integer(x)` | `3.0` is an integer; `True` is not (not a number); an int past the double range is not (it is Infinity in JS) |
| `JSON.stringify(x, replacer, space)` (J88-2) | `_js_json_stringify_with(x, replacer, space)` | SerializeJSONProperty in ECMA-262 order: a function replacer called `(key, value)` on every value, the root under `""`, before the type is read; `space` a count (at most 10) or a string (its first 10 units); `"key": value` and one value per line when indented, `[]` / `{}` when empty; a cycle is JS's TypeError; an array-of-keys replacer and nesting past the recursion limit are outside the subset. A function replacer's `this` is the holder, and class instances work with a replacer or an indent (J105-OC4); `delete` on an instance stops loudly. A cycle is the `TypeError` with and without an indent (J105-GF6), without V8's detail lines |
| `JSON.stringify(x)` (one argument) | `_js_json_stringify(x)` | byte for byte: compact, non-ASCII unescaped, lone surrogates and control characters `\u00xx`, integral floats as `3`, `1e21` as `1e+21`, an int beyond 2^53 as the double it rounds to, non-finite as `null`, `undefined` members skipped (`null` in arrays), object keys in JS own-property order (array-index keys ascending first, then insertion order) |
| `m.has(k)`, `m.get(k)`, `m.set(k, v)` | `_js_m_has` / `_js_m_get` / `_js_m_set` | `Map`; `get` of a missing key is `undefined`; `set` keeps the original position |
| `buf.equals(other)` (J90-3) | `_js_m_equals` | two Buffers (`bytes`, `bytearray`, a `memoryview`): whether they hold the same bytes; a second argument that is not one is outside the subset; `equals` joins `JS_METHOD_NAMES` (read as a value it is refused) |
| `buf.toString('base64')` (J90-3) | `_js_buffer_to_string` | RFC 4648 with `=` padding, Node's `base64` encoder; `utf8`, `latin1` and `hex` as before |
| `m.delete(k)` (J90-2) | `_js_m_delete` | a `Map` or a `Set`: whether the key was there; a later `set` of it appends at the end; anything else raises at run time (`.delete() on <type> is outside the subset`). An iteration of the same Map or Set skips an entry deleted before it is reached (Known limits) |
| `s.has(x)`, `s.add(x)` | `_js_m_has` / `_js_m_add` | `Set` |
| `a.every(cb)`, `a.some(cb)` | `_js_m_every` / `_js_m_some` | callback result through ToBoolean |
| `a.find(cb)` | `_js_m_find` | no match is `undefined`, never `None` |
| `a.map(cb)` | `_js_m_map` | |
| `a.push(...xs)` | `_js_m_push` | returns the new length; J86: a spread argument (`a.push(...b)`) iterates `b` |
| `a.slice(start?, end?)` | `_js_m_slice` | negative and out-of-range bounds clamp as in JS; J86: on a string, by UTF-16 unit |
| `a.join(sep?)` | `_js_m_join` | default `,`; `null`/`undefined` elements join as empty; J86: two surrogate halves that meet form one character |
| `a.sort(cmp?)` | `_js_m_sort` | in place, returns the array, **stable**; with a comparator, the sign of the ToNumber of its answer orders (NaN is 0; J105-BIX: a BigInt answer is V8's TypeError `Cannot convert a BigInt value to a number`, a numeric string orders); without one, by `String()` in UTF-16 code-unit order; `undefined` last; J87-3: the comparator may be an adapter function named directly (`names.sort(cmpCodepoint)`), which `_js_m_sort` calls with the two values JS passes |
| `a.entries()` | `_js_m_entries` | `[index, item]` pairs (a `Map` gives `[key, value]`) |
| `s.includes(x)`, `a.includes(x)` | `_js_m_includes` | substring (J86: by UTF-16 unit); array membership by SameValueZero |
| `s.startsWith(p)` | `_js_m_startsWith` | J86: by UTF-16 unit |
| `s.split(sep)` (string separator) | `_js_m_split` | J86: by UTF-16 unit, so `""` splits into code units. J105-TF1: `s.split(undefined)` is `[s]`; any other non-string separator is its ToString; `s.split(sep, limit)` (row `method.split.limit`, helper `_js_split_limit`, so the one-argument helper pays nothing for it) takes the limit through ToUint32 (`-1` is 2**32 - 1, `0`, NaN and 2**32 answer `[]`, a fraction truncates), converted before the separator, and keeps the first `limit` parts. J105-TF1X: a receiver that is not a string calls its own `split` (Node's TypeError for `null` / `undefined`; one with no `split` of its own stays refused) |
| `s.split(re)` (a regex, J89-5c) | `_js_m_split` -> `_js_split_regex` | ECMA-262's `RegExp.prototype[@@split]` with no limit, over UTF-16 code units: the splitter tried at each position from the end of the last piece; an empty match where the last piece ended moves on one unit, a match starting at the end is never taken; each capture group joins the result after its piece (`undefined` when it took no part); `''` is `[]` when the splitter matches it, else `['']`; a `g` flag changes nothing. J105-TF1: a limit keeps the first `limit` parts, each capture counted as a part, as the spec's loop stops (it was refused at compile time, ADLC DR, #48: on a `_JsRegExp`, without `y` it is V8's plain search while the regex's own `lastIndex` is an integer in 0..2^31-1 and the sticky splitter otherwise; *Dynamic RegExp* below) |
| `xs.concat(...items)`, `s.concat(...items)` (J105-TF1, rows `method.concat`, `method.concat.array`, `method.concat.string`) | `_js_m_concat` | an array: a fresh array of its elements, then each array argument's elements (one level; no value of the subset carries `Symbol.isConcatSpreadable`), any other argument one element (`undefined`, `null`, a string, an array-like object); `a.concat(b)` of two plain lists is `a + b`; a string appends each argument's ToString; `null` / `undefined` receiver: Node's TypeError for the read; any other receiver's own `concat` is called. An array operand with holes left keeps them at their new indices (J105-TF1X: the answer is then an array with holes, `_js_concat_holey`). Refused at run time: a receiver with no `concat` of its own (Node's `x.concat is not a function` names the source text). A proven array receiver answers a list (its type fact); a receiver not proven an array or a string answers no fact |
| `xs.shift()` (J105-TF1, row `method.shift`) | `_js_m_shift` | the first element removed and answered, `undefined` for an empty array; holes move down with the elements; a frozen array is Node's TypeError at its first write (`length` for an empty one, deleting index 0 for one element, else index 0 read only); `null` / `undefined`: Node's TypeError for the read; any other receiver's own `shift` is called, none is refused at run time |
| `s.includes(x, pos)`, `xs.includes(x, from)` (J105-TF1, row `method.includes.position`) | `_js_includes_from` (one argument: `_js_m_includes`) | the string form clamps ToIntegerOrInfinity of the position to the string (an empty needle is found at any start); a RegExp argument of `includes`, `startsWith` or `endsWith` is Node's TypeError (it was searched for as its text); the array form answers false for an empty array before converting the position, +Infinity is false, a negative position counts from the end, SameValueZero finds NaN. J105-TF1X: a receiver that is not a string, array or Buffer calls its own `includes` (one or two arguments; Node's TypeError for `null` / `undefined`); a typed array's `includes` stays refused (job BY) |
| `re.test(s)` | `_js_m_test` | `_js_regexp_test` on a `_JsRegExp` (ADLC DR, #48: the engine, or the fast path where one applies; `lastIndex` as ECMA-262 `RegExpBuiltinExec` reads and writes it) over `String(s)` as UTF-16 code units, each astral character two units |

A method above called on a receiver of the wrong runtime type raises
`TypeError("crabpot: .<method>() on <type> is outside the subset")` instead of guessing.

## Types: proven facts and the fast paths they take (J87, #316)

crabpot uses the types the TypeScript declares only where the compiler can PROVE what the Python
value is, and lowers a construct to cheaper exact Python only under that proof; anywhere the proof
fails, the J85/J86 lowering above (the JS-semantics helper) is what runs. Every fast path below is
pinned twice in `tests/types.rs` (taken where proven, not taken where the proof fails), and the
probe runs under Python against Node's output for the same source.

**Mechanism.** oxc (exact-pinned) parses and gives the AST; it has no type checker, and its
semantic crate would only give scopes and symbols, which `src/lower.rs` already computes. `tsc`'s
checker would give declared types, but they are not proofs of a Python value (`any`, `as`, `!`,
`JSON.parse`, bivariant parameters, adapters) and would put Node into every compile. So crabpot
infers locally (`src/types.rs`): facts come from what the compiler itself controls, and are found
by a **greatest fixpoint** over the module. `lib.rs` lowers the module, collects what each round
observed (every binding's value, every function's returns, every call site, every use of a frozen
constant), and lowers again under those facts until a round observes exactly what it assumed.
The first round assumes everything ("optimistic"); every later round can only take a fact away or
add a guarded entry or an escape, so it ends (it is refused after 64 rounds). At the fixpoint every
fact was re-proved by every assignment, return and call site of the final lowering. An optimistic
fact still standing there belongs to a value no code ever produces (a function that never
returns), so nothing reads it.

**What is a fact.** A fact is a property of the Python value:

| Fact | The value | Proved by |
|---|---|---|
| `str` | `type(v) is str` | a string literal or template; `+` of two strings; `typeof`; a method whose result is always a string (`join`, `slice` of a string, ...); a `string` parameter in a typed body; a narrowing |
| `num` | a plain `int` within +-2^53, or a `float` (what `_js_num` leaves unchanged) | a number literal; `+ - * / %` of two numbers (rounded by `_js_num`); `.length` of a proven string or list; `indexOf`; `Math.*`; a `number` parameter in a typed body |
| `f64` (J89-3) | `type(v) is float` (so also `num`) | a literal Python spells as a float (`0.75`, `1e+21`, `-0.0`) and its negation (`-0.5`, J105-FX1); a Float64Array element read in a proven loop copy; `+ - * /` of two proven numbers one of which is a float |
| `bool` | `type(v) is bool` | a comparison, `!`, a method or builtin that always returns a boolean; a `boolean` parameter in a typed body |
| `list` | a Python `list` | an array literal; `split`, `map`, `filter`, `sort`, `reverse`, `entries`; an array or tuple parameter in a typed body |
| `map` (J91-1) | `type(v) is _JsMap` | `new Map(...)` of the builtin; `new Map(Object.entries(x))` |
| `set` (J105-LM8b) | `type(v) is _JsSet` | `new Set(...)` of the builtin |
| `int` (J91-1) | `type(v) is int` within +-2^53 (so also `num`) | a whole literal below 2^53 and its negation; `+` / `-` of two indices; a counted loop's update |
| `idx` (J91-1) | `type(v) is int` in `[0, 2^52]` (so also `int`) | a whole literal in that range; `.length` of a proven list or string (no one object holds 2^52 items or UTF-16 units); a proven list's `push`; a counted loop's variable in its body (rules.md, *J91-1 rules*) |
| `match` | `None` or a match array (element 0 the matched `str`) | `.exec` |
| tuple | a FRESH array of exactly n items with these facts | an array literal; a function every return of which is one; a `const` whose every read is a literal index or a nullish or truthiness test (so nothing else can hold, and mutate, it) |
| elements | what every element (or property value) is | a non-exported module `const` bound to an array or object literal whose every use is a destructuring `for-of` (arrays) or a member read (objects): a **frozen** constant; any other use escapes it |
| "X or undefined" | X whenever not nullish | an index into a proven string (`str` or `undefined`); a property of a frozen object |
| `big` (J103-U2) | `type(v) is _JsBigInt` (so also `bigint`) | a BigInt literal; `BigInt(x)` of a proven number (`_js_bigint` answers a fresh `_JsBigInt` or raises); `+` of two `bigint` values (`_js_add` answers a fresh one) |
| `bigint` (J103-U2) | `isinstance(v, _JsBigInt)` (a subclass too) | `typeof x === 'bigint'` (a narrowing); `big` |
| `dict` (J103-U3) | `type(v) is dict` (a plain object; not a subclass, a mapping or a `_JsMap`) | an object literal; a function or hoisted callback every return of which is one; `.map` with such a callback; `type(x) is dict` in the split below; a `const y = x` of a proven `x` |
| `finite` (J103-U3) | a number `Number.isFinite` is true of (with the number facts it is met with) | `Number.isFinite(x)` true (a narrowing) |

A binding (a `const`, `let`, parameter, loop or destructured name) holds the meet of every value
any assignment gives it, met over the whole function (flow-insensitive), and keeps only the flags:
an array it holds may be mutated later, so no tuple or element fact survives a binding (except the
two `const` cases above). **Narrowing** is the one flow-sensitive rule, and only on a `const`
(local or module, never reassigned): after `if (<test>) <exits>` for the rest of the block, inside
`if (<test>)` for the consequent and in a plain `else`, a test that rules out `null` and
`undefined` (`x === undefined` when `x` is never `null`, `x == null`, `!x`, `x`), that compares
`x === '<string literal>'`, or `typeof x === 'string'` / `'boolean'` / `'bigint'` (and `&&` / `||`
of such tests) narrows `x` to what it is there; J103-U2: also inside the consequent of an `else if`,
by that test. A number literal does not narrow: `===` compares numbers as doubles, so an int past
2^53 can equal one.

**`typeof x === 'number'` splits (J103-U2).** The test proves no fact (`_js_is_number` also admits
an int past 2^53 and int and float subclasses), so the code it guards is lowered three times, `x` a
local binding nothing assigns:

```python
if type(x) is int and -9007199254740992 <= x <= 9007199254740992:   # x: int (a safe int)
    <N>
elif type(x) is float:                                              # x: f64
    <N>
elif _js_is_number(x):                                              # as before
    <N>
else:
    <the other branch>
```

`N` is the consequent of `if (typeof x === 'number')`, the `else` of `if (typeof x !== 'number')`,
or the rest of the block after `if (typeof x !== 'number') <leaves>` (a `return`, `throw`,
`continue` or `break`; not directly in a `switch` case). Each test implies the next, a `bool` fails
`type(x) is int`, so exactly the values the guard admitted run `N`, each copy under the facts its
test checked. Not split (the lowering above, once): a guard inside `&&` / `||` or an expression,
one in an `else if`, a binding something assigns, a binding already proven an `int` or `f64`, and a
region of more than 40 statements (nested ones counted; the code-size guard).

**`typeof x === 'object'` splits on `type(x) is dict` (J103-U3).** A test holding the term
`typeof x === 'object'` that decides every `dict` the same way (`x !== null`, `!Array.isArray(x)`
and `!`, `&&`, `||` of such terms) lowers the branch a `dict` takes first under
`if type(x) is dict:` (`x`: `dict`), then the statement as before (`if` becomes `elif`), in U2's
three positions; a `dict` subclass, another mapping and a `_JsMap` run the general copy. A copy
that would read nothing by name is not emitted. A proven `dict` reads `o.k` as
`(o["k"] if "k" in o else _JS_UNDEFINED)`, except a name `Object.prototype` holds.

**Typed bodies and the guarded entry.** A module function whose parameters carry an annotation
the guard can check (`string` and string-literal unions, `number` and numeric literals,
`boolean`, arrays and tuples, `readonly` of those, aliases of these) gets a typed body in which
those parameters hold their facts. A call whose arguments prove them calls the typed body. When
anything else can reach the function (it is exported, read as a value, or called with an argument
a call site cannot prove), the function's own name is a guarded entry:

```python
def _scan_quoted(front, pos, quote):
    if type(front) is str and _js_is_double(pos) and type(quote) is str:
        return _scan_quoted__typed(front, pos, quote)
    <the untyped body: the J86 lowering>
```

so a Python caller, an adapter or `JSON.parse` data with any value runs the untyped body and gets
JS's answer for it (`tests/types.rs` calls an exported function with an array where its
annotation says `string`). Optional and defaulted parameters are not guarded. Class methods,
constructors and closures have untyped bodies only. A call into another compiled module goes
through that module's guarded entry, and its result proves nothing. The typed body's name is
`_<name>__typed` when available. If two typed implementations or a module-level source binding
would claim that name, a deterministic private implementation name is allocated instead. Actual
source identifiers that fold to the same Python name still cause a refusal; the generated name
is not a public API.

**Not proof**, anywhere: `any`, `unknown`, `as`, `!`, `satisfies`, a return-type annotation, a
union the path does not cover, and any value from `JSON.parse`, an adapter or another module.
J87-3 dropped the J85 rule that a call of a function annotated `: boolean` is a known bool: what a
call proves is what every `return` of the body proved (the fixpoint's return facts), so
`function isIt(x: any): boolean { return x; }` is tested with JS truthiness (`tests/types.rs`,
`a_boolean_return_annotation_is_not_proof`; it changed one line of the committed `factfile.py`,
where `value.truthy` had been trusted).

**The fast paths.** Each is exact for the receiver and argument facts it requires and takes the
general helper otherwise; each helper in `python/crabpot/runtime.py` returns exactly what the general helper
returns for that receiver and falls back to it for any argument its own fast case does not cover
(`proven_receiver_helpers_answer_as_the_general_helpers` fuzzes every pair; a helper mutant turns
it red).

| Construct | Proven | Lowering | Otherwise |
|---|---|---|---|
| `a === b` | both `str` (or one), both `num`, both `bool` | `a == b` | `_js_strict_eq` |
| `a + b`, `a - b`, `<` ... | both `num` | `_js_num(a + b)`, `a < b` (J85 rule, now reached through facts) | `_js_add`, `_js_lt` ... |
| `x.length` | `str` / `list` | `_js_str_len(x)` / `len(x)` | `_js_len` |
| `x[i]` | `str` / `list` | `_js_str_at(x, i)` / `_js_list_at(x, i)` | `_js_get` |
| `x[k]`, `k` a literal | a fresh tuple of more than `k` items | `x[k]` | as above |
| `xs.push(v)` | `list` | `xs.append(v)` as a statement, else `_js_m_push(xs, v)` | `_js_dispatch(...)` / `_js_m_push` |
| `xs.includes(s)` | `list` and `str`, one side pure | `s in xs` (no runtime value but a `str` equals one) | `_js_m_includes` |
| `s.includes(t)`, `s.startsWith(t)` | both `str` | `_js_str_includes`, `_js_str_starts_with` | `_js_m_*` |
| `s.indexOf(t, p?)` | `str`, `t` a `str` | `_js_str_index_of` | `_js_m_indexOf` |
| `s.slice(a?, b?)` | `str` | `_js_str_slice` | `_js_m_slice` |
| `xs.join(sep?)` | `list`, `sep` a `str` | `_js_list_join` (`str.join`, which refuses all but `str` elements, then the general join) | `_js_m_join` |
| truthiness, `!s` | `str` | `s != ""` | `_js_truthy` |
| `const [a, b] = e` | `e` a fresh tuple of exactly that length | `a, b = e` | `_js_destructure` |
| `for (const [a, b] of T)` | `T` frozen, rows of exactly that length | `for a, b in T:` | `_js_get(row, i)` |
| `a + b`, `a - b`, `a * b` (J89-3) | both `num`, one `f64` | the native operator (IEEE-754; an int within 2^53 converts exactly), a `float` | `_js_num(a + b)`, `_js_mul` ... |
| `Number.isFinite(x)` (J103-U2) | `int` and pure / `f64` | `True` / `_js_math.isfinite(x)` | `_js_number_is_finite` |
| `Number.isInteger(x)` (J103-U2) | `int` and pure | `True` | `_js_number_is_integer` (the J90-P3 inline test for a name) |
| `Math.trunc(x)` (J103-U2) | `int` | `x` | `_js_trunc` |
| `BigInt(x)` (J103-U2) | `int` / `num` | `_JsBigInt(x)` / `_js_bigint(x)`, either `big` | `_js_bigint` (proves nothing: a BigInt argument comes back as it is) |
| `a + b` (J103-U2) | both `big` / both `bigint` | `_JsBigInt(a.value + b.value)` (`.value` of `_JsBigInt(<name or integer>)` is that operand) / `_js_add(a, b)`, `big` either way | `_js_add` |
| `o.k`, `o["k"]` (J103-U3) | `o`: `dict`, `k` not one of `_JS_OBJECT_PROTO_NAMES` | `(o["k"] if "k" in o else _JS_UNDEFINED)` (a name), `<o>.get("k", _JS_UNDEFINED)` | `_js_get` |
| `BigInt(Math.trunc(x))` (J103-U3) | `x` a name, `f64` and `finite` | `_JsBigInt(int(x))`, `big` | `_js_bigint(_js_trunc(x))` |
| `a / b` (J89-3) | both `num`, one `f64` | `a / b if b else _js_div(a, b)` (a name or literal `b`), else `_js_fdiv(a, b)`: Python's `/` but a zero divisor's JS answer | `_js_div` |
| `return v`, an arrow's body `v` (J105-FX1) | `v` `f64` (not a literal), in a body a Python caller may run (not a typed twin, nor the one typed body of a function only proven compiled calls reach) | `_js_double_out(v)`: the int-when-exact spelling every general helper answers (`86400000 * y` is `31557600000`, not `31557600000.0`), a `num` that is no longer `f64`; a guarded entry hands back its typed body's `f64` answer the same way. Inside the function, and in a typed twin, the float stands, so the arithmetic and its loops are unchanged | the float as it is |
| a guarded entry's `return f__typed(...)` (J105-FX2 row 2) | the typed body's answer is a `num` not proven `int` (an accumulator `let s = 0; ... s += a[i] * b[i]`), or is proven nothing in a function declared `: number` | `return _js_ret if type(_js_ret := f__typed(...)) is not float else _js_double_out(_js_ret)` (an answer proven `f64` keeps FX1's `return _js_double_out(f__typed(...))`): once per call of the entry, an int costing one `type` test, so a Python caller reads `6616750`, not `6616750.0`; the typed body and its loops are unchanged, and a typed body that calls another typed body reads its float as it is. An entry whose body is the typed body line for line still collapses into one body (J90-P2) | the twin's answer as it is |
| `return f__typed(...)` in a body a Python caller runs (J105-FX2 row 3) | a direct call of a typed body proven by its arguments, whose answer is as in the row above (`return parse(value)` in `ms`) | the same inline hand-back as the guarded entry: `ms('1y')` is `31557600000`, not `31557600000.0` | the call as it is |
| an array literal's element, an object literal's value, a `map` callback's element written inline (J105-FX2 row 3) | proven `f64`, in a body a Python caller may run | `_js_double_out(v)`, as FX1's `return v`: `[z + 0.5]` is `[1]`, `{ a: z * 4 }` is `{'a': 1}`, and a split form's `[1, 2].map((k) => k + v)` answers its general twin's `[1, 2]` | the float as it is |
| `_js_num(v)` (J105-FX2 row 3) | `v` an integral float within +-2^53, not -0 | that int, as every other general helper answers: `parseFloat('0.5') + parseFloat('0.5')` (`_js_num(a + b)`) is `1`, and `parseFloat` answers `returns = "number"` | the float (a non-integral one, -0, NaN, +-Infinity) or the int as before |
| a `return`, an arrow's body, a `yield`, an array literal's element, an object literal's value, a `map` callback's element written inline (J105-FX3, the wide wrap) | `v` may be an integral float, not proven `f64`: a read of a binding some assignment binds to a proven float or to one of the next two (`s += 0.5`, `t = _js_add(a, b)`), a `_js_add(a, b)` neither operand of which is proven anything but a number (`(a: number, b: number): number => a + b` in a nested arrow, whose float+float fast path answers the native sum), a `Math.max` / `Math.min` (`_js_max(...)`, which answer an argument as it is); in any body, a typed twin's too (so twin collapse is unchanged) | a name `s if type(s) is not float else _js_double_out(s)` (one `type` test for an int), anything else `_js_double_out(v)`: `[s]` of `s += 0.5` four times is `[2]`, `f(0.25, 0.75)` is `1`. An int, a string, -0, NaN, the infinities and a float past 2^53 come back as they are | the float as it is (`[2.0]`, `1.0`) |
| the exit values FX3 left (J105-FX4, the same ruling): a conditional's branch and an operand of `\|\|`, `&&`, `??` whose value is an exit value's; an assignment's value; a `push`, `unshift` or `splice` item; a `Map.set` key and value; a `Set.add` item; a property, field or element write (`o.k = v`, `this.k = v`, `o[k] = v`, `o.k += x`); a callback's answer (a `map` lambda's element), a `reduce` call's answer | as in the row above (or proven `f64`, FX1's rule, outside a typed body) | the same wraps: `[flag ? s : 1]` is `[(s if type(s) is not float else _js_double_out(s)) if flag else 1]`, `s \|\| 7` wraps `s`, `o.v += 0.5` is `_js_put(o, "v", _js_double_out(_js_add(_js_get(o, "v"), 0.5)))`, `xs.reduce((a, b) => a + b, 0)` is `_js_double_out(_js_m_reduce(xs, lambda a, b, *_: _js_add(a, b), 0))`, once (its accumulator the native float, so `_js_add`'s float+float fast path keeps every step); an inline guarded add (`(a + b if type(a) is int and ... else _js_add(a, b))`) has only its fallback wrapped, its first arm being an exact int (FX3's sites too); a guarded inline store keeps its arm for a wrapped name (`m._entries[k] = s if type(s) is not float else _js_double_out(s)`). A local binding keeps its native float, so the loops that accumulate into it are unchanged. Cost, accepted by the owner: a tight loop that stores a float on each step into an array (`push`), a Map (`set`) or a field (`o.v += 0.5`) runs about 1.6x to 2.2x as long (+57% to +119%, measured on Python 3.12 and 3.15) | the float as it is (`[2.0]`, `{v: 2.0}`, a Map value `2.0`) |
| an element, an object value, a `push` / `unshift` item, a `Map.set` value, a property write, a closure's answer IN A TYPED BODY (J105-TF2 row 1) | proven `f64` (FX1's rule) | `_js_double_out(v)`, as outside a typed body: the guarded entry hands the container back as it stands, so `[s - 1]` of a native float accumulator was `[1.0]` where Node answers `[1]`. FX1's exemption holds for the typed body's own `return` and the branches of its conditional only (its guarded entry and its typed callers read the native float), never for a closure's `return` inside it. J105-TF2X (TF2R M1): a store that is a statement (`xs.push(v);`, `o.k = v;`, `xs[i] = v;`, `m.set(k, v);`, `unshift`, `splice`) binds the value inline, `(_js_f if not (_js_f := v).is_integer() else _js_double_out(_js_f))`, so a non-integral float pays one method call and no helper call. Cost against no wrap (TF2R's `typedPush` / `typedProp`, best of 7, 3.11 / 3.12 / 3.15): +16 / +10 / +20% and +8 / +8 / +13% (was +44 / +32 / +38% and +19%) | the float as it is |
| a guarded entry's hand-back, a direct typed call's hand-back, `Math.max` / `Math.min`'s wrap (J105-TF2 row 1, the `canon` fact) | the value is proven `canon`: never a float `_js_double_out` would change. A helper of the number model answers one (`_js_num(...)`, `_js_sub`, `_js_mul`, `_js_div`, `_js_mod`, `_js_neg`, an `_js_add` one of whose operands is not a float, a wrap); so does a literal, and a value of a type that is no float. A binding is `canon` when every assignment is; a typed body's answer when every return is | no wrap: `return f__typed(...)` where every return of the typed body is `_js_num(...)`; `_js_max(i, len(xs))` of a counter and a length. A native float (`s + 0.5`), a typed callee's native float, a spread, a parameter or an unproven read keeps the wrap. `-(-0)` answers the int 0 (`_js_neg`, J105-TF2), as Node's `0` | the wrap as before |
| a `str` binding indexed or `.length`-ed | a parameter or declared local never assigned again | its UTF-16 view `_jsu_<name> = _js_code_units(<name>)` beside the binding; `len(_jsu_s)`, `_jsu_s[i] if type(i) is int and 0 <= i < len(_jsu_s) else _js_str_at(s, i)`, `_js_units_at` / `_js_units_index_of` / `_js_units_slice` | the `_js_str_*` helpers |

Known limits: a binding's facts are met over the whole function, so one unproven assignment
(`i += used` where `used` is unproven) makes every read of it unproven; narrowing applies to
`const` bindings only and never across a loop's back edge; methods and closures are untyped.

## Typed arrays and counted loops (J89-3, #316 G3)

**`Float64Array`.** `const t = new Float64Array(n)` is a Python `list` of `float`s
(`_js_f64_new`: ToIndex of `n`, so `2.7` is 2 and NaN is 0; a negative length, or one past
2^53 - 1, is the RangeError Node throws with the value in its message; a BigInt is Node's TypeError;
an object argument, which Node would copy, and a length past 2^26 are refused at run time). A write
converts its value (ToNumber, then a float), so every element is always a float: that is the proof
the lowerings below use. The binding may only be

- indexed, `t[k]` (`_js_ta_get`): the element, or `undefined` for a numeric key that is not a valid
  index (out of range, a fraction, NaN, an infinity, the string `"-0"`); the number `-0` names
  element 0, as its key is `"0"`;
- written by index, `t[k] = v` (`_js_ta_put`): ToNumber of `v` first, then the float stored at a
  valid index and nothing stored otherwise;
- measured, `t.length` (`len(t)`, fixed when it is made);
- the keys of the key sort below.

A key that is not a number or a canonical numeric string is refused at run time (JS would read or
make an ordinary property). Anything else is refused at compile time: the array as a value
(returned, passed, aliased, iterated, spread, a method called on it), `let t = new Float64Array`,
`new Float64Array` anywhere but a `const`'s initializer, `t[k] op= v`.

**Counted loops proven once.** `for (let i = a; i < b; i += 1)` (or `i++`, `++i`, `i = i + 1`)
whose body indexes arrays by `i` itself is lowered twice: a proven copy under a guard, and the
general loop as before:

```python
i = <a>
if type(i) is int and 0 <= i and type(b) is int and b <= len(t) and type(xs) is list and b <= len(xs) and _js_doubles(xs, i, b) and _js_is_double(w):
    for i in range(i, b):  # noqa: B020
        t[i] = t[i] + xs[i] * w        # floats and proven numbers, native
else:
    while ...:                         # the general loop
```

The guard checks, once: `i` an int at least 0; `b` an int (a name the body does not assign, a
literal, or a Float64Array's length) no larger than the length of every Float64Array and every fresh
array the body indexes at `i`; every plain array the body reads at `i` a list that long whose
elements over `[i, b)` are proven numbers (`_js_doubles`: floats, and ints within 2^53, nothing
else); every `const` or parameter the body uses as an operand of arithmetic or a comparison a proven
number; and every outer `let` the body assigns and uses as an operand, when each assignment the copy
makes to it is a proven number (else the copy is made without it). It holds for the whole loop
because the body cannot change any of it: the body holds expression statements, `if`, `const` /
`let`, `return` and an unlabelled `break` only; it assigns locals, Float64Array elements at `i`
and fresh-array elements at `i` (a fresh array is a `const` bound to an array literal or to
`.slice(...)`, which no parameter can alias), pushes onto fresh arrays only, and calls adapters and
`Math.max/min/abs/floor/ceil/trunc/round/sign/sqrt` only, so no compiled code and no caller's code
runs while it loops; it reads no member but `x[i]` and a Float64Array's `.length`; it holds no
closure, no nested loop, no template. In the copy, `i` is a proven number, `t[i]` is a proven float,
`xs[i]` a proven number, and `t[i] = v` / `fresh[i] = v` are the stores themselves.

**The key sort.** `xs.sort((a, b) => t[b] - t[a] || a - b)` (or `t[a] - t[b] || a - b`) with `t` a
Float64Array is `_js_sort_by_f64`: when every item is an int index into `t` and no key it names is
NaN, the comparator is a total order (key, then index), so two stable sorts (by index, then by key)
are V8's order at C speed; otherwise V8's own sort runs with the comparator (`_js_m_sort`, V8's
`Array.prototype.sort` step for step, so even a NaN key's inconsistent comparator leaves V8's
order). Any other comparator is the general `.sort`.

## Storage speed (J90-P, #316 G4)

Pinned TAKEN: the keyed sort in `tests/lm_callback_rows.rs`, `new Map(Object.entries(x))` in
`tests/lm_fused_rows.rs`, the `for`-`of` rows in `tests/cfx2_control_flow.rs`. No test here pins the
text of the `Array.isArray` / `typeof` narrowings.

| Construct | Lowering | Otherwise |
|---|---|---|
| `Array.isArray(x)` true, `x` a `const`, a callback parameter, or a parameter or local no assignment rebinds | narrows `x` to a list (in an `if`, the right side of `&&` / `\|\|`, a `?:` branch) | no narrowing |
| `typeof x === 'string'` / `'boolean'` / `'number'` / `'undefined'` (or `!==`) | `isinstance(x, str)` / `isinstance(x, bool)` / `_js_is_number(x)` / `x is _JS_UNDEFINED`: the one test `_js_typeof` answers that name for | `_js_typeof(x) == ...` |
| `xs.sort((a, b) => k(a) - k(b))` or `k(b) - k(a)`, `k` reads only its parameter, other bindings, members and `.get()` (no compiled class declares `get`), never a Float64Array | `_js_sort_keyed`: a stable sort by the keys when every key is a number JS holds exactly and none is NaN | the general `.sort` with the comparator |
| `new Map(Object.entries(x))`, or through a module `const` arrow `(v) => Object.entries(v)` | `_js_map_entries(x)`: a plain object's entries copied at once; when a key may be an array index, the order is settled at the first walk or write | `_JsMap(_js_object_entries(x))` |
| `for (const [a, b, , d] of xs)` (rows not proven) | `for a, b, _js_hole, d in _js_rows(xs, 4, (0, 1, 3))`: a list that long sliced at once, anything else `_js_get` of each named index | — |
| a counted loop that reads another array's `.length` (and is proven for another reason) | that array checked a list in the guard; `len(x)` in the proven copy | the general loop |

A `Map` keeps each key's `_js_key` tag mapped to its value; a key that is not its own tag (a bool,
NaN, an object, an int past 2^53) is kept beside it in `_keys`.

## Storage speed and size (J90-P2, #316 G4)

Pinned TAKEN: the sorts in `tests/lm_callback_rows.rs` (what V8's sort calls, in
`tests/dr_callbacks.rs`), the comprehensions' hole-aware iteration in `tests/holey_array.rs`. The
`cmpCodepoint` and `createHash` rows are a host file's; no test here pins them or the
`x.length === N` reads.

| Construct | Lowering | Otherwise |
|---|---|---|
| `xs.sort(compare)`, any comparator the rows below do not take | `_js_m_sort`, which runs V8's own sort (`_js_v8_timsort`): V8's order for an inconsistent comparator (a NaN key, a parity comparator) and V8's comparator calls, pair for pair | — (until J90-P2: CPython's `list.sort`, whose order differs on CPython 3.13+ and whose calls differ on every version) |
| `xs.sort((a, b) => c1 \|\| c2 \|\| ...)`, each `ci` a key difference `k(a) - k(b)` / `k(b) - k(a)` or `cmpCodepoint(k(a), k(b))` / `cmpCodepoint(k(b), k(a))` (the adapter, not a local), two parts or more, or one `cmpCodepoint` part; every `k` pure as for `_js_sort_keyed` | `_js_sort_lex`: stable sorts by each key, the last first, when every number key is a number JS holds exactly and none is NaN and every code-point key is a `str` | the general `.sort` with the comparator |
| `createHash('sha256' \| 'sha1').update(x, 'utf8').digest('hex')`, `createHash` the node:crypto adapter | `hash_hex(alg, x)`: an ASCII `str` hashed as its bytes at once, anything else the three calls with their refusals | the three calls |
| `xs.every((x) => e)` / `.some` / `.map` / `.filter`, one plain parameter, an expression body with no function (`=>`, `function`, `class`) in it | `all(e for x in xs)` / `any(...)` / `[e for x in xs]` / `[x for x in xs if e]` (a receiver not proven a list through `_js_array`), the comprehension the helper runs, `e` inline; where an object of the program has its own function of the name and `xs` is a name (J105-PF1), an object is handed a lambda and any other value takes this form | the helper with a lambda |
| `x.length === N` (N a literal 0..16) on the left of `&&`, `x` proven a list and a `const` / stable binding, the right side `pure_test` (names, literals, member reads, `typeof`, `!`, `-`, comparisons, arithmetic, `&&` / `\|\|` / `??`, `?:`, `Number.isInteger` / `Number.isNaN` / `Array.isArray`) | the right side reads `x[k]` (k < N) as `x[k]` | `_js_list_at(x, k)` |
| a wrapped function whose guarded entry's body is the typed body line for line | one body under the function's name, the typed name bound to it (`_f__typed = f`) | both bodies |

`Number.isInteger` answers a plain int within 2^53 at once (`_js_number_is_integer`).

**The shipped support modules.** `--emit-runtime` and `--emit-adapters` write the support modules
in their SHIPPED form (`crabpot::shipped`): the leading comment block and one note line, then every
line but the full-line comments and the docstring of each function or class whose body goes on
after it; nothing inside a triple-quoted string is touched. `tests/shipped.rs` holds the shipped
runtime to the source's `ast.dump` (docstrings aside). The source of truth is `python/crabpot/runtime.py`; each consumer supplies its own adapters.

## Proven shapes for JSON-derived arrays (J90-P3, #316 G4)

A value read from JSON proves nothing (SUBSET.md, *Not proof*), and a TypeScript check on it
(`Array.isArray`, `every(Number.isInteger)`, a length test) proves less than a lowering needs
(`Number.isInteger` admits an int past 2^53, which `<` and `+` must round). So the shape is proven
the way the counted loop proves it (J89-3): by a guard made once, at run time, before the loop,
that checks the STRONGER property the direct reads need; a value that fails it (a string, `null`,
`-0`, a float, an int past 2^53, a length that is no multiple of the stride) takes the general
loop, which answers what JS answers. `tests/proven_loops.rs` pins the table below TAKEN and answering as
Node does (`probe()` and a 3,000-input digest over seeded malformed arrays read from JSON text,
`tests/fixtures/strided_loops.ts`), with a mutation of each half of the guard shown red.

| Construct | Proven copy | Guard (once, before the loop) |
|---|---|---|
| `for (let j = a; j < b; j += S)`, `S` a whole-number literal from 1 to 1024 or a module `const` bound to one | `for j in range(j, b, S)` | as J89-3 |
| `x[j + c]`, `c` a whole-number literal or such a `const` | `x[j + c]` | `x` a list; `b <= j or j + (b - 1 - j) // S * S + c < len(x)` (the last group's read in range); with `S == 1`, `b + c <= len(x)` |
| an array some read of which (or a `const` read from it) is an operand of arithmetic, a comparison, `===`, an index, a return, or anything but a sink | its reads proven numbers | `_js_doubles(x, j, len(x))` (`_js_doubles(x, j, b)` for `x[j]` at stride 1, as before) |
| an array every read of which lands only in a SINK: a `const`'s initializer whose name then lands only in sinks, an array literal's element, `push`'s argument, a bare name tested by `if` | its reads `x[j + c]` as they are, proving nothing | bounds alone (no element check: a string array is read directly) |
| a counted loop nested in the body (`for (let k = s; k < e; k += S2)`) | lowered with its own guard and copy, per entry, inside the copy; the outer copy's proven bindings stay proven in it | the outer guard checks every array the inner loop reads by `k` is a list |
| `throw new Error('literal')`, array literals, `push` of an array literal onto a fresh array | in the copy (no compiled code runs) | — |

The general loop of a copy (what a failed guard runs) holds no copy of a nested loop of its own:
it is the rare path, lowered once. Two smaller rules ride with these: `Array.isArray(x)` is
`isinstance(x, list)` inline (`_js_is_array`'s own test; a match array is a list subclass), and a
proven number named once is tested `x != 0 and x == x` (falsy for `0`, `-0` and NaN) instead of
`_js_truthy(x)`.

**One body up to temporaries.** J90-P2's one body for a wrapped function whose guarded entry is
its typed body line for line now compares the two bodies up to the compiler's own temporaries
(`_js_caught`, `_js_error`, `_js_fn`, `_js_arg`, `_js_t`, `_js_first`, `_js_obj`, `_js_switch`,
`_js_item` followed by digits, renumbered in order of first appearance): each is local to its
body, so two bodies that differ only in those numbers are one function. It removed about 25 KB of
committed `_generated` source (a typed body with a `try` differed only there).

`decodeSegments` (storage/hotindex.ts) is written for the strided copy: a segment's five numbers
read once at `j + 0..4`, the run one nested counted loop, `names` read only as values
(`ArrayLike<string>`, so it has one body); Node's answers before and after are equal over 20,000
seeded inputs, malformed ones included.

## Classes (J86)

| Construct | Lowering | Preserved |
|---|---|---|
| `class C { ... }` | `class C(_JsObject):` (exported: as written; else `_C`), with `_js_name`, `_js_own` (fields, methods, getters) and `_js_own_methods` | a reflective read (`_js_get(x, "k")`, `k in x`, `Object.keys(x)`) sees exactly the members JS would, nothing Python adds |
| field `x = e;` / `x: T;` | `self.x = e` / `self.x = _JS_UNDEFINED` at the start of `__init__`, in declaration order | ES2022 class fields (`target: ES2022`): own properties, initialised before the constructor body runs |
| `constructor(p) { ... }` | `def __init__(self, p, *_):` (fields first, then the body) | extra `new` arguments ignored |
| `constructor(p) { super(m); ... }` in a class that extends an Error class (J103-U4) | `def __init__(self, p, *_):`, `<Base>.__init__(self, m)`, the fields, then the rest of the body | ES2022 order: the base constructor, then the fields, then the body; `super(...)` first and only once; `new.target.name` is the constructing class's name (`_js_new_target_name`) |
| method `m(p) { ... }` | `def m(self, p):` | a body that can run off its end returns `undefined` |
| getter `get g() { ... }` | `@property def g(self):` | |
| `class E extends Error {}` (J87-3: or `extends` an adapter Error class such as `BantamError`, or a class declared above that extends one) | `class E(_JsError):` (`class E(BantamError):`) | `e.message` is the argument (as `String()`), `e.name` is `"Error"` (inherited, as JS gives every subclass that does not set its own), `String(e)` is `name: message`; `e.name = "X"` makes an own `name`, and so does a class field `override name = 'X'` (J89-5a: set after the base constructor, as JS defines a field once `super` returns); a `_JsError` is a Python exception, `_JsTypeError` also a Python `TypeError` |
| `Object.freeze(this)` | `_js_freeze(self)` | a later write raises JS's TypeError (`Cannot assign to read only property 'v' of object '#<C>'`; on an Error subclass the object is named as V8's no-side-effect ErrorToString names it, `'Error: msg'`, J105-CMX) |
| a class declared in a function body (a block of it, a loop body), or `const C = class { ... }` there (no name of its own, or `C`) (J105-G1A, row 1) | the same `class` statement inside the `def`, under a class key of its own (`path#C@offset`): it runs where the declaration stands, so each call (each iteration) makes a new class; `C` is a block-scoped `const` read as a value (`new C()` and `C.s()` of its static method are the class's own, as for a module class, where nothing reassigns `C` (a `let C = class` goes through `_js_ob_construct`); `x instanceof C` is the run-time check, `x.m()` of its method `_js_invoke`; a class's `this` is its own, so the enclosing module function keeps its typed body); in a loop, a class that reads a binding of its loop is made by `def _js_class_C(*, w=w)` (the iteration's value, as a function made in the loop binds it), and one that names itself in its body by `def _js_class_C()` (its methods read their own iteration's class); J105-G1X (G1R B1): the class name is a per-iteration binding of its loop and a block binding of its block, so a closure that names it (`() => new C()`, `() => C`, `() => C.s()`) binds the class of its own iteration (`C=C`) and a block twin's own local, as for a block `const` | methods close over the function's bindings, read live (a later assignment is seen); `a.constructor !== b.constructor` for two runs; a local class shadows a module class of its name only in its block. Refused (LOUD): a write from a method, field initialiser or static block to a binding of the enclosing code (`assignment to ... from a method of the function-local class C`: it would need `nonlocal` per method), a closure of a loop iteration made before the class declaration it names (`function defined inside a loop: it reads ... before its declaration is complete`), a use before the declaration (FM2b's TDZ refusal), a class statement in module-level code that is not a declaration of the module. Another module's `x.m()` of an instance it was handed stays `_js_call_member`'s loud stop (J89-5a). a use in its dead zone stops loudly (Python's unbound local, as for a function-local `const`). Fixtures `g1a/cls01`-`cls29` |

Refused in a class (the class syntax J105-SY1 / J105-SYX lowers is in *Class syntax* below, with
what it still refuses): a computed key that is not a string literal, an `accessor` property,
decorators (ADLC B3, #27, X6: every one, in any position: the class, a method, getter, setter, field, `accessor`, or a method or constructor parameter; the refusal names it, `decorator @d (decorators are outside the subset)`, before the class is lowered), `extends` anything but an Error class (`Error`, an adapter `ErrorClass`, or a
class declared above extending one), in a class that extends `Error` a constructor whose first
statement is not `super(...)`, a second or nested `super(...)`, `this` in `super`'s arguments and a
`return` of a value (J103-U4: a constructor that opens with `super(...)` is accepted; any `super`
elsewhere and any `new.target` but `new.target.name` in a constructor stay refused), a member whose name starts with `_js` in any case (the
runtime's own attributes do) or with `__` (Python mangles `self.__x` in a class body), and on an Error subclass a member named `args`, `with_traceback` or
`add_note` (Python's exceptions carry those).

J105-MA3: an `abstract` class compiles as an ordinary class (TypeScript alone forbids `new` of
it); its abstract methods and properties are type-only and emit nothing (fixture
`ma3/t34_abstract_class`). A member named `_x` (any other `_` prefix) is its own Python attribute:
the class lists it in `_js_own`, and the runtime shows a `_`-prefixed instance attribute to JS
reads, writes, `Object.keys`, spread and `in` only when the class lists it (fixture
`ma3/t36_underscore_members`), or when the program gave it to the instance by a key
(`Object.defineProperty(o, "_x", ...)`, `o[k] = v`, `Object.assign`; J105-EV3, fixture
`ev3/underscore_key`): its side record then names it. A key that starts with `_js_` or is spelled
`__x__` stays refused there. `delete` on an instance that has a side record removes the property
(not on an Error; without a side record it is refused).

**Untyped members, the attribute bag (J105-CM1, C05).** A member no declaration names, which the
class's own code assigns (`this.x = e`, any compound operator, `++` / `--`, in the constructor, a
method, a getter or an arrow nested in one), is a member of the class: an instance attribute that
exists only once assigned, so own keys, spread and `in` see each instance's assignment order,
as JS's own properties do (`JSON.stringify` of an instance stays refused, below); it is never pre-initialised in `__init__`. Its name is
listed in `_js_own` (so a `_x` member is visible), and a read before its assignment is `undefined`
(`_JsObject.__getattr__` answers `undefined` for a listed name no attribute holds). Its type facts
are unknown: no first assignment types it. `this.f(...)` of such a member reads it, then calls it
(`_js_call_value`: Node's `this.f is not a function` for any other value). The members are read
from the class's source text (`types::assigned_this_members`): a mention in a template literal's
text may add a name, which then reads `undefined` as JS reads a property never assigned. Refused,
with `this.<x> for a member the class does not declare`: a name no code of the class assigns, a
name that is not an ASCII Python identifier, a Python keyword, `then` (a callable one makes the
instance a thenable, which crabpot's `await` does not call: J105-CMX), a `__` or `_js` name, a name
`Object.prototype` gives (`constructor`, `toString`, ...: JS reads the inherited one before the
assignment), on an Error subclass `args` / `with_traceback` / `add_note` / `stack` (V8 gives every Error an
own, non-enumerable `stack` string from construction on: J105-CMX), and a name of a static
method of the class (fixtures `cm1/`). `k in x` on an instance (`_js_in`) is true for an
instance attribute only once it is assigned (a member assigned `undefined` is in; one never
assigned is not), and always for a method or getter, as JS's prototype lookup answers; `'stack'`
is in every Error (V8's own `stack`, J105-CMX).
`Object.assign` from an instance copies its own enumerable members (J105-GY5); `JSON.stringify` of one and `x.hasOwnProperty(k)` stay refused
(at run time, or by the compiler), as before. `for (k in x)` over an instance (job CF's `_js_for_in`) visits its
assigned members in assignment order, as `Object.keys` does, never its methods (J105-CFX2 cross check, fixtures
`cm1/p26_for_in`, `cfx2/c2_forin_inferred_members`).
A member named like a method of the same class shadows it once assigned, as an own property
shadows a prototype method: `this.m` reads `_js_object_get(self, "m")` (the own value, else the
method read as a value, refused at run time), `this.m(...)` is `_js_call_value(self.m, ...)` (the
method until the assignment), and `x.m(...)` from outside (`_js_invoke`, `_js_dispatch`) calls the
own value when it is a function and refuses any other at run time (`crabpot: calling 'm' of C, an
own member holding no function that shadows its method, is outside the subset`: Node's message
names the call's text, which the helper does not have). A write `this.g = v` to the class's
getter-only accessor is `_js_put`'s strict TypeError (`Cannot set property g of #<C> which has only
a getter`), not Python's AttributeError.
A subclass of a compiled Error class sees the members its bases assign or declare as data
(`ClassInfo::assigned`, `ClassInfo::fields`, followed through the class keys of the call, so a
base imported from another compiled module counts): it reads and reassigns them, and its own come
after them in key order. A subclass member named like a base's method or getter stays refused, and
so does a base's read of a member only a subclass assigns (fixtures `cm1/p09`, `p20`, `p21`,
`p34`).

**Static getters (J105-CM1, row A; J105-SYX M1).** `static get X() { ... }` with no parameter (not
async) is half of a `_js_static_accessor` (*Class syntax*, statics): each read `C.X` runs the body,
so identity holds as the body's answer does; an instance does not see it. Its body is lowered as a
static method's (no `this`: refused). `C.X = v` with no static setter is V8's TypeError
(`Cannot set property X of <the class's source> which has only a getter`); `Object.keys(C)` lists
the static fields only. An async static getter stays refused.

**Class syntax (J105-SY1, C04; review fixes J105-SYX).** Fixtures `sy1/`; the 48-case
member-kind matrix (a base and a subclass each declaring `k` as none, a field, a method, a getter,
a setter, an accessor pair or a static) is `sy1_class_syntax::member_kind_matrix_base_sub`.

| Construct | Lowering | Preserved |
|---|---|---|
| method / constructor overload signatures, `declare` fields, `declare namespace` and type-only namespaces | erased; a `declare` instance field is an attribute-bag member; a read of an ambient name is V8's `ReferenceError` (`_js_not_defined`), its `typeof` `"undefined"` | no own property until written, as with `useDefineForClassFields` |
| a string-literal computed key (`['k'] = 1`, `['m']() {}`, `*['walk']() {}`) | the name | as the identifier key |
| `set x(v) { ... }` (with or without a getter) | a `property` setter; a setter alone reads `undefined` | |
| a field and an accessor of one name in a chain (J105-SYX B3) | where any class's field shares a name with any class's accessor: the field is `_js_define_field(self, "k", v)` (the own dict) and the accessor `k = _js_shadowable(k, "k")` | a field is [[DefineOwnProperty]]: no setter of the chain runs, and the own property answers later reads and writes first (V8's getter-only TypeError where the accessor has no setter) |
| a base's getter / setter (J105-SYX M4) | a declared member of every subclass: `this.v = x` runs the setter (through `_js_put`) | |
| `static x = e`, `static { ... }` | after the class statement, in source order, `this` the class; a static field lives under `_js_s_<name>` (J105-SYX B4), read `getattr(C, "_js_s_x", _JS_UNDEFINED)`, its initializer lowered as a module initializer (an arrow or a function in it is a `def` before the field's line, J105-OC1), written `C._js_s_x = v` where the class is known, else through `_js_get` / `_js_put` (`_js_class_get` / `_js_class_put` walk the class chain for `_js_s_<key>`) | a static and an instance member of one name stay apart (in one class or across a chain); a subclass sees, then shadows on write, its base's static; `undefined` before the initializer runs |
| `static m() {...}` beside an instance member `m` of the class or its chain (J105-OC3) | the static one is `def _js_sm_m`, called `_C._js_sm_m(...)`; `C._js_s_m` is the accessor that reads it | the two live apart, by `C.m()`, `super.m()` and `this.m()` in either, `C['m']` and `C.m` as a value; any other class keeps `def m`. Refused (`duplicate class member`): a shared `toString` / `valueOf`, a class in a function that hides a static method of a module class |
| `C.nope(...)` of a name no class of the chain has as a static member (J105-OC3) | `_js_call_member(_C, "nope", "C.nope", n)(...)` | Node's `C.nope is not a function` |
| `x.m(...)` of a builtin method `m` that a class declares as `get m()` or `static get m()`, or as a field (`m = f`, `static m = f`; one declared as data only where `m` is a name of `Object.prototype`), `C.m(...)` and `ns.C.m(...)` of a `static get m()` or a static field of any name (J105-LMF6 M2, J105-LMF6b) | the test of the row of an object's own method, `"m" in _js_class_names(type(x), "_js_own")`, or for a class `isinstance(x, type) and hasattr(x, "_js_s_m")`; `C.m(...)` is `_js_call_member(_C, "m", "C.m", 1)(...)` | read once a call, then called with `x` its `this`. |
| `static get x()` / `static set x(v)` (J105-SYX M1) | `@staticmethod` halves `_js_sg_x` / `_js_ss_x`, joined as a `_js_static_accessor` under `_js_s_x` | a getter alone: V8's getter-only TypeError on write (its text prints the class's source); a setter alone reads `undefined` |
| `C.name`, `C.length`, `static name` / `static length` (J105-SYX m1) | the class's own `_js_name`; the constructor's parameters before a default or rest (read off the lowered `__init__`, `_js_length` where a TS `x?` makes them differ); a static field of either name on its class only | a subclass has its own `name` and `length` |
| `(C as any).k = v` (J105-SYX m4), `Object.keys(C)`, `'k' in C` (J105-SYX B6) | an expando under `_js_s_k`; the static fields and expandos in definition order; `_js_class_in`: static fields, accessors and methods along the chain, a function's own and `Function.prototype` names, `Object.prototype`'s | as on a JS constructor |
| `super.m(...)` in a static method, an async one too (J105-OC3, J105-OC8) | the base's static method with the `this` the method was called with | a subclass that calls it is its `this`. In a static getter or setter, which has no `this`, it is refused |
| `super.x` in a static initializer or block (J105-SYX m2) | `_js_get(Base, "x")` | |
| `#x` fields, `#m()` methods, `get #x` / `set #x`, `static #x`, `static #m()` | an attribute `_js_p_<hash>_x` no reflective read sees; foreign, `null` and primitive receivers through `_js_private_get` / `_set` / `_update` / `_method` / `_accessor` | V8's brand TypeErrors and texts; a write before the field's initializer ran (`Private.checked`: a derived class, or a non-inert initializer before it, J105-SYX B1) is V8's TypeError; `Object.freeze` does not reach a private slot |
| `#x in o` | `_js_private_in` | V8's TypeError for a primitive, a symbol included (J105-SYX B5) |
| `[this.#a, this.#b] = xs` (a statement, private fields of the class; J105-SYX m3) | into temporaries, then each target written in source order | a write that throws leaves the later targets unwritten |
| `*m() { ... }` (also `*#m()`, `*['m']()`) | a Python generator method | a for-of's iterable and an array spread take the generator itself. Its call elsewhere is `_js_no_generator(...)`, which makes the held object of a generator (GY1) and hands any other value on, so a `Map`'s `entries()` is unaffected |
| `*[Symbol.iterator]() { ... }` | `__iter__`; the class mixes in `_JsIterable` | for-of, spread, `Array.from` and destructuring start a fresh walk each |

Still refused, each LOUD, with its reason:
- **A static or async generator method** (`static or computed method`, `generator method`): an
  async generator is an async iterator (job AS); a static one would need the generator-call rule on
  class receivers, and no corpus line has one.
- **A method, private method or static method read as a value** (`method .m read as a value`):
  the prototype model (a bound or unbound function value) is after 0.2.0.
- **A computed key that is not a string literal** (`static, computed or declared class field`,
  `class member key`): the name is a run-time value.
- **`super[k](...)` and a write to `super.x` in a static method** (`call of a computed callee`,
  `expression`).
- **`duplicate class member`**: a static field and a static method or accessor of one name, two
  static members of a name (a getter / setter pair excepted), a static field named `toString` or
  `valueOf` (which `String(C)` would call): one slot per name per class.
- **Assigning a class's `name`, `length` or `prototype` it did not declare as a static field, or a
  static method** (at run time: `assigning 'name' of a class`, `assigning the static method 'm'`):
  read-only in JS, or the method model.
- **A private accessor, private method or another receiver than `this` as a destructuring target**
  (`destructuring assignment target`): an accessor's setter would run in a different order than
  JS's.

**Symbols, minimal (J105-CM1, row B; dictionary rows `global.Symbol.call`, `symbol.for`).**
`Symbol(description)` is a new `_JsSymbol` at each call and `Symbol.for(key)` the registry's one for
ToString(key): identity (`===`, `includes`, a `Map` key), `typeof` `'symbol'`, `.description`
(ToString of the argument, or `undefined`), truthiness, and `k in obj` with a symbol `k` (false on an
object, array, instance, Map or Set; Node's TypeError on a primitive). Converting a symbol to a string
(`String(s)`, `s.toString()`, a template literal), `JSON.stringify` of one and a symbol used as
a property key are refused at run time (`crabpot: converting a Symbol to a string is outside the
subset`): one helper serves `String()` and the implicit conversions, which JS answers differently
(`Symbol(a)` for the first, a TypeError for the others). J105-TF1X (B3): ToPrimitive treats a
Symbol as the primitive it is, so a `toString` / `valueOf` that answers one is the result; ToString
of it (`+` with a string, a template literal or `String()` of such an object, String.prototype's
argument conversions) is Node's TypeError `Cannot convert a Symbol value to a string`, ToNumber of it
(arithmetic, comparison, `Number()`, numeric arguments) `Cannot convert a Symbol value to a number`,
`BigInt()` of it `Cannot convert Symbol(d) to a BigInt`, and `==` compares it by identity. `new Symbol` and `Symbol` as a value stay
refused (fixtures `cm1/pb*`).

**A `[[python_args]]` class (J103-U4).** A class a host's `[[python_args]]` row names (it must
`extends Error` itself) is built on `_JsPyArgsError`: Python callers construct it as CPython
constructs an exception (any arguments; `args`, `str()`, `repr()` and pickling are `Exception`'s),
while compiled code reads JS's face (`message` is the first argument as `String()`, `name` as for
every Error). Its constructor, if it has one, must pass its parameters to `super` unchanged; its
compiled subclasses inherit the construction. J103-UX (review F2): in its own constructor
`this.k = v` is `_js_init_own(self, "k", v)`, and `_JsPyArgsError` sets `message` the same way:
neither is set where a Python subclass defines the attribute itself (on the instance before
`super().__init__`, as a class attribute or a property, `_js_user_defines`), so such a subclass's
`name` and `message` are its own, as they were on the v0.40 `Exception` base. J103-UX2 (row d): a constructor whose body only writes `this.k = new.target.name` or `this.k = '<string>'` (and a class with no declared field) starts with a one-frame path for a plain construction: when the instance has no attribute yet, its `args` are the call's, and its class is a compiled one (`_JS_PY_ARGS_NAMES`, filled when the class is made) or a hand-written subclass none of whose own classes defines a key written there (`_js_py_args_plain`, read from the classes' live `__dict__`), `message` and each `k` go straight into `__dict__` in the general steps' order; anything else (an attribute set before `super().__init__`, other arguments to `super().__init__`, a second `__init__` call, a subclass's own `name` / `message`) takes the general steps, which follow unchanged. The row's `doc` becomes the class's `__doc__` (`_js_class_doc`, after the class statement, so mypyc's filler does not replace it). A consumer can opt a class into the contract.

## Modules and the adapter seam (J86)

J88-2: `import * as fs from 'node:fs'` (a namespace import of a `node:` builtin) is accepted, and
`fs.name(...)` is that module's adapter row (the host's table); a name with no row is refused at
compile time, and a namespace import of anything else stays refused. An adapter may be a
constant (`LOCK_STALE_MS`), read by name. An adapter function may be called with `...xs` of an
array proven a list. J103-UX2: an adapter function whose row's `module` is a TypeScript file the
compiler can read (and that is not compiled in the same call) answers its declared return type
there: `values['store']` of a `Record<string, unknown>` answer and `originStat(p).present` of an
object-type answer are data reads (J103-U5 rows 2 and 3), lowered to `_js_get`, which still
refuses at run time a method of whatever the Python adapter answered. A row without a declared
return type, a `promise = true` row and a cast keep the by-name rule.

- Several modules compiled in one run (`--out-dir`) import each other: `import { a } from
  './m.js'` in a module whose path is `runtime-ts/src/memory/x.ts` resolves to
  `runtime-ts/src/memory/m.ts`; if that is one of the inputs, the import is
  `from .m import <a's Python name>` (classes keep their name). The modules form a package, so
  `--runtime-module` (and the adapter module) must be importable from it.
- ADLC B3 (#27): an import without an extension (`'../util/twice'`, `'../util'`) resolves as
  TypeScript resolves it, among the modules of the run only, in TypeScript's order: the path itself,
  then `<path>.ts`, then `<path>/index.ts`. Nothing outside the run is probed: a path that names
  none of the inputs is an import with no compiled module, refused (below) unless an adapter row
  names it. In the flat layout two inputs named `index.ts`, or a file stem that is not a Python
  identifier (`function-type.ts`), are refused as module names; the opt-in package layout
  (`--package-root`, [CLI](cli.md)) maps both to packages and modules instead.
- ADLC B3 (#27, owner ruling 2026-12-18): a bare specifier (`'exsorted/base'`) names compiled
  modules only through the opt-in package map (`--package`, [CLI](cli.md); `Options::packages`), in
  the package layout. A mapped package's modules are printed `<name>/<path below its directory>`
  and compile to the Python package `<name>`. `'<name>'` is its `index.ts`; `'<name>/sub'` is the
  path its export map gives `sub` (the longest listed prefix), as the package's `package.json`
  `exports` declares it and the host restates it; with no map, the path below the package. A
  subpath the map does not list, a `.`/`..` segment, and a package nothing maps resolve to no
  compiled module, refused below. Node loads every module a package's entry reaches (an `export *`
  barrel included), and so does the call: each must be an input.
- ADLC B3 (#27, owner ruling 2026-12-18): a module of the call that a barrel loads through
  `export *` and no kept module needs is LEFT OUT (not lowered, so not refused, and not written)
  when the compiler proves it and every module it imports, transitively, load-pure
  (`lower::load_pure`, `lower::barrel_skips`): Node evaluates it, but evaluating it observes
  nothing and cannot throw, and no kept module reads a name of it, so leaving it out changes no
  answer. Kept: the roots (modules no other module of the call imports) with everything their own
  `export *` re-exports; every module whose namespace a kept module reads (`import * as ns`,
  `export * as ns`), with everything its `export *` re-exports (J105-MOX, MOR B3: at START such a
  namespace lost every name an `export *` gave it; fixtures `mo1/r2_star_conflict`,
  `mo1/r2_ns_of_a_barrel`); every module a kept module imports a name from, and each module the name
  passes through as a re-export; anything a kept module loads that is not provably skippable. A
  load-pure module holds only functions; classes with no decorator, `extends`, static block,
  computed key or static field initialised by anything but a pure value; `const` / `let` / `var`
  initialised by pure values (a literal; a template whose substitutions are pure; an arrow or
  function expression; an array or object literal of pure values, no spread, computed key or
  shorthand; `-` / `+` / `!` / `void` of a literal; a type assertion of one; a constant of
  `Number` or `Math` such as `Number.MAX_SAFE_INTEGER` where the module binds no `Number` /
  `Math`); types, interfaces and `declare`d names; imports, exports and `export default <name>`. A
  module that imports a name its source does not export (a link error in Node) is kept. The barrel
  re-exports none of a left-out module's names, so its Python module offers fewer names than the
  TypeScript one; no module of the call imports them.
- ADLC B3 (#27): a type alias or interface a compiled module exports (declared `export type` /
  `export interface`, or named by a local `export { T }`), imported without `type`
  (`import { CompareFn } from './types'`), is erased as `import type` is; used as a value it is an
  unknown global, refused. A type the module declares but does not export is refused as before.
- J105-MA1 (research Finding 0): in the package layout (`--package-root`, `--package`) a `.js` or `.mjs`
  file is a module source as a `.ts` one is, parsed as a JavaScript module (TypeScript-only syntax in
  it is a syntax error, as in Node). A specifier that names a compiled JavaScript module as written
  (`./x.js`, `./x.mjs`) is that module, as Node resolves it; otherwise `./x.js` keeps the TypeScript
  convention (`x.ts`). A bare package name with no `index.ts` is its `index.js` (Node's default
  `main`). An untyped JavaScript binding has no type facts (as `any`). J105-MS2: a `.cjs` file, and
  a `.js` file that Node 26 loads as CommonJS, compile as the static CommonJS below.
- J105-MS2 (C01, static CommonJS, `src/cjs.rs`, fixtures `tests/fixtures/ms2`):
  - **Which `.js` is CommonJS**, as Node v26.13.0 decides: `.cjs` is, `.mjs` is not; a `.js` file
    follows the nearest `package.json` above it (`"type": "commonjs"` / `"module"`; the CLI reads it
    from disk, the library takes a source named `package.json`); with no `"type"` or no
    `package.json`, syntax detection: a file that parses as a CommonJS script is CommonJS, one that
    parses only as a module is an ES module. A `package.json` that is not JSON is refused:
    `global module (the nearest package.json, <path>, is not JSON: <why>; Node refuses to load the module)`.
    A `.ts` file is compiled as an ES module, as tsc compiles it. J105-MSX2 (MSR i2, probe r19): under
    `"type": "commonjs"` Node v26.13.0 runs the `.ts` file itself (type stripping) as CommonJS, so an
    ES import of its names throws (`does not provide an export named`), where the compile's ES module
    would answer: refused (C01), `global module (a .ts file under "type": "commonjs" (the nearest
    package.json, <path>): Node runs it as CommonJS, the subset compiles a .ts file as an ES module)`;
    fixtures `ms2/x22` and, for the CLI, which now reads a `.ts` file's nearest `package.json` from disk
    too, `x24`. Under `"type": "module"`, no `"type"` or no `package.json`, a `.ts` file
    compiles as before (`ms2/x23`).
  - **`const|let|var X = require('<literal>')`** (one declarator, on one line) of a compiled CommonJS
    module of the call (resolved as Node's CommonJS does, against the files on disk: the file,
    `<spec>.js`, `<spec>.json`, `<spec>.node`, then the directory: its `package.json` `main`,
    `index.js`, `index.json`, `index.node`; J105-MSX: the first that exists is the one Node loads,
    so when it is not a compiled module, such as a `.json` file, an addon or a directory whose
    `package.json` names a `main` the call has no text of, the require is refused (`global require: require`), never bound
    to a later candidate; the CLI looks on disk, the library takes `Options::exists`. J105-MO1 (C02): a directory whose
    package.json text the call has loads its `main` as Node does (as a file, then as a directory; a `main` naming
    nothing falls back to `index.js`, Node's DEP0128; a `main` that is not a string is ignored), and a bare
    `require('<package>[/sub]')` of a package the call maps (`--package <package>=DIR`, no export map given) whose
    `package.json` it has resolves as Node's CommonJS resolver does: its `exports` matched with the conditions
    `require`, `node`, `node-addons`, `module-sync`, `default` in key order (strings, arrays, condition objects,
    subpath maps, `*` patterns), else `<sub>` as a file then a directory, else `main`, else `index.js`
    (`cjs::package_entry`; an `import` of such a package takes the conditions `import`, `node`, `node-addons`,
    `module-sync`, `default`; fixtures `mo1/r3_closure`, `mo1/r3_not_exported`). J105-MOX (MOR B2): every branch of
    Node 26's `resolvePackageTarget` / `packageExportsResolve`, error branches included: a condition whose target is
    `null` stops the search (no fall-through to a later `default`); an array goes past an invalid or `null` entry;
    where Node throws, the require or import is refused with Node's reason and error code (`global require (<why>
    (Node: ERR_...))`, C01; `import of <name> from <spec> (<why> ...)`, C02): a subpath (or main) not exported
    (ERR_PACKAGE_PATH_NOT_EXPORTED), a target without `./` or with a `.`, `..` or `node_modules` segment
    (ERR_INVALID_PACKAGE_TARGET), an `exports` object mixing `.`-subpath and condition keys or a numeric condition key
    (ERR_INVALID_PACKAGE_CONFIG). A directory's `main` resolves against the directory as `path.resolve` does, so it may
    leave it (`"main": "../impl.js"`); a package's `main` that leaves the package's directory is refused (the call maps
    the directory only). Fixtures `mo1/r3_r01_null_condition`, `r3_r02_node_addons`, `r3_r04b_pattern_null`,
    `r3_r08b_sugar_sub`, `r3_r10_cond_bad_target`, `r3_r11_rel_dir_main`, `r3_r12_mixed_keys`.
    `scripts/corpus/run.py` compiles a vendored package's `[[dependency]]` closure in the same call this way): an import of its `module.exports`
    written where the statement stands, so the module runs there, once (Python's module cache), and
    `X` is `module.exports` as it is then. Known loud difference (J105-MSX, MSR m3): `X` is an import, not a `var` or `let`, so a function that module-time code runs before the statement and that reads `X` gets Python's `NameError` (a JS `catch` does not see it) where Node gives `undefined` (`var`) or a `ReferenceError` (`let`) (MSR probes t13, t14). `const { a, b: c } = require(...)` and
    `module.exports = { k: require(...), k2: name, k3: <literal> }` likewise, through a fresh name;
    J105-G1A: also `module.exports = require(...)` and a spread `...require(...)` in that literal
    (Node's lexer reads both as re-exports; fixtures `g1a/cjs13`-`cjs16`).
    J105-MOX (MOR, qs closure `gopd`): a `var` or `let` such a require initializes that the module
    writes again (an assignment or `++`/`--` of the name, outside a member access, anywhere in the
    module: `$gOPD = null` in a `catch`) is bound through a fresh name as well (`var X = _rq0`), so
    it is the module's own binding and the write is its own (until J105-MOX refused as `assignment
    to a module-level name`); fixtures `mo1/g1_require_var_written`, `mo1/g2_require_var_fn_write`.
  - **`module.exports = E`** as a module's only CommonJS export is its `default` (an importer keeps
    what it knows of a class, function or `const` `E`). Any other use of `exports` /
    `module.exports` (`exports.x = v`, `module.exports.x = v`, `exports = module.exports = {}`,
    `const x = exports.k = v`, reassigning `exports` alone, reads in functions): both are module
    bindings of one fresh object from the module's start; a require hands it over as it is then (a
    cycle sees the partial object, as in Node).
  - **Module-level `const { a, b: c } = x`** (`x` a name; no rest, default, computed or nested
    pattern): `x` read once, V8's TypeError on `null` / `undefined`, each property read as `x.a`.
    J105-GY5: any other pattern in a module's `const`, `let` or `var`, exported or not, is lowered as a
    function's is, into the module's names; each name is bound once its value (default included) is whole, so
    a function a default calls finds it in its dead zone, as in JS.
  - **An ES import of a CommonJS module**: `import X from` is its `module.exports` (J105-MSX: as the
    module's body left it, `_js_esm_default`, which Node's ES wrapper holds: a later
    `module.exports = ...` changes what a `require` returns, not the import; fixture `ms2/x21`).
    **A named import** `import { x } from` (J105-G1A row 3) offers the names Node's CommonJS export
    lexer (cjs-module-lexer's rules) finds in the module's text, ported over oxc's tokens in
    `lower/cjs_names.rs`: `exports.x` / `module.exports.x` / `exports['x']` followed by `=` (one
    character: `==` and `===` count, `+=` does not), `module.exports = { a, b: c, 'd': e, ...f }`
    up to its first property of another shape, `Object.defineProperty(exports, 'x', { [enumerable:
    true,] value: ... })` and its two getter shapes, and the names of a re-exported compiled
    CommonJS module (`module.exports = require('m')`, `...require('m')`; a later
    `module.exports =` forgets them); `"module.exports"` is the default. The values are read off
    `module.exports` ONCE, when the first ES import of the module evaluates (`_js_ob_cjs_ns` in
    `_object.py`, written after that `from` line): an own property through [[Get]] (a getter
    runs; one that throws reads `undefined`), a name found but not own `undefined`, a later write
    unseen. Refused (LOUD): a name the port does not find (Node's link-time `SyntaxError: Named
    export 'x' not found`, or a lexer form the port does not take, such as TypeScript's
    `__exportStar`: the port finds a subset of the lexer's names, never more), and every named
    import of a module whose text a character lexer may read otherwise (a regular expression or a
    division in a spot it may misjudge). J105-G1X (G1R m2): where the module (or one it re-exports)
    holds TypeScript's `__exportStar(...)` / `__export(...)` or Babel's `Object.keys(_m).forEach(...)`
    loop, the refusal names that form (`... is a re-export form the subset does not port, and the name
    may come from it`), not Node's SyntaxError, which Node may not throw. Fixtures
    `g1a/cjs01`-`cjs28`.
  - **Sloppy mode** (J105-MOX, owner ruling Q-MOR-1 (A), 2026-12-22): a CommonJS module without a
    `'use strict'` directive compiles (until J105-MOX it was refused whole, `global module (a CommonJS
    module without a 'use strict' directive runs in sloppy mode, ...)`). In it, outside every class
    body (strict in every module), a property write that fails is ignored as sloppy mode ignores it,
    where strict code throws Node's TypeError: a write to a frozen object or array (also its counted
    loop's store, which then takes `_js_put_sloppy`), to a primitive (`s.length = 1`, `n.p = 1`), to a
    `Map` / `Set`'s `size`, to a getter-only accessor, as `=`, a compound or logical assignment, `++` /
    `--` (each answers what Node answers) (`_js_put_sloppy`, `_js_set_sloppy`,
    `_js_prop_update_sloppy`, `_js_update_at_sloppy`; `Lowerer::sloppy_at`), and a `delete` that
    fails is `false` (`_js_delete_sloppy`); a write to `null` / `undefined` throws in both modes. A
    built-in that writes (`push`, `Object.assign`, `Object.defineProperty`) throws in both modes, as
    in Node. Sloppy `this` (a plain call sees `globalThis`, a primitive boxed) and `arguments`
    aliasing have no compiled site: `this` outside a class and `arguments` are refused in every module.
    Every other construct strict mode rejects is refused where it stands, `sloppy-mode syntax
    (<what>)` (C01): a legacy octal or leading-zero number, an octal escape in a string, a `with`
    statement, `delete` of a name, a repeated parameter name, `eval` / `arguments` bound or assigned, a
    name strict mode reserves used as a name, and a `'use strict'` string (as a function's first
    statement it makes that function strict) (`cjs::sloppy_syntax`, from the tokens: oxc's parser does
    not check these). Strict modules are written as before. Fixtures `mo1/q1_sloppy_writes`,
    `q2_strict_control` (the same module with `'use strict'`: Node's TypeErrors), `q3_sloppy_syntax`,
    `q4_strict_legal` (strict-legal forms the scan must not flag), `q6_sloppy_module_level`,
    `q7_sloppy_loop_fn`; the four object-inspect files of the qs closure lose their whole-file line
    and keep only their per-site lines (owners FM4, BY, RF).
  - Refused (C01 sentences): a module that binds `require`, `module` or `exports` itself; a require of a module in an import
    cycle before a `module.exports = <declared name>` (`global require (a require of a module in an
    import cycle before this module assigns module.exports, where Node hands the cycle a partial
    exports object)`); a named import Node's lexer does not offer (`global module (an import of <x>
    from the CommonJS module <spec>: Node's CommonJS export lexer does not find that name, ...)`,
    `global module (an import of <x> from the CommonJS module <spec>, whose export names Node's
    CommonJS lexer may read otherwise: ...)`, J105-G1A), a namespace import of a CommonJS module
    (`global module (a namespace import of the CommonJS module <spec>: ...)`) or one in an import
    cycle; a CommonJS module that does not parse as a
    module (`global module (a CommonJS module the compiler cannot read as a module: ...)`); a `.ts`
    file under `"type": "commonjs"` (`global module (a .ts file under "type": "commonjs" ...)`, above).
    `require(expr)`, `require` read as a value, a require inside a function, inside another
    expression, of a module that is not compiled or of an ES module, `module.id` and other `module`
    members, `__filename`, `__dirname` and top-level `this` keep their `global require` /
    `global module` / `this outside a class` refusals.
  - A cycle that reads a `module.exports = <expression>` before it is assigned (Node reads the
    partial `{}`) stops at run time with Python's `ImportError` (fixture `p11`), never another value.
- J105-MO1 (C01, fixtures `tests/fixtures/mo1/r1_*`): **`module`, `exports` and `require` in an ES
  module**, which Node gives no such bindings. The module must be one Node runs as an ES module for
  certain (`esm::esm_for_certain`): a `.mjs` / `.mts` file, a `.js` file the compile reads as one
  (above), or a `.ts` file under `"type": "module"` or with a value `import` / `export` statement
  (type stripping removes type-only forms first, so with no `"type"` Node detects it by such a
  statement; a `.ts` file with none is CommonJS for Node and keeps its `global module` refusal).
  There, with no binding of the name in scope, `typeof module` (also inside `typeof x === "..."`
  tests) is the string `"undefined"`, written as such (no read), and a read throws Node's
  `ReferenceError: module is not defined` where it stands (`_js_not_defined`), before the rest of
  its expression runs (`exports.x = f()` never calls `f`, `require(g())` never calls `g`), which a
  `catch` sees as Node's. An assignment to the name stays refused. J105-MOX (MOR M3): Node adds
  ` in ES module scope` (and `, you can use import instead` for `require`) to a `ReferenceError`
  whose message is exactly `<g> is not defined`, `g` one of `require`, `module`, `exports`,
  `__filename`, `__dirname`, when it escapes a module's evaluation (the error object is changed in
  place; a `catch` inside the module sees the plain text). A compiled module whose module-time
  code may raise one (its own code reads such a global or spells `is not defined`, or it imports a
  module with such a site in a function, transitively) runs its top level inside `try: ... except
  BaseException as _js_escaped: _js_esm_scope(_js_escaped); raise`, which makes the same change;
  a module with no such site is written as before (bantamkit's output does not move). Fixtures
  `mo1/r1_module_level_throw`, `mo1/m3_*`. Two parts of Node's text stay out: the further hint Node
  adds when the job's root module is a `.js` file under `"type": "module"` names that
  package.json's absolute path on the host (`This file is being treated as an ES module because
  ...`), which a Python program has no counterpart of (loud: the printed message lacks it); and
  the form for a module with top-level await (ERR_AMBIGUOUS_MODULE_SYNTAX), which the subset does
  not compile. A message that is computed (`"exports is not" + " defined"`) is not seen as a site:
  loud as well (the printed message lacks the suffix).
- J105-MO1 (C02, fixtures `mo1/r2_*`): **one namespace object per module**, as Node's: every
  `import * as ns` and `export * as ns` of a module reads the one object the module holds
  (`_js_module_ns`, made on first use), so `a === b` of two importers' namespaces is `true`.
  `export * as ns` binds no local name: a module that also spells `ns` as a name is refused
  (`export * as a namespace, ns, which the module also spells as a name (export * as binds no local
  name)`), and one of a module not compiled in the call exports a stand-in (J105-EV2, the row above; zod's
  `export * as locales from "../locales/index.js"`: the corpus vendors zod's `v4/core` only). `ns[Symbol.toStringTag]` (`"Module"`) is not modelled: refused.
- J105-MA1 (C02): `export default <expression>`, `export default function f` / `class C`,
  `export * as ns` and `ns.x` of a namespace import are compiled as the forms above by a rewrite of
  the module's text that keeps every byte offset (`src/esm.rs`), so diagnostics and function source
  texts still read the source itself. J105-MAX: a namespace whose name any binding of the module
  also binds (a parameter of a function, arrow, method or constructor, a catch parameter, a `for`
  head, a destructured name, a declaration; found by a walk of the module's syntax tree) is not
  rewritten: `ns.x` reads the namespace object, so a parameter that shadows `ns` is read as the
  parameter (fixtures `modules_esm/ns_shadow_*`). A namespace import is a module-level name, so a
  block, loop or destructured local of its name is refused as a `local binding that shadows a
  module-level name`, as for a named import.
- J90-2: two (or more) modules of one run may import each other (an import cycle: `hotindex.ts`
  and `memory/store.ts`). An import whose module imports this one back, directly or not (value
  imports only), is written at the END of the Python module (`from .m import a  # noqa: E402`), on
  every side of the cycle, so Python can import the cycle from either side with no name unbound. A
  name of the cycle may not be read while a module is executed (a module-level `const` / `let`
  initializer): refused, `module-level use of <name>, imported in an import cycle`.
  J105-MO1 (C02, fixtures `mo1/r4_*`, `modules_esm/cycle_module_level`, `ms1/p34`): such a read is
  compiled by ordering the cycle as Node does (an **ordered cycle**, `ModuleCtx::ordered_cycle`:
  every module of a cycle one of whose modules reads a name of the cycle at module level, or
  runs at module level a function that may read one, through every function it calls, as
  J105-MA2 hoists by; a cycle with no such read keeps the J90-2 form above, so its output does
  not move). Node links
  every module, then evaluates them in the post-order of the import graph from the entry; Python's
  import runs the same depth-first order when every import stands before the body in source order,
  so in an ordered cycle each module writes, in this order: its `var`s (`undefined`), its function
  declarations (Node initializes both when it links the module), a stand-in for each module of the
  cycle it reads (`_JsPendingModule`, which looks the module up among the loaded ones until the
  import binds it), its `__getattr__` (`_js_cycle_getattr`), then its imports (`# noqa: E402`), then
  the rest of its body. A binding of a module of the cycle is read through that module's object at
  every read (`_jsm_<leaf>.<name>`, every fact kept); one its module has not initialized yet is
  missing there, and the module's `__getattr__` raises Node's `ReferenceError: Cannot access '<name>'
  before initialization`, naming the importer's own binding (a renamed import or a namespace member
  reads through `_js_cycle_get`, which names it). J105-LMF7: the object of an `index.ts` that is this
  module's own package or one above it is `_jsm_ = __import__("", globals(), None, ["__name__"], n)`,
  `n` its dots (`from . import  as _jsm_` did not parse). A re-export of a module of the cycle is an
  indirect binding served by `__getattr__` from the module it names, looked up among the loaded
  modules. So whichever module Python imports first, the cycle evaluates as Node's does with that
  module as the entry (fixtures: each module of a 2- and a 3-module cycle as the entry;
  `mo1/r4_fn_at_module_time*`: a function run at module time, at START Python's `NameError`).
  J105-MOX (MOR M1, M2): a partner may run any function declaration of an ordered module (an
  export, or a value it was given) while the cycle evaluates, before that module's own `let`,
  `const` and class bindings run and before its imports at the mark bind (a module outside the
  cycle that it imports after the partner has not run yet, as in Node). Every such name a function
  may read, through every function it calls, is in the module's `_JS_TDZ_NAMES` table, so the read
  is Node's catchable `ReferenceError: Cannot access '<name>' before initialization` (the importer's
  name), and a plain write of such a `let` from a function is checked where it stands
  (`_js_tdz_put`: after its value is evaluated, innermost target of a chain first; not when the
  right side always reads the binding itself, which raises there first, `count = count + 1`; a
  checked plain write costs about 35 ns, `J105-MOX-scripts/perf-write.txt`). Fixtures
  `mo1/r4_own_let_via_fn`, `r4_own_class_tdz`, `r4_default_param_tdz`, `r4_let_write_tdz`,
  `r4_let_rw_tdz`, `r4_third_module_tdz`, `r4_import_order_c_first`; at START a `NameError`, or a silent write.
- J105-MO1 (C02, row 5): the `node:` module seam. `import { x as y } from 'node:<module>'`, with no
  host adapter for it, binds `y` to the dictionary rows of `node:<module>.x` when the dictionary
  has a row group for the module (`dictionary/node/<module>.toml`, `docs/compiler/dictionary.md`
  2.2): a call `y(...)` is the row's helper, as a global's row is written (fixtures `mo1/r5_*`,
  with the test group `tests/fixtures/dictionary/node/buffer.toml`). An export with no row keeps
  `import of x from node:<module>: no compiled module and no declared adapter`.
- J90-3: a RE-EXPORT, `export { a, type T } from './m.js'` (`storage/index.ts`), binds each value
  name as `import { a } from './m.js'` would (a compiled module of the run, at the end of the module
  when it is in a cycle, or an adapter row) and exports it; a type is dropped. A renamed re-export,
  and a name neither a compiled module nor an adapter row provides are refused. ADLC B3 (#27):
  another compiled module of the call can import a name THROUGH a re-export from a compiled module
  (the export tables are closed over re-exports, `close_re_exports`); a class imported that way is
  refused (`import of the class K through a re-export in ./m`: import it from its declaring module),
  since its declared fields and Error ancestry are keyed by that module.
- ADLC B3 (#27): `export * from './m'`, `m` a compiled module of the call, exports every value and
  type name `m` exports (through its own re-exports too, chains and cycles included) but `default`
  and the names the module exports itself; each value is imported from `m` and exported, as
  `export { a } from './m'` would be. A name two `export *` provide from different declarations is
  ambiguous and exported by neither (an import of it is refused as one the module does not export,
  as TypeScript refuses it), unless an explicit `export { a } from` names it. `export type *` is
  erased. `export * as ns`, an import attribute, a source that is not a compiled module of the call,
  and a kept async function are refused.
- J90-3: a CONSTANT of a namespace-imported Node module (`path.sep` under `import * as path from
  'node:path'`) is its adapter row of kind `Constant`, read by name; any other member read of the
  namespace stays refused.
- Any other import resolves only through the HOST's adapter table (#337): the `[[adapter]]` rows
  of the file `--config` names (`src/host.rs`; the compiler declares no row of its own). A row
  names the TypeScript module (or a Node global such as `TextDecoder`), the name, the Python name
  in the host's `adapter_source` (`--emit-adapters <file>` writes it, importing the runtime from
  `--runtime-module`), and the reason the hand-written Python is the same function; a row with no
  reason is refused when the file is read. See [generic adapters](adapters.md).
- J87-3: a Node builtin module (`import { join } from 'node:path'`) is looked up in the same table
  under its specifier (`node:fs`, `node:path`); `process.env` is a global row.
- An import with no compiled module and no row is a compile error naming it:
  `<path>:<line>:<col>: unsupported import of pyRepr from ./pyfs.js: no compiled module and no declared adapter: pyRepr`.
- ADLC B3 (#27): `export default <name>;`, `name` a class, function or `const` the module declares,
  exports `name` as `default` (no code: the Python module binds it under `name`'s Python name).
  `import X from './m'` (alone, or with named imports: `import X, { y } from './m'`) binds `X` to
  what `m` declares under that name, every fact of it kept (a class's methods and Error ancestry, a
  function's answer), as `import { name as X }` would. A named import of a name the module exports
  only as `default`, and `default` through `export *`, are refused as names the module does not
  export. Any other `export default` (an expression, `export default function`/`class`, an imported
  or `let` name) is refused: `export default of anything but a class, function or const this module
  declares`.
- ADLC B3 (#27): a function's overload signatures (`function f(x: number): number;` before
  `function f(x: any): any { ... }`) are types: erased when the module implements the function,
  whose own declared return type is the one other modules read. An overload signature with no
  implementation in the module, and a `declare function`, stay refused.
- Renamed exports and re-exports (`export { default as X } from` included), namespace imports, and
  side-effect imports are refused.
- J89-4a: an `ImportedClass` row (`HotIndex`, `ColdIndex`) is a class whose methods dispatch
  (`_js_invoke`, or `_js_dispatch` where a builtin shares the name) only in a module that imports
  it, so its method names do not turn every `Set.add` of the call into a dispatch; naming one of
  them as a value is not refused at compile time (`pool.names` of a plain object reads the
  field), and on an instance the runtime refuses it (`_js_object_get`). `Buffer.byteLength(s,
  'utf8')` is a global row; `statSync(p, {bigint: true})` answers `BigIntStats`.

## Names

- A module-level **exported** name is `snake_case(name)`: `touchesRefusal` -> `touches_refusal`,
  `plan` -> `plan`. An acronym run is one word (`parseJSONValue` -> `parse_json_value`); an
  all-caps name (`MAX_WIDTH`) is kept.
- A module-level **non-exported** name is `_` + `snake_case(name)`: `readNodes` -> `_read_nodes`.
- J86: a class keeps its name (`PyScalar`), with `_` when it is not exported (`_Emitter`); its
  members keep their JS spelling (`self.bestWidth`, `def writeIndent(self)`), because a
  reflective read looks them up by that spelling. J105-LMF7: a class name Python cannot spell or
  reads as something else is respelled as a function's is, below: `$Reg` -> `_jsx_24526567`, an
  exported (or default, or imported-under-that-name) `None` -> `None_`, `self` -> `self_`, and any
  name of Python's `builtins` (`len` -> `len_`, `TimeoutError` -> `TimeoutError_`). `$Reg` was a
  Python SyntaxError with exit 0 (zod's `$ZodRegistry`), the others were refused (J105-NKX, B2).
  What JS sees (`.name`, `String(C)`, `console.log`, a namespace's keys) stays the source's name
  (`_js_name`). Fixtures `lw_py_names`, `nkx/r16`, `r39`, `r40`, `x06`-`x08`.
- A local or parameter is `snake_case(name)`: `nodeId` -> `node_id`.
- A name holding a `$` (a JavaScript identifier character, none in Python) is `_jsx_` and the hex of
  its UTF-8 bytes, whatever its place: `$0` -> `_jsx_2430`, `$` -> `_jsx_24` (J105-NGX, driver gate,
  semver's `($0, from, ...) =>`; until then `$a` was written as it stands, Python that does not parse).
  J105-LMF7: so is a name holding any other character JavaScript takes and the floor Python (3.11,
  Unicode 14.0) does not: U+200C and U+200D, `゛`, `・`, a letter of a newer Unicode, a letter Python
  takes only after the first place (`ำ` first). The list is `src/pyfmt/idchars.txt`, written by
  `scripts/gen-idchars.mjs` from Node and Python 3.11.
- A parameter of a function in a JavaScript module (`.js`, `.mjs`, `.cjs`) defaults to `undefined`
  and extra arguments go to `*_js_extra` (J105-FM2 `param_defaulted` / `extra_params`): no type
  checker held its calls to the parameter count. Fixture `ngx/g1_js_missing_arguments` pins both
  directions for direct calls of a function, an arrow, a constructor, a method and a static method
  (J105-NGX, driver gate, semver's `createToken(name, value)` of a three-parameter function).
- A Python keyword gets a trailing `_` (`lambda` -> `lambda_`); so does any name (J89-2: a
  local or parameter too, not only a module-level name) that would shadow a builtin the runtime
  support or a generated body calls (`len` -> `len_`, `type` -> `type_`): since J87 a function
  body itself spells `type(x) is str` in its guarded entry, so a parameter named `type` made the
  guard call the string. J105-NKX (NKR B1): so does `self` (and `ｓｅｌｆ`, which Python reads as
  `self`), the name every emitted method binds its instance to: a method's local or parameter
  `self` replaced the instance, silently, and a module-level `self` was hidden inside every method
  (fixtures `nkx/r25`-`r47`, `x01`, `x02`, `x11`, `x14`). An attribute or object key `self` keeps
  its spelling (`nkx/x04`). J105-LMF7: so do the runtime's public names (`run_loop`, `JsRejected`,
  `JsNeverSettles`, `JsUnhandledRejection`), which a one-file output holds beside the source's (`lw_py_names/loop`). No emitted code binds `cls` (a static method is a `@staticmethod`).
  J105-FX1 row 6: `format` (a body spells `n.toString(16)` as `format(n, "x")`), `AttributeError`
  (the module `__getattr__`) and `ImportError` (package mode's import check) join that list
  (fixtures `fx1/r6_*`). J105-FX2: `format` leaves it again, and no name is added for a builtin
  only the runtime calls (`map`, `filter`, `next`, `sum`, `round`, `zip`, `tuple`, `hasattr`,
  `open`, `bytes`, the exceptions it catches, ...): the runtime reads each through its own alias
  `_js_b_<name>`, bound at its top before any generated code runs, and a body spells
  `n.toString(16)` as `_js_b_format(n, "x")`. So an exported `sum`, `map` or `format` keeps its
  public name and shadows nothing, in an inlined runtime too (`tests/fx2_builtin_aliases.rs`,
  which also holds every runtime function to the rule; fixtures `fx2/r6d`, `fx2/a1`). A
  dead-zone read of such a module-level name is still refused (above; `ms2/x14` is again).
- Two different source names that fold to one Python name: J105-MA3, a local or parameter whose
  spelling another source name claimed first (a module name `_boolean` and a local `_Boolean`, two
  locals `coll` and `Coll`, an import `Symbol` and a parameter `symbol`), and a private module name
  no export names (`function v4` and `function _v4`), get a spelling of their own,
  `_jsa<n>_<name>` (`n` counts them in claim order; fixture `ma3/t37`). Two exported names that
  fold stay refused (`name collision`): another module imports each by its spelling.
- J105-LMX3: `f.name` and `String(f)` are the source's (an escape in a name is its letter): the sidecar finds a `def` by the
  name CPython keeps, in NFKC (`pyfmt::py_nfkc`).
- J105-NK1: Python reads every identifier in NFKC, so `ﬁx` and `fix`, `ｘ`, `𝐱` and `x`, `ſ` and
  `s`, `K` (U+212A) and `K`, `é` and `e` + U+0301 are one Python variable where JS keeps them apart.
  Every check above compares the name Python reads (`pyfmt::py_key`: NFKD in the canonical order,
  from the table `scripts/gen-nfkc.py` writes out of Python 3.15's `unicodedata`, Unicode 17.0; no
  Python runs at compile time), not the spelling: two names it folds get the `_jsa` spelling where
  the name is private (a local or parameter, beside a module name, an import or another local; a
  private module name) and are refused, `name collision under Python's NFKC`, where the spelling is
  fixed (an exported name, a class name, two import bindings).
  The keyword, builtin and `_js` tests read it too (`ｌｅｎ` -> `ｌｅｎ_`, `_ｊｓ_get` -> `_jsv_ｊｓ_get`).
  A name keeps its spelling otherwise: where JS shows it, Python reads the same string (an
  object key, a namespace key, an Error's `name`) or the subset refuses it (a non-ASCII class
  member key).
- Identifiers starting `_js` (in any case: `_js`, `_Js`, `_JS`, ...) are reserved for the runtime support: a source name with that prefix is spelled `_jsv<snake_case>` (`_jsFoo` -> `_jsv_js_foo`), a spelling no other source name and no runtime or compiler name takes (J105-MA2; it was refused). J105-LMF7: `_jsv` also goes before a name that becomes one of the runtime's only by its `_` (a private `js_get`, `mypyc_attr`, `class JsObject`, `class ClassVar`: it replaced the runtime's name in its module), and before one with two leading underscores (`__x` -> `_jsv__x`, a private `class _Node` -> `_jsv__Node`, `__name__` -> `_jsv__name__`): inside a `class` body Python reads `__x` as `_C__x` (a NameError), and `__all__`, `__class__`, `__debug__` are its own. A `{ ... }` block twin of a `let` is `_jsb<n>_<name>` (J105-MA2).

## Output

- Line 1: `# Generated by crabpot from <path>. DO NOT EDIT: ...`; line 2:
  `# source-sha256: <sha256 of the source bytes>`; line 3: `# ruff: noqa: E501, B023`.
  E501 because generated lines are not wrapped; B023 because the only lambdas are callbacks a
  helper calls before the enclosing statement finishes, so a loop variable they read is never
  stale.
- Deterministic: the same source bytes give byte-identical output, from any working directory.
- By default the runtime support (`python/crabpot/runtime.py`, pure standard library) is inlined, so the
  module stands alone. `--runtime-module <module>` imports the helpers the module uses from
  `<module>` instead, and `--emit-runtime <file>` writes the support module to `<file>`.
- J86: with `--out-dir <dir>`, every input becomes `<dir>/<stem>.py`; imports between them and
  from the adapter module (`--adapter-module`, default `._crabpot_adapters`) follow the runtime
  import. `--emit-adapters <file>` writes `src/adapters.py`, importing the runtime from
  `--runtime-module` (default `._crabpot_runtime`). Adapter classes subclass the runtime's
  `_JsObject`, so modules that use them import the runtime rather than inline it.

## Async functions (J103-C1, owner ruling R1 2026-12-11; the mixed mode, J103-UM1..UM5)

**Package mode (J105-AS1; [async-model.md](async-model.md)).** A compile call with no host file
lowers the async forms below to the promise model. Everything after this table describes host-row
mode (a call with a host file); it stays exactly as written, and its emission is byte for byte
J103's.

| TypeScript (package mode) | Python | Node's answer, kept |
|---|---|---|
| `async function f(...)` (module level, nested declaration, instance or static method) | the body is a generator `_js_ab_f` (`await e` is `(yield e)`); `f(...)` is a `def` of the same parameters answering `_js_async(_js_ab_f(...))`, or `_js_async_sync(_js_ab_f, ...)` for a body with no `await`; a method's body is read through its own class (`C._js_ab_m`; `__class__._js_ab_m` for a class made in a function or where a parameter is named `C`) | the body runs at the call up to its first `await`; the rest runs from crabpot's job queue (ECMA-262 order: a02-a06, a30, a31, a41) |
| `await e` | `(yield e)`; `_js_step` resumes one job after a promise or a non-thenable settles (the fast path) and two after a thenable (NewPromiseResolveThenableJob) | a02, a03, a04 |
| `await` on the right of `&&` / `\|\|` / `??`, in a ternary, an array, an object, a template, an argument | inline (the walrus path), never a lambda; an `await` the lowering would have to write inside a lambda is refused (`await inside an expression the lowering writes as a lambda`) | b03, b22 |
| `try { ... await ... } finally { ... }` in an async body | the `finally` runs behind a guard (`_js_finN`): a body Python drops while suspended does not run its JS `finally`, as JS never does | b02 |
| `throw v` in an async body, an executor, a `.then`/`.catch`/`.finally` handler, `Promise.try`'s callback | an Error as itself; any other value rejects with exactly that value (`_js_throw`), `null` too | a40, b23 |
| `new Promise(executor)`, `Promise(...)` without `new` | `_js_p_new(executor)` (the executor runs at once; a throw after a resolve is ignored; a self resolution rejects with V8's TypeError); `_js_p_no_new(...)` raises V8's TypeError | a19, a20, a53, a57, b28, b29 |
| `p.then(f, g)`, `p.catch(g)`, `p.finally(h)` (not optional) | `_js_p_then(p, "<callee text>", f, g)` ...: a promise's own method, any other receiver's member of that name (a user thenable), decided at run time; a non-callable handler passes the value through | a11, a12, a35, a36, a50, b17, b18 |
| `Promise.resolve`, `reject`, `all`, `allSettled`, `race`, `any`, `withResolvers`, `try` | `_js_p_resolve` ... (any iterable; `any` rejects with an `AggregateError`, `x instanceof AggregateError`) | a09, a21, a22, a43, b05-b10 |
| a thenable (a plain object, a class instance with a `then` method, field or a `then` assigned in its constructor) | adopted by `await`, an async `return`, `Promise.resolve` and a handler's return | a04, a29, b11, b21, b33, b34 |
| `x instanceof Promise` | `_js_p_is(x)`: exactly a `_JsPromise` | a38, b12 |
| a binding typed `Promise<T>`; an async call anywhere; an async function as a value | allowed: a promise is a value like any other | b16 |
| an unhandled rejection (none handled by the end of the job checkpoint) | a compiled program entry prints Node's line on stderr and exits 1 (`_js_p_main`, the footer `if __name__ == "__main__"`) | a16, b19 |
| a Python caller of an export | gets a `JsPromise` (owner ruling Q-P6-1 (B)): `.result()`, `await` (asyncio), `run_loop()`; a rejection raises the very Error, or `JsRejected(reason)`; `JsNeverSettles` when nothing can settle it; work left queued when an importing interpreter exits is not run, and one stderr line names it (Q-AS0-1) | `tests/as1_promises.rs` |

| an async arrow, an async object-literal method, an async member or a Promise-callable binding read as a value (J105-AS2) | an ordinary function value: a nested `def` (or a module-level `def`) whose body is a generator, answering `_js_async(...)`; `Object.prototype.toString` and `.constructor.name` answer `AsyncFunction` | a32, a45, a46, a52, c01-c05, c14 |
| `setTimeout`, `setInterval`, `setImmediate`, `clearTimeout`, `clearInterval`, `clearImmediate`, `queueMicrotask` (J105-AS2) | the `_async` runtime's `_js_p_set_timeout` ... on the agent loop: Node's timers phase (one list per duration, `listOnTimeout`'s fixed `now`, a microtask checkpoint after every callback), then its check phase (a snapshot of the immediates); a `Timeout` has `ref`, `unref`, `hasRef`, `refresh`, `close` and `+t` as its id; an arrow handed to a timer is lowered as a handler; a program entry waits 1 ms before its loop when it made timers (Node's ES-module start-up) | t01-t07, t11, t14-t19, t26, t27, c06-c12, c15 |
| a delay Node warns about (`< 0`, `NaN`, `> 2**31 - 1`) | Node's warning on a later tick and a delay of 1 (J105-ASX, merge of NG's `process.emitWarning`); a loud `TypeError` in a synchronous call from Python, which has no later tick | t08, t20 |
| `for await (const x of E)`, `for await (const [k, v] of E)` in an async body (J105-AS2) | GetIterator async (`_js_p_fa_open`): an async generator; an object whose `@@asyncIterator` answers an iterator (through the symbol hook RF fills); else a sync iterable behind CreateAsyncFromSyncIterator, each value awaited, a rejected value closing the sync iterator first. Each `next()` is awaited and its result checked (`Iterator result X is not an object`); `break`, `return` and a generator's return await the iterator's `return()` and check its answer, a JS throw awaits it and drops what it does. V8's TypeErrors for null, undefined (`Cannot read properties of X (reading 'Symbol(Symbol.asyncIterator)')`) and a value that is not async iterable (`x is not async iterable`, `f(...) is not a function or its return value is not async iterable`) | g01, g08, g10, c16, c17, c20 |
| `async function*` and an `async *m()` class method (J105-AS2); an object-literal `async *m()`, an `async function*` or `async function` expression and a nested `async function*` declaration (J105-ASX, fixture c24; `[object AsyncGeneratorFunction]`) | a `_JsAsyncGenerator` over a generator body: `next`, `throw`, `return` answer promises from a request queue (AsyncGeneratorEnqueue / DrainQueue / AwaitReturn); `yield v` and `return v` await `v`; a `return()` at a `yield` runs the body's `finally` blocks; `yield*` delegates `next` / `throw` / `return` to an async iterable; `[object AsyncGenerator]` | g02, g03, g06, g07, c18, c19, c21, c22 |

| a host callback (a parameter of a module-level function or a method, called by compiled code, also from a closure) answering a Python coroutine or another awaitable that is not a JsPromise (J105-ASX, ASR M1) | `_js_host_answer` closes it and raises `TypeError: crabpot: a callback answered a Python coroutine ...` where the call answers, whatever JS then does with the value; only an untyped parameter or one annotated as a function answering `void`, `unknown` or a `Promise` is checked (a callback typed to answer `number`, an object or `any` is not: its typed code is unchanged); a callback read from an object or a collection (`opts.cb()`, `fns[0]()`) is not checked, and its coroutine is still seen loudly where it reaches `await`, `.then`, a combinator or `resolve` (`_js_p_foreign`) | as1_promises |
| async recursion (J105-ASX, ASR M3) | each JS level is four Python frames (the function, `_js_async`, `_js_p_step`, the body), so under Python's default recursion limit (1000) a chain of awaited async calls passes 198 levels on 3.11 and 248 on 3.12 and 3.15, and one level more raises Python's `RecursionError` (loud, exit 1; a program entry ends with `crabpot: Python's recursion limit was reached ...`; Node passes at 3000). Sync recursion passes 995 levels. Measured by `J105-ASX-scripts/depth/find.py`; the frames are left as they are (the await path's cost is the owner's accepted one) | ASR depth probes |

Still refused in package mode: a `for await` head that is a nested pattern or not a `const` / `let`
declaration; `Promise` itself as a value (`typeof Promise.try`, `Promise.prototype.then.call(...)`)
and `class X extends Promise`. Two orders Node itself does not
fix (a `setTimeout(f, 0)` made in an immediate against the next immediate, two lists due in the
same millisecond) follow the heap: due time, then creation.

**R1 as amended by the owner (2026-12-12, mixed mode 4): async erasure by default; a function the
host file marks kept, because its TS runs work at once, is `async def` in Python, reached from sync
code only through a named boundary.** The host file chooses, per function, one of the kinds below;
the compiler checks every row against the TypeScript and never infers one (mixed mode 1). No
Python public name becomes async (mixed mode 2): a kept body is module-private, an exported one
under the private name `_js_kept_<name>` with its public name a sync `def` or absent (owner ruling
2026-12-13, *Kept exports*), and a host callback is no export. **The Python public name of an
async TypeScript export is sync by ruling**: TypeScript's `await f()` is Python's `f()`.

| kind | host row | TypeScript | Python | reached from | cost (measured, this machine, CPython 3.12.13, Node v26; ms) |
|---|---|---|---|---|---|
| erased (default) | none | `async function`, async method | `def`; `await e` is `e` | as the operand of `await`, anywhere | a plain call (0.000024 per call, pure and mypyc; Node's `await` of an async function 0.000024) |
| kept | `[[async_kept]]` | a top-level `async function` or an instance method (an exported function, or a public method of an exported class, with `public`: *Kept exports*); or a `promise = true` adapter whose Python is a top-level `async def` | `async def`; each `await` a real one | a kept function, a boundary, a host callback | per form inside a running loop (*Concurrent forms in kept functions*, the cost table) |
| boundary | `[[async_boundary]]` | a top-level `async function` (may be exported: it stays a `def`) | `def`; its `await k(...)` of a kept function is `_js_run_sync(k(...))` | sync code | per crossing 0.101 with no loop running, 0.144 when a loop runs (the worker-thread path); pure and mypyc alike |
| host callback | `[[async_callback]]`, on a registration adapter's parameter | an async arrow, an async arrow a `const` holds for one, or a kept function, handed to that parameter in a function body | a nested `async def` (or the kept function) handed over unstarted; the host awaits it on its own loop | the host only | per request 0.053-0.055 (a handler with one kept call), 0.082-0.084 (a handler that samples the client through a kept chain); Node 0.0002 / 0.0005 |

**Choosing the kind for a site (the porting recipe).** (1) A function whose TypeScript runs one
thing at a time is ERASED: leave it alone, and put each I/O call behind an adapter row
(`promise = true` when the TypeScript answers a Promise). (2) A function whose TypeScript runs work
at once (a promise held, combined or chained; `Promise.all` / `allSettled` / `race`; `.then`;
an async arrow; `for await`) is KEPT, and so is every async function it starts or awaits that
itself awaits (the compiler names each one missing). (3) Sync code that needs a kept function's
answer reaches it through ONE boundary per entry point, never in a loop (a crossing costs about
4,000 sync calls). (4) An async function a HOST calls on its own event loop (a protocol server's
request handler, a callback the host awaits while it serves other requests) is a HOST CALLBACK:
the host's registration function gets an `[[async_callback]]` row, and every async function the
callback awaits that itself awaits is kept. A host's loop-bound call (one that needs that loop and
its session, as a server's request to its client does) is a kept adapter, awaited only from kept
code. The sequential lowering of `Promise.all` under erasure is not built (mixed mode 6).

Lowered by erasure: an `async function` (module level) and an async method (instance or static)
are plain `def`s, and `await e` is `e`. The generated Python is synchronous; I/O stays behind the
host's adapters, and an adapter function whose TypeScript answers a `Promise` says so in its row
(`promise = true`, `host.rs`): its Python is the synchronous function answering what the Promise
resolves to. J103-CX: the compiler holds each function row to its TypeScript export when the row's
module can be read (its path relative to the working directory, as the inputs are): `promise =
true` exactly when the export is `async`, declares a `Promise` return, or is a `const` annotated
with a function type answering one. Otherwise the compile stops at the export, with
`adapter row without promise = true, for a function answering a Promise` or `promise = true on an
adapter row, for a function answering no Promise`. A module it cannot read (a Node builtin) is not
checked.

**The rule: every async call is the operand of `await`** (`await f(x)`, `return await f(x)`,
`(await f(x)) * 2`, inside `try` / `catch` / `finally`, a loop, a condition, a template literal, an
argument list). An async call is a call of: an `async function` this module declares or imports
from a compiled module of the call; a `promise = true` adapter (imported, global, or of a
namespace-imported module); a binding (parameter, `const`, `let`) annotated with a function type
answering a `Promise`, directly or through a type alias of one, generic or not (in any module of
the call: `type Sampler = (q: string) => Promise<unknown>`, `type AF<T> = (x: T) => Promise<T>`
used as `AF<number>`); a member any compiled module of the call declares async (an async method;
a class field, parameter property, interface or object-type member typed as a function answering
a `Promise`; a method signature answering a `Promise`). J103-CX: an object type counts wherever a
module-level declaration writes it, at any depth: an alias, an interface, a class member's type,
a function's or module-level arrow's parameters and return, a module-level variable's annotation
(`o: { start(): Promise<void> }`, `{ inner: { start: Fn<void> }[] }`). Members are matched by NAME
whatever the receiver, since crabpot has no type checker: a same-named sync member elsewhere is held
to the rule too (an extra refusal, never a silent difference). J103-H1 (CX-8): except where the receiver's
declared type (an interface, an object-type alias or literal on the binding) makes the member a
property holding a function that answers a primitive (`boolean`, `number`, `string`, `bigint`,
alone or with `null` / `undefined`), where TypeScript lets no async callable stand: `options.ask ??
null` with `ask?: (() => boolean) | null` is read as the sync property it is.

**J103-CX: a Promise-callable binding is called, or read only where the read cannot start a call
unseen:** as the callee of an awaited call; tested against `null` / `undefined` or for truth
(`s === null`, `s != null`, `if (s)`, `!s`, `s ? a : b`, a `while` / `for` test); as the
initializer of a binding, or the right-hand side of an assignment to a binding or member, itself
annotated Promise-callable (`const g: Sampler = s`, `this.send = send`); as the argument for a
parameter annotated Promise-callable of a module-level function or class constructor of the call
(`await relayVia(s)`, `new Relay(s)`; matched by the callee's name, and a name two modules declare
keeps only the parameters both annotate so). Any other read is refused: an alias without the
annotation (`const g = s`), an array or object literal (`[s]`), an argument for a parameter not
annotated so (`call(s)` where `call(cb: (x: number) => unknown)`). So compiled code never holds
such a callable where a call of it would not be checked. An async member is read the same way
in a `null` / `undefined` comparison or a truth test (`if (this.send === null)`, `!this.send`,
J103-CX review F4), and nowhere else.

Under the rule an awaited call has run to its end, its effects and its throw included, before
anything after the `await` runs, on Node and in Python alike, so effects happen in the same order
and the same exception escapes on both sides. Nothing in the subset can create or hold a Promise:

| Refused | Sentence (`unsupported <construct>: <snippet>`) |
|---|---|
| an async call that is not the operand of `await` (dropped, held in a binding, returned without `await`, inside a conditional that is awaited) | `async call anywhere but as the operand of await` |
| an async function (or `promise = true` adapter) named but not called | `async function used as a value (it may only be called, as the operand of await)` |
| an async member read but not called (other than in a `null` / `undefined` comparison or a truth test), or destructured | `async member read as a value (it may only be called, as the operand of await)` |
| J103-CX: a Promise-callable binding read anywhere the rule above does not allow | `Promise-callable binding read as a value (it may only be called, as the operand of await)` |
| J103-CX: an object type written inside a function body, on a binding or in a cast (`as`, `satisfies`, `<T>`), with a member answering a `Promise` that no module-level declaration of the call declares async | `async member of an object type written inside a function (declare the type at module level)` |
| `Promise` itself (`new Promise`, `Promise.all`, the name as a value) | `Promise (each async call is awaited where it is made)` |
| `.then` / `.catch` / `.finally` (unless a compiled class declares the method) | `promise method .then (await the async call instead)` (`.catch`, `.finally`) |
| a parameter, `const` or `let` annotated `Promise<T>` / `PromiseLike<T>`, directly or in a union. J103-CX (review F5): a class field so typed (`p: Promise<number> \| null = null`), or a binding typed through an alias (`type P<T> = Promise<T>`, `p: P<number>`), is NOT refused. Compiled code cannot fill one (every way to make a Promise is refused here), and what a caller puts there can only be awaited, which both sides answer alike (measured by the review: same output) | `Promise-typed binding (an async call is awaited where it is made)` |
| an async arrow function (module `const`, callback, local) | `async arrow function (declare an async function instead)` |
| `async function*` | `async generator function` |
| `for await` | `for await` |
| `await` at module level in a host file's compile (J105-ASX step 2: in package mode it is top-level await, async-model.md 6.1) | `await outside an async function` |
| package mode (J105-ASX step 2): top-level `await` in a module of an import cycle (Node's order for a cycle with an async module is not modelled) | `top-level await in a module of an import cycle` |
| package mode (J105-AS2): a `for await` head that is a nested pattern (`const { a }`, `const [[a]]`, defaults, rest) | `for await with this destructuring head` (class C11) |
| package mode: a `for await` head that is not a `const` / `let` declaration (`for await (x of xs)`) | `for await over anything but a const or let name` (class C11) |

J103-UM2: in an async function that is erased or a boundary, the `Promise`, `promise method`,
`async arrow function` and `for await` sentences end with a hint, `; to run work at once, give <f>
and the async functions it starts async_kept rows` (`<f>` the function), before the snippet: in a
kept function those forms are real concurrency (*Concurrent forms in kept functions*, below).

**Residual, by design (not a difference the subset can close).** On Node other code may run at an
`await` (an event, or another request the MCP server is serving concurrently); Python's synchronous
code cannot interleave. Within one call chain the order is the same; across concurrent callers
on Node it is not modelled by erased code (J103-UM3: a host callback and its kept chain model it,
*Host callbacks* below). And a Promise-answering callable that a caller OUTSIDE compiled code
passes in through a parameter whose annotation does not declare it so (TypeScript accepts
`(q) => Promise<T>` where `(q) => unknown` is expected) is not seen. Compiled code itself cannot
make or pass on such a value: every way to make one is refused above, and (J103-CX) a
Promise-callable binding is only handed to a binding or parameter annotated so. An object type
written only inside a function body is reached only through `unknown`, `any` or a cast; on a
binding or a cast it is checked (the table), elsewhere (a callback's return annotation, a type
argument) it is not read.

### Kept async functions and boundaries (J103-UM1, owner rulings 2026-12-12)

R1 as amended by the owner (2026-12-12, mixed mode 4): **async erasure by default; a function the
host file marks kept, because its TS runs work at once, is `async def` in Python, reached from sync
code only through a named boundary.** The mode is chosen per function by explicit host rows,
checked by the compiler, never inferred (mixed mode 1):

```toml
[[async_kept]]      # Python `async def`; its `await` of a kept function stays `await`
module = "src/app.ts"
name = "sample"
why = "its TS runs work at once: ..."

[[async_boundary]]  # erased (`def`); its `await` of a kept function is `_js_run_sync(...)`
module = "src/app.ts"
name = "render"
why = "the sync entry into the kept path"
```

- A **kept** function is a top-level `async function` of a compiled module (an exported one
  says what its Python public name is, mixed mode 2: no Python public name becomes async; *Kept
  exports*, J103-UM5), or a `promise = true` adapter function whose Python (the adapter module)
  is a top-level `async def`. A kept module function is an `async def`
  with one body (no typed twin); in it `await k(...)` of a kept function is `(await k(...))`, and
  `await e(...)` of anything else is erased as R1 says (an erased callee is called plainly, and so
  is a boundary: it then crosses on a worker thread, below), except a call through a
  Promise-callable binding, which is a real await and makes the function run work at once
  (J103-UM3, *Host callbacks*).
- A **boundary** is a top-level `async function` of a compiled module, erased as R1 says, in which
  each `await k(...)` of a kept function is `_js_run_sync(k(...))` (mixed mode 3: nowhere else).
- **`_js_run_sync(coro)`** (the runtime): with no event loop running in the thread,
  `asyncio.Runner` with the eager task factory runs the coroutine to its end; with one running (a
  kept function reached the boundary through erased code: a nested or re-entrant crossing), a
  private loop on a worker thread runs it while the caller's thread blocks (`asyncio.run` inside
  a running loop raises `RuntimeError`). Its value is the answer; its exception leaves as itself.
  The coroutine sees a copy of the caller's context variables. Interrupted while it waits
  (`KeyboardInterrupt`), it cancels the coroutine and waits for the worker, so no thread is left.
  A crossing costs 0.101 ms with no loop running and 0.144 ms on the worker-thread path, pure and
  mypyc alike (J103-UM1, best of 7; a sync call is 0.000024 ms): keep boundaries at entry points,
  never in a loop. A boundary may hand its caller's Promise-callable argument into the kept chain:
  a Python caller's plain function or `async def` both work there (J103-UM3, *Host callbacks*).

Refused, one sentence each (`unsupported <construct>: <snippet>`; the host-file ones are the file's
own errors):

| Refused | Sentence |
|---|---|
| a kept function called but not awaited in a kept or boundary function (from sync code, held, returned) | `call of a kept async function anywhere but as the operand of await in a kept or boundary function` |
| `await` of a kept function in a function with neither row (a function that needs a row and has none) | `await of a kept async function in an erased function (give the caller an async_kept or an async_boundary row)` |
| `await` of a kept function in a kept function where the lowering writes a lambda (the right side of `&&`, `\|\|`, `??`) | `await of a kept async function inside &&, \|\| or ?? (await it in its own statement)` |
| a kept function named but not called | R1's `async function used as a value (it may only be called, as the operand of await)` |
| a row on a function that is not `async` in TypeScript | `async_kept row for a function that is not async in TypeScript` (`async_boundary ...`) |
| a kept row on an exported function that does not say what its public name is; one exported through an `export { ... }` list | J103-UM5's sentences (*Kept exports*) |
| a kept row on a function that awaits no kept function | `async_kept row for a function that needs no event loop` |
| a boundary row on a function that awaits no kept function | `async_boundary row for a function that awaits no kept function` |
| a row naming no top-level function of its module (a module compiled in the call) | `async_kept row naming no top-level function of the module: <name>` (`async_boundary ...`) |
| host file: a row with no why; a function named twice (kept or boundary, not both); a boundary row on an adapter; a kept row on an adapter that is not a `promise = true` function, or whose Python is not a top-level `async def` | `async_kept <name> of <module>: no why`, `...: declared twice (a function is kept or a boundary, not both)`, `...: an adapter cannot be a boundary`, `...: its adapter row needs kind function and promise = true`, `...: the adapter module defines no top-level async def <py_name>(...)` |

A row whose module is not compiled in the call is not checked by that call (a host compiles its
modules in several calls, as for `[[rebound]]`). The sequential lowering of `Promise.all` under
erasure is not built (mixed mode 6): in an erased function the concurrent forms stay refused (with
the hint above). The first real use is job O's MCP handlers (mixed mode 5), which also need a host
callback (*Host callbacks*, below); `tests/async_mixed.rs` proves the mode on a fixture.

### Concurrent forms in kept functions (J103-UM2)

Inside a kept function the forms that run work at once are real concurrency, ordered as Node
orders them: a JS promise is an `asyncio.Future`, and each JS microtask job is one loop callback,
so the generated Python takes the loop turns Node takes microtask turns, form by form
(`tests/j103_um2.rs` compares every effect, turn by turn, with Node: pure Python and a mypyc
build).

| TypeScript, in a kept function | Python |
|---|---|
| a kept call held, combined or chained (not awaited at once): `const p = k()`, `[k(1), k(2)]` | `_js_start(k())`: an eager task, run up to its first `await` at the call, as JS runs it |
| `await e` in a kept function that runs work at once, or shares a task with one that does (below) | `(await _js_await(e))`: one loop turn after `e` settles, at once when it is not a promise |
| `Promise.all([...])`, `Promise.allSettled([...])` over an array literal or the `.map` of one with an inline arrow | `_js_promise_all([...])`, `_js_promise_all_settled([...])`: values in order, or the first rejection in time (the other members run on; a later rejection is observed, so never reported); `allSettled` answers `{status, value}` / `{status, reason}` objects |
| `Promise.race([...])` over a non-empty array literal | `_js_promise_race([...])`: the first member to settle |
| `p.then(f)`, `p.then(f, g)`, `p.catch(g)`, `p.finally(h)` with inline arrow handlers (sync or async) | `_js_then(p, f, g)`, `_js_finally(p, h)`: each handler in a job after `p` settles; a promise a handler answers adopted a job later (NewPromiseResolveThenableJob); `finally` built from `then` as the spec builds it; a throw in a handler rejects |
| `const f = async (...) => ...`; an async arrow as a handler or a combinator's `.map` callback | a nested `async def` (a handler or callback is started through `lambda *_js_a: _js_start(...)`) |
| `for await (const x of [...])`, `for await (const x of call())` | `async with _JsForAwait(...) as it:` over a list (each member awaited: two jobs after it settles, two at the end, one to close it early) or an async iterator (one job after each `next()` settles; an early exit by `break`, `return` or a throw in the body awaits its `aclose`, as JS calls `return`; a rejecting `next()` does not close it) |
| a value `for await` cannot iterate | V8's TypeError: `Cannot read properties of null (reading 'Symbol(Symbol.asyncIterator)')`, `f(...) is not a function or its return value is not async iterable`; at run time, outside the subset: a string, a Map, a Set or a generator (JS iterates them synchronously) |

**Which kept functions await for real.** A kept function that uses one of the forms above runs work
at once, and so does every kept function joined to it by a kept call, either way (a closure over
the kept-call edges, `Assume::concurrent`). Each `await` in those is `_js_await`, one real turn;
the other kept functions keep UM1's emission. In them the `await` of an erased async function that
itself awaits would run to its end before any other task moves (Node interleaves its awaits), so
it is refused; an erased async function that never awaits runs to its end at the call on both
runtimes and is allowed.

**`_js_run_sync` refuses what it would leave running.** WAS (J103-UM2): the crossing drained, so
a task the kept call left running (a member of a rejected `Promise.all`, a `race` loser) ran to its
end before the sync caller continued, where Node runs it after the caller resumes: a silent
difference (J103-UX review F3). NOW (J103-UX): when the kept call answers or throws with another
task still running on its loop, every such task is cancelled and the crossing raises
`TypeError("crabpot: a kept call that leaves work running when its boundary answers is outside the
subset (Node runs that work on after the caller resumes; a synchronous caller cannot)")`; a
`crabpot:` refusal one of those tasks raised wins. Interrupted (`KeyboardInterrupt`), every task is
cancelled and no thread is left.

**Cost per form** (J103-UM2, `tests/fixtures/async_concurrent/` scenarios, ms per call, 200 calls
each, load 4-7; each Python figure includes one `_js_run_sync` crossing of about 0.1 ms; the
helpers are Python callbacks on asyncio, so mypyc gains 3-12 %):

| scenario | pure | mypyc | Node |
|---|---|---|---|
| eager tasks | 0.217 | 0.232 | 0.006 |
| `Promise.all`, all fulfilled | 0.288 | 0.274 | 0.002 |
| `Promise.all`, rejections | 0.333 | 0.322 | 0.004 |
| `allSettled` | 0.225 | 0.208 | 0.004 |
| `race` | 0.374 | 0.360 | 0.005 |
| `.then` / `.catch` / `.finally` chains | 0.683 | 0.656 | 0.007 |
| async arrows | 0.402 | 0.392 | 0.004 |
| `for await` over arrays | 0.570 | 0.504 | 0.013 |
| `for await` over async iterators | 0.461 | 0.444 | 0.014 |
| `for await` over what JS cannot iterate | 0.203 | 0.189 | 0.015 |

Refused, one sentence each (`unsupported <construct>: <snippet>`):

| Refused (in a kept function) | Sentence |
|---|---|
| `await` of an erased async function that awaits, of a boundary, of an imported async function or of a non-kept promise adapter, in a kept function that runs work at once | `await of an erased async call in a kept function that runs work at once (Python finishes it before any other task moves, Node interleaves its awaits: give it an async_kept row)` |
| `await` where the lowering writes a lambda (`&&`, `\|\|`, `??`), in such a function | `await inside &&, \|\| or ?? in a kept function that runs work at once (await it in its own statement)` |
| a promise (a combinator, a chain) dropped, or anywhere but awaited, combined, chained or held in a `const` (a kept call so placed keeps UM1's `call of a kept async function ...` sentence) | `promise that is not awaited, combined, chained or held in a const (Node reports a rejection nobody observes, Python does not)` |
| a promise `const` read anywhere but where it is awaited, combined or chained | `promise held in a const read anywhere but where it is awaited, combined or chained` |
| a promise `const` not observed in its own block before an `await`, `return`, `throw`, `break`, `continue` or the function's end | `promise held in a const and not awaited, combined or chained in its own block before the function waits or leaves (...): a rejection there would go unobserved` |
| `Promise.any` | `Promise.any (AggregateError is not in the subset)` |
| `Promise.race` over anything but a non-empty array literal (`Promise.race([])` never settles) | `Promise.race over anything but a non-empty array literal (an empty one never settles)` |
| `Promise.all` / `allSettled` over anything else | `Promise.all over anything but an array literal or the .map of one with an inline arrow` |
| `.then` with more than two arguments (`.catch` / `.finally` more than one) | `promise method .then with 3 arguments` |
| a handler that is not an inline arrow | `promise method .then handler that is not an inline arrow` |
| an async arrow anywhere else (passed to a function, returned, a field), other than a host callback (*Host callbacks*) | `async arrow function anywhere but a const, a promise handler or the .map callback of a combinator in a kept function` |
| `for await (let x ...)`, a pattern | `for await over anything but a const name` |
| `for await` over anything but an array literal or a call | `for await over anything but an array literal or a call` |

`Promise.resolve` / `Promise.reject`, `new Promise` and an async arrow outside a kept function stay
refused by R1's sentences (an async arrow outside a kept function is accepted only as a host
callback or held in a `const` for one: *Host callbacks*).

**The three J103-UM2 residuals, closed (J103-UX, review F3; amended by J103-UX3, review 2).** Each
was an accepted program that answered differently from Node; each now answers as Node or is refused
at run time.
(1) *A timer racing microtask work.* On the loop a BOUNDARY makes (`_js_run_sync`), JS jobs run
first (`_js_jobs_first`, applied when the loop is made): every timer it schedules (`call_at`, which
`call_later` and `asyncio.sleep` reach), every I/O event it reads (`_add_callback`), every signal
(`_add_callback_signalsafe`) and every callback another thread hands it (`call_soon_threadsafe`, an
executor's answer) is a `_JsMacrotask` that waits while any other callback (a JS job: a task step, a
future's callback) is ready, in the context its caller gave it, as Node runs every microtask before
a timer, an I/O callback or a threadpool answer. Nothing else runs on that loop. A HOST's loop is
never changed (*A host's loop*, below). (2) *Work left running at the crossing*: refused, except a
host's coroutine nothing waits on any more (*What a kept call leaves behind*, below). (3) *A throw
between a promise `const` and the statement that observes it.* A kept block that holds a promise in
a `const` is emitted inside `try: ... except Exception: _js_unobserved(_js_liveN); raise`; the
`const` joins the block's live list and each observation (`_js_seen`) takes it out. On a throw, a
promise still in the list that is rejected raises `TypeError("crabpot: a throw that leaves a promise
held in a const rejected with nobody observing it is outside the subset (Node reports a rejection
nobody observes and exits)")`; a fulfilled one is dropped silently, as on Node; a pending one is
watched (below). Proven on `tests/fixtures/async_residuals/` (`tests/j103_ux.rs`: 9 scenarios at a
boundary, Node exit codes pinned, and one on a host's loop; pure and mypyc).

**A host's loop (J103-UX3, review 2 B1).** J103-UX applied `_js_jobs_first` to a host's loop at the
first kept step on it, for good: the host's own timers, readers, thread hand-offs and executor
answers then waited behind ANY ready callback (a host task that polls with `await asyncio.sleep(0)`
starved them for ever), `asyncio.timeout` and anyio task groups hung, two of three signals were
dropped and a `call_later` ran outside its context. Now no attribute is set on a host's loop, none
of its methods is replaced and none of its callbacks is wrapped: host work runs as the host's loop
runs it, while kept work runs on it and after. What Node guarantees is kept on the kept side alone
(`_JsHostLoop`, a state held weakly per loop): a kept step that waited on the host (on an awaitable
this runtime did not make, or on the task of a host `async def` that itself waited on a future)
resumes only once no kept JS job is ready, and several host completions are observed in the order
the host's loop delivered them. A generated module that defines an `async def` names itself to the
runtime (`_js_kept_module(__name__)`), which is how a kept coroutine is told from a host's. A loop
that is not a `BaseEventLoop` (uvloop) is still refused: `crabpot: a kept body on an event loop that
is not asyncio's own (a BaseEventLoop) is outside the subset (the turns its tasks take are not known
to be asyncio's, so JS job order is not known to hold on it)`. No program is newly refused on a
host's loop. The limits that remain, on a host's loop only:
- Two host completions that fall due in the same turn of the host's loop are observed in the order
  that loop ran their callbacks (asyncio's: timers by deadline then the order scheduled, then I/O),
  which is not always Node's order for a timer against an I/O event.
- A host adapter's own continuation (the lines of a host `async def` after its `await`) and
  anything the host itself scheduled run when the host's loop runs them, also while kept JS jobs
  are still ready: only the KEPT step that waits on the adapter is held back. An adapter whose
  continuation has an effect the kept jobs read (it appends to a list they log) can show that
  effect earlier than Node would.
- A host awaitable settled by kept code itself (a host future a kept job resolves) is still a host
  completion: its waiter resumes after the ready kept jobs, where Node would run it among them.
- A host `async def` that only yields turns (`await asyncio.sleep(0)`) counts as a JS job, as a JS
  async function that awaits a settled value; one that waited on any future counts as a host
  completion from then on.
Proven on `tests/fixtures/host_loop/` (`tests/j103_ux3.rs`: 7 handlers against Node line by line,
and `checks.py`: a timer beside a `sleep(0)` poller, a pipe reader, a thread hand-off, an executor
answer, `asyncio.timeout`, three signals and a `call_later` context, each before, during and after
kept work; the loop's attributes; a cancelled step; the state's lifetime; pure and mypyc).

**Python 3.11 (J103-UX3, review 2 M1).** Mixed mode starts a kept call at its call, for which it
used `asyncio.eager_task_factory` (3.12+); on 3.11 a boundary raised `AttributeError`.
`_js_eager_factory()` answers asyncio's factory from 3.12 and `_js_eager_311` on 3.11: asyncio's own
Python task (`asyncio.tasks._PyTask`), made without the `call_soon` of its `__init__`, its first
step run at the call as the current task and in its own context. A host adapter that starts tasks
for kept code takes the factory from the runtime (`from __RUNTIME__ import _js_eager_factory`).

**A boundary that awaits what it hands on (J103-UX3, review 2 M2).** In a host file with an
`[[async_kept]]` row, an erased `await f(...)` where `f` is a VALUE (a Promise-callable parameter,
a field, a local, an element, a call's answer; not a module function, an import, an adapter or a
class's method) is emitted as `_js_cross(f(...))` in a boundary and `_js_erased(f(...))` anywhere
else. `_js_cross` passes a plain value (the erased protocol: the caller handed a sync `def`) and
runs a coroutine to its end by one more crossing (the caller handed an `async def`, as the kept
chain the boundary serves needs); `_js_erased` passes a plain value and refuses a coroutine, closed
first: `crabpot: awaiting what an async def answers in a function no host row keeps is outside the
subset (an erased function cannot wait: name it in an [[async_kept]] row, or its caller in an
[[async_boundary]] row)`. Before, the coroutine flowed on as the value. A host file that keeps
nothing emits the bare call as before (no cost).

**What a kept call leaves behind (J103-UX3, review 2 M4).** A task still running when the kept call
settles is cancelled and the boundary refuses (`crabpot: a kept call that leaves work running ...`),
with one exception: a HOST's coroutine (a timer, a read) observed only as a member of combinators
that have all settled and with no `.then` on it. No generated code runs when such a task settles
and its rejection is handled, so dropping it shows nothing a JS program can see: the timeout idiom
`await Promise.race([work(), wait(ms)])` answers as Node, as does a `Promise.all` that rejects
beside a timer. The adapter's coroutine is CANCELLED there (its `finally` runs); on Node it runs to
its end unobserved. A promise `const` a throw leaves PENDING is watched under a boundary: fulfilled
later it is harmless (Node answers the same), rejected before the kept call settles the boundary
raises the rejected-promise sentence of (3), still running when the kept call settles it is work
left running. On a host's loop no boundary reads the watch, so it is refused at the throw: `crabpot:
a throw that leaves a promise held in a const pending with nobody observing it, on a host's event
loop, is outside the subset (should it reject, Node reports the rejection and exits, and no
boundary is there to refuse it then)`. Proven on `tests/fixtures/left_running/` (10 cases, one
process each, Node's exit codes pinned; pure and mypyc).

**A sync wrapper called on a running loop's thread (J103-UX3, review 2 minor).** The kept body
runs on a worker thread and the caller blocks (above). A body that hands work to the BLOCKED loop
(`asyncio.run_coroutine_threadsafe(..., that_loop)`) can never get it. The blocked caller looks
every 0.25 s: when its own loop holds a hand-off from another thread that arrived after the block
began and the private loop has nothing it could do by itself (nothing ready, no timer, no
descriptor watched, none of its `run_in_executor` jobs in flight) for `_JS_RUN_SYNC_STALL[0]`
seconds (10; a host may set it), the kept tasks are cancelled and the call raises `TypeError("crabpot:
a sync wrapper called on the thread of a running event loop, whose kept body waits on work handed
to that loop, is outside the subset (the loop cannot run until the wrapper answers: call the
wrapper from another thread, as asyncio.to_thread does)")`. Both loops are only read. Not seen: a
host loop that is not asyncio's own (no ready queue to read), and a body that waits on a thread it
started by any means other than its loop's `run_in_executor` while another thread hands the host
loop something unrelated (refused after the same bound though it would have answered).

### Host callbacks (J103-UM3)

The third crossing, beside kept functions and boundaries: an async function the HOST calls and
awaits on its own event loop, as a protocol server's SDK runs a request handler while it keeps
reading and serving the connection. The host provides a registration function (an adapter row of
kind `function`, not `promise = true`); an `[[async_callback]]` row names the parameter that takes
the callback:

```toml
[[adapter]]
module = "src/io.ts"
name = "onRequest"
py_name = "on_request"
kind = "function"
why = "the host's registration function"

[[async_callback]]
module = "src/io.ts"      # the registration adapter's row
name = "onRequest"
param = 2                 # 0-based: onRequest(host, name, handler)
why = "the host awaits the handler on its own loop while it serves other requests"

[[adapter]]               # the host's loop-bound call: a kept adapter
module = "src/io.ts"
name = "createMessage"
py_name = "create_message"   # `async def create_message(...)` in the adapter module
kind = "function"
promise = true
why = "a request to the client, answered on the host's own loop"

[[async_kept]]
module = "src/io.ts"
name = "createMessage"
why = "it needs the host's loop and session"
```

| TypeScript | Python |
|---|---|
| `onRequest(host, 'propose', async (req: Req) => { ... })` in a function body (sync, erased, a boundary or kept) | `async def _js_fnN(req=_JS_UNDEFINED, *_js_extra):` before the statement, then `on_request(host, "propose", _js_fnN)`: handed over unstarted; the host calls it and awaits it on its own loop |
| `onRequest(host, 'status', status)`, `status` a kept function | `on_request(host, "status", _status)` (the one place a kept function is a value) |
| `const sample = async (system, user) => await createMessage(host, system, user)` in a function of a module that imports a registration adapter | a nested `async def sample(...)`, read only as a host callback, the callee of `await`, or a Promise-callable argument of a kept call in a kept body |
| inside a callback (a kept body that runs work at once): `await k(...)`, `await createMessage(...)`, `await sampler(...)` | `(await _js_await(_js_start(k(...))))`, the same for a kept adapter, `(await _js_await(_js_started(sampler(...))))`: real awaits on the caller's loop, one loop turn per JS job (UM2's model); no `_js_run_sync`, no worker thread |

**The kept chain.** Every async function a callback awaits that itself awaits must be kept (UM2's
`await of an erased async call in a kept function that runs work at once ...` names it), and so
must every function down to the await of the loop-bound adapter: an erased function cannot await
it (UM1's `await of a kept async function in an erased function ...`). A kept function that
awaits a call through a Promise-callable binding (`await sampler(a, b)`, `sampler` a parameter
typed `(a: string, b: string) => Promise<T>`) awaits it for real and runs work at once: the
binding may hold an `async def` (the host's, or an arrow held for a callback), whose call is
started, or a boundary caller's plain Python function, whose answer is awaited one turn. A kept
function hands such a binding on only to a kept call (either branch of a conditional counts:
`render(req, declared(host) ? sample : null)`); handing it to anything else (an erased function, a
constructor) or storing it in a member is refused, since that code would call it without awaiting
the coroutine.

Proven on `tests/fixtures/async_callback/` (`tests/j103_um3.rs`): a sync exported `buildServer`
holds `sample` (awaiting the host's `createMessage`) and registers a prompt handler that awaits the
kept `render`, which hands `sample` to the kept `draft`, which awaits it; and a kept `status` as a
second handler. Node, pure Python and a mypyc build log the same effects in the same order over 6
host scenarios (a second request served to its end while the first waits on its sampling request;
an empty answer, a refusal by the client and an error thrown by the handler crossing back to the
host with message and class; sampling not declared; two requests interleaving turn by turn), plus a
boundary handing a caller's sampler into a kept function. Python alone (`checks.py`): the host's
loop-bound call ran on the host's loop in its thread; the host cancelling a handler mid-await ends
it cancelled (a compiled `catch` does not take `CancelledError`, `finally` runs, the pending request
is cancelled, no task left); the error the host sees is the object raised; `buildServer` answers
at once inside a running loop; no public name is a coroutine function; no thread, asyncio report
or never-awaited coroutine left.

Refused, one sentence each (`unsupported <construct>: <snippet>`; the host-file ones are the file's
own errors):

| Refused | Sentence |
|---|---|
| an async arrow handed to a registration adapter at a parameter no row names | `async arrow function handed to a registration adapter at a parameter no async_callback row names` |
| a host callback inside a callback argument (a `.map` arrow, say), where it cannot be defined before its statement | `host callback inside a callback argument or outside a function (register it in a function body)` (J105-MS1: also a registration in a module-level statement, which J105-MA3's line called a `top-level statement`) |
| a callback parameter handed anything else: a sync arrow, an erased async function, an alias | `host callback that is not an async arrow, an async arrow held in a const or a kept async function (the host awaits what it is handed)` |
| an async arrow held for a callback read anywhere else (aliased, handed to an erased function) | `async arrow held for a host callback read anywhere but as a host callback, the callee of await or a Promise-callable argument of a kept call in a kept body` |
| a kept body handing a Promise-callable binding to anything but a kept call, or storing it in a member | `Promise-callable binding handed on from a kept function to anything but a kept call (an erased callee would call it without awaiting the coroutine)` |
| a callback awaiting an erased async function that awaits (the chain not marked kept) | UM2's `await of an erased async call in a kept function that runs work at once (... give it an async_kept row)` |
| an erased function awaiting the loop-bound adapter | UM1's `await of a kept async function in an erased function (give the caller an async_kept or an async_boundary row)` |
| host file: a row with no why; a parameter named twice; a row on a `promise = true` adapter; a row naming no `function` adapter row | `async_callback <name> of <module> (param <n>): no why`, `...: declared twice`, `...: a registration adapter answers no promise (its row says promise = true)`, `...: names no adapter row of kind function (a registration adapter is a function the host provides)` |

Not in the subset: a registration METHOD (`server.setRequestHandler(...)`; rows name adapter
functions, so a host puts its SDK's registration and loop-bound calls behind function adapters of
an uncompiled module). A registration through a `node:` namespace import (`sdk.onRequest(...)`)
is accepted like an imported name. Kept methods, and a Promise-callable a kept body hands to a
constructor, are J103-UM4's (*Kept methods*, below).

**Residual, by design.** (1) How a host starts a handler is the host's: Node's SDK calls it at once
(it runs to its first `await` where the request arrives); an asyncio or anyio host usually starts
it as a task a turn later. The fixture's Python host starts it as an eager task to compare turn by
turn; a real SDK's order against its own work is not the compiler's. (2) A Python host can cancel
a handler (`CancelledError` crosses the kept chain; `catch` does not take it, `finally` runs);
Node cannot cancel a running async function, so there is nothing to compare. (3) mypyc 2.4.1's
compiled coroutines warn that the (type, exc, tb) signature of `throw()` is deprecated when a
cancellation passes through them (a `DeprecationWarning`, not a change in what runs).

### Kept methods (J103-UM4)

A row may name an instance method, `Class.method`: an `async` method of a top-level class of the
module, or of an adapter class row (below). A kept method is an `async def` whose every `await` is
a real one (`(await _js_await(...))`, UM2's model: a kept method always counts as running work at
once); a boundary method is a `def` whose `await` of a kept function or method is
`_js_run_sync(...)`, as a boundary function's.

```toml
[[async_kept]]
module = "src/draft.ts"
name = "SamplingLink.askNow"     # Class.method
why = "awaits the sampler it holds, on the host's loop"

[[async_boundary]]
module = "src/draft.ts"
name = "SamplingDrafter.ask"     # the exported class's public method stays a sync def
why = "the sync API's entry into the kept link"
```

**No Python public name becomes async** (owner ruling 2026-12-12, mixed mode 2). A kept row is
accepted on a method of a class that is not exported, or on a method the class declares
`private` (the repo's convention: `client.ts`'s `private post`), whose Python name is then
`_js_kept_<name>` (a leading underscore, so not public, and not a name TypeScript code can
spell). A public method of an exported class is kept under the same private name when its row
says what the public name is (`public`, J103-UM5: *Kept exports*); without `public` it is
refused. The hand-written shape below, a private kept method holding the body and the public
method a boundary that awaits it, is what `public = "boundary"` generates:

```ts
export class Counter {
  async run(turns: number): Promise<number> {      // [[async_boundary]] Counter.run: def run(...)
    return await this.spin(turns);                  //   return _js_run_sync(self._js_kept_spin(turns))
  }
  private async spin(turns: number): Promise<number> { ... }   // [[async_kept]] Counter.spin
}
```

**Which class answers a call.** A call `x.m(...)` is a kept call when every implementation of `m`
that may answer it is kept, and plain when none is:

- on `this`: the class being lowered and its subclasses in the compile set;
- on a receiver whose declared type is one or more nominal classes (a class with a `private` or
  `#` member: TypeScript matches it by name, J103-U5): those classes and their subclasses;
- on any other receiver (an interface, a union, an object type, anything undeclared): every class
  of the call that declares `m` (TypeScript is structural: any of them may be the receiver),
  except one that declares it `private`, plus every adapter class row that lists `m`.

Each such class answers with its own `m` or the nearest base's. When some are kept and others are
not, the call is refused: the receiver's class decides at run time whether Python would get a
coroutine or a value. A kept method's caller follows UM1's colouring: only a kept or boundary body
may await it, and a kept body awaits it as a task started at the call (`_js_start`), as JS runs an
async method to its first `await` at the call.

**A subclass hand-written in Python** is invisible to the compiler: the rule above sees only the
compile set and the host file. A porter who subclasses a compiled class in Python, or implements
one of its interfaces there, and passes the object into compiled code must make the override match
the method's mode: an `async def` when the method is kept (every class of the call keeps it), a
`def` otherwise; and, for a hand-written class the compiled code calls through an interface, declare
it as an adapter class row listing the method, with an `[[async_kept]]` row `Class.method` when it
is an `async def`, so the dispatch counts it.

**Adapter class methods.** `[[async_kept]] name = "Client.complete"` on an adapter class row (kind
`class` or `imported-class`) needs the row to list the method and the adapter module's class to
define `async def complete(`; an adapter cannot be a boundary.

**A Promise-callable held by a constructor.** A kept body (a kept function or method, or a host
callback) may hand a Promise-callable binding to the constructor of a class that stores it,
`this.f = p` at the top level of the constructor (`p` a parameter typed as a function answering a
`Promise`), when the class has a kept method. The field `f` is then *held*: it may be read only as
`this.f` inside that class's kept methods, where `await this.f(...)` is
`(await _js_await(_js_started(self.f(...))))` as for a binding (UM3-4). Any other read of a field
of that name in the call (outside the kept methods, on another receiver, in a sync method) is
refused: there it would be called without awaiting the coroutine. Declare the field and assign it:
a TypeScript parameter property (`constructor(readonly send: Sampler)`) is not lowered as a field
(`this.send for a member the class does not declare`).

A read the compiler cannot see is refused at run time (J103-UX, F1): the holder class lists its
held fields (`_js_held`), and a read of one through `_js_get` (a helper's `(o as Record<string,
unknown>)[key]`, a computed key, `Object.entries` or a spread over the instance) raises
`crabpot: reading 'f' of <Class>, a member holding a Promise-callable binding for its kept methods,
anywhere but in those kept methods is outside the subset`, where Node answers the function.
`Object.keys` still answers the field's name, as Node does. And `await` in a kept body that runs
work at once (`_js_await`), like a combinator's member (`_js_promise`), starts a coroutine it is
handed: the call of an `async def` reached through a value the compiler could not type (a field
typed `unknown`, cast at the call) answers its value, as JS's promise does, never the coroutine
object.

Proven on `tests/fixtures/async_methods/` (`tests/j103_um4.rs`), shaped like the MCP
prompt-sampling chain: a registration adapter -> a host callback -> the kept `render`, which hands
the sampler to `new SamplingLink(sampler)` -> the walk's call through the `Asker` interface,
`d.askNow(...)` -> the kept method awaiting the held sampler, which awaits the host's
`createMessage` on the host's loop. Beside it: a second link whose kept method awaits an adapter
class's kept method; a non-answering link ending the walk; an `Error` subclass overriding an
erased base method with a kept one (nominal receiver); an exported class whose public method is a
boundary over a link; an exported class with a private kept method and a public boundary method.
Node, pure Python and a mypyc build log the same lines over 10 host scenarios and 3 sync-API
lines. Python alone (`checks.py`): the sampler ran on the host's loop in its thread, through the
interface call and directly; the host cancelling a handler mid-await through the method and the
interface call ends it cancelled with nothing left; an error a kept method raises and one an
adapter class's kept method raises cross as themselves (class and `instanceof`); no public name of
the module and no public method of an exported class is a coroutine function; the boundary methods
work with no loop running and inside one; no thread, asyncio report or never-awaited coroutine
left. Under mypyc the classes stay `native_class=False` (every class crabpot emits is; it emits no
trait), and a kept method compiles to a compiled coroutine method (`askNow__SamplingLink_obj`).

Refused, one sentence each:

| Refused | Sentence |
|---|---|
| a call whose possible receivers' classes keep `m` and do not | `call of async method .<m> that some classes keep and others do not (any of them may be the receiver here: give every implementation an async_kept row, or none)` |
| the same where an adapter class answers with no kept row | `call of method .<m> that an adapter class answers with no async_kept row while another class keeps it (its Python method is a def: give it the row, and an async def in the adapter module)` |
| a held field read anywhere but `this.f` in the holder's kept methods | `member holding a Promise-callable binding for a class's kept methods read anywhere but in those kept methods (elsewhere it would be called without awaiting the coroutine)` |
| a row naming no method of a top-level class of the module | `async_kept row naming no method of a top-level class of the module: <Class.m>` (`async_boundary ...`) |
| a row on a static method, an accessor or a constructor | `async_kept row for a static method, an accessor or a constructor (rows name instance methods)` |
| a row on a method that is not `async` | `async_kept row for a method that is not async in TypeScript` |
| a kept row on a method whose name a builtin method shares (`get`, `map`, ...) | `async_kept row for a method whose name a builtin method shares (a call on a receiver the compiler cannot type may be either: rename it)` |
| a kept row on a public method of an exported class that does not say what its public name is | J103-UM5's sentence (*Kept exports*) |
| a kept method that awaits nothing kept; a boundary method that crosses into nothing | `async_kept row for a method that needs no event loop`, `async_boundary row for a method that awaits no kept function or method` |
| host file: a boundary row on an adapter class method; a kept row on a method the class row does not list, or that the adapter module's class does not define as `async def` | `async_boundary <Class.m> of <module>: an adapter cannot be a boundary`, `...: its adapter class row lists no method <m>`, `...: the adapter module's class <Py> defines no async def <m>(...)` |

A kept method read as a value (`const t = this.f`, `x.m` not called) is R1's `async member read as
a value`; awaiting one from an erased function is UM1's sentence.

**Not in the subset.** A kept static method, accessor or constructor. A held field assigned
anywhere but the constructor's top level from a parameter. (A kept function or method of another
module is J103-UM5's: *Kept exports*, next.)

### Kept exports (J103-UM5, owner ruling 2026-12-13)

**A kept body may be exported: it lives under a private Python name, and its row says what the
Python public name is.** An `[[async_kept]]` row may name an EXPORTED top-level `async function`,
or a public method of an exported class, when it carries `public`:

```toml
[[async_kept]]
module = "src/drafter.ts"
name = "draft"                   # export async function draft(...)
public = "boundary"              # Python: async def _js_kept_draft(...), and a sync def draft(...)
why = "the walk awaits each drafter on the caller's loop"

[[async_kept]]
module = "src/drafter.ts"
name = "SamplingDrafter.ask"     # a public method of an exported class
public = "boundary"              # async def _js_kept_ask(self, ...), and a sync def ask(self, ...)
why = "awaits the sampler it holds"

[[async_kept]]
module = "src/render.ts"
name = "status"
public = "none"                  # async def _js_kept_status(...) alone: Python has no `status`
why = "only kept code awaits it"
```

- **The private name: `_js_kept_<name>`**, `<name>` the Python name the function or method would
  have had (`renderAll` -> `_js_kept_render_all`). ONE convention for functions and methods, the
  one J103-UM4 gave `private` kept methods. It starts with an underscore, so it is no public name
  (never in `__all__`, skipped by `from m import *`), and with `_js_`, a prefix no TypeScript
  identifier of the subset maps to, so it cannot collide with a compiled name and a reader sees
  at once whose it is. The TypeScript export keeps its name on Node.
- **`public = "boundary"`**: the compiler generates, right after the kept body, a sync `def` under
  the public name with the same parameters (a default or an optional one is handed on as the
  caller left it), whose body is `return _js_run_sync(_js_kept_<name>(...))`. It is the public
  name `__all__` lists. It answers what the kept body answers and raises what it raises, the very
  object, with no loop running and inside a running loop (`_js_run_sync`, *Kept async functions
  and boundaries*); a Python caller's plain function or `async def` both work as a
  Promise-callable argument.
- **`public = "none"`**: no public name is emitted (the name is not in `__all__`); only kept code
  of the call, and a module importing the private name by hand, reach the body.
- **The public Python name is sync by ruling.** Python callers write `draft(...)` where
  TypeScript writes `await draft(...)`. A caller already on an event loop that must not block it
  awaits the private kept body from its own `async def` (as the generated host callbacks do).
- **Across modules.** `import { draft } from './drafter.js'` of a kept export imports the private
  name (`from .drafter import _js_kept_draft`; a renamed import, `render as renderSkillPropose`,
  is `_js_kept_render as _js_kept_render_skill_propose`), and `await draft(...)` is a real await
  in a kept function, a kept method or a host callback (so a host callback awaiting another
  module's kept export runs the whole chain on the host's loop), and `_js_run_sync(...)` in a
  boundary. A kept body that awaits an imported kept export, and every exported kept function,
  counts as running work at once (UM2's model). An erased function awaiting one is refused with
  UM1's sentence naming the module; a plain call is UM1's refusal; the name read as a value is
  R1's. A kept export is imported from the module that declares it: a re-export (`export { draft
  } from`, or an `export { draft }` list over the import) is refused, since it would publish the
  private body.
- **A kept public method** is called through the runtime's `_js_invoke_kept(receiver, "m", ...)`
  from kept code whenever some class of the call keeps a method `m` under the private name: the
  class nearest the receiver's own that defines `_js_kept_m` or `m` answers (the private body
  first; else the method under its public name: a non-exported class's kept method, or a
  hand-written Python subclass's override, whose plain answer is awaited as JS awaits a value
  that is no promise). The private name is no property of the object: `o['_js_kept_m']` through
  an untyped read is `undefined`, as on Node.
- **Across compile calls** (a host compiles its modules in several calls). The importing call does
  not hold the exporter's module, so the name reaches it through an adapter row (`promise = true`,
  its Python an `async def` in the adapter module that awaits the exporter's `_js_kept_<name>`),
  and the `[[async_kept]]` row it reads is the exporter's own: ONE host file serves every call,
  and a kept row's `module` matches an adapter row whose `module` ends with it at a path
  component (J103-UX3: `io.ts` names `src/io.ts`, not `src/radio.ts`; every row's `module` is
  matched so, `host::path_ends`). **A call that
  cannot see the row is refused, not guessed**: a function adapter whose Python is a top-level
  `async def` and that no `[[async_kept]]` row names is a host-file error (an erased call would
  drop its coroutine).

**Cost** (this machine, CPython 3.12.13, Node v26; ms per call, best of 7, on the fixture below;
pure / mypyc / Node's `await` of the same export):

| call | wrapper, no loop running | wrapper inside a running loop (worker thread) | wrapper called from a host callback | kept body awaited on the loop | kept body as a task | Node |
|---|---|---|---|---|---|---|
| `SamplingDrafter.ask` (one sampler call) | 0.1231 / 0.1228 | 0.1708 / 0.1676 | 0.1689 / 0.1696 | 0.0137 / 0.0137 | 0.0408 / 0.0407 | 0.000079 |
| `draft` (the walk, one drafter) | 0.1441 / 0.1399 | 0.1885 / 0.1888 | 0.1877 / 0.1871 | 0.0297 / 0.0290 | 0.0568 / 0.0555 | 0.000214 |
| `render` (three kept levels) | 0.1757 / 0.1693 | 0.2202 / 0.2184 | 0.2189 / 0.2159 | 0.0605 / 0.0588 | 0.0865 / 0.0868 | 0.000383 |

A wrapper costs one boundary crossing (about 0.11 ms with no loop, 0.16 ms on the worker-thread
path) over the kept body: call it once per entry, never in a loop. Called from a host callback (an
`async def` the host awaits) it blocks the host's loop while the chain runs on the worker's own
loop: it answers when the chain needs nothing of the host's loop, raises `RuntimeError` (`...
attached to a different loop`) when the chain awaits a future of the host's loop, and would wait
for ever on work only the blocked loop can do. A host callback crabpot generates never calls a
wrapper: it awaits the private kept body on the host's loop.

Proven on `tests/fixtures/async_exports/` (`tests/j103_um5.rs`), the MCP GetPrompt chain's shape
across its three modules: `server.ts` (registration and the handlers, host callbacks, as
`mcp/server.ts`) -> `render.ts` (the exported kept `render`, imported as `renderSkillPropose`,
and its kept approves, which hand the sampler to the drafters' constructors, as `skillpropose.ts`)
-> `drafter.ts` (the `Drafter` interface, `SamplingDrafter` holding the sampler, `EndpointDrafter`
over an adapter class's kept method, `HostAgentDrafter`, the sync `defaultChain`, the exported kept
walks `draft` and `improve`, as `skilldraft.ts`), every export exported as the real chain exports
it. Node, pure Python and a mypyc build log the same 20 lines: 12 host scenarios (sampling, an
empty answer, a refusal, the endpoint fallback, both unreachable, a draft failing the gate, a
tune, sampling not declared, list, an unknown action, an unknown prompt, three requests
interleaved turn by turn) and 8 lines of the PUBLIC sync names called as a Python caller calls
them where Node awaits them. Python alone (`checks.py`, 11 lines, the same on both builds): the
sampler ran on the host's loop in its thread, three modules down; the host cancelling the handler
mid-await ends it cancelled, `render`'s `finally` run, nothing left; errors cross the modules as
themselves; no public name of any module and no public method of any class is a coroutine
function (count 0), and `count` and `status` have no public name; each wrapper answers as its kept
body, value and error (the very object, no `__context__`), with no loop and inside one, with a
plain or an `async def` sampler; a wrapper called from a host callback; hand-written Python
subclasses (a sync override of the public name, an `async def` override of the private body, an
object of no compiled class refused); no thread, asyncio report or never-awaited coroutine left.
The reviewer's escape class (J103-UR F1) is probed across the module boundary by
`escapes_across_the_module_boundary`: 11 cases, each refused at compile time, refused at run
time with its sentence, or answering as Node.

Refused, one sentence each:

| Refused | Sentence |
|---|---|
| a kept row on an exported function with no `public` | `async_kept row for an exported function with no public field (no Python public name becomes async: public = "boundary" keeps the name as a sync def over the private kept body, public = "none" emits no public name)` |
| a kept row on a public method of an exported class with no `public` | `async_kept row for a public method of an exported class with no public field (no Python public name becomes async: public = "boundary" keeps the name as a sync def over the private kept body, public = "none" emits no public name)` |
| `public` on a function that is not exported; on a `private` method or a method of a class that is not exported | `async_kept row with a public field for a function that is not exported (it has no Python public name)`, `async_kept row with a public field for a method that is private or whose class is not exported (it has no Python public name)` |
| a kept row on a function, or a method of a class, exported through an `export { ... }` list | `async_kept row for a function or a class exported through an export list (export it where it is declared)` |
| `await` of another module's kept export in a function with neither row | `await of a kept async function of <module> in an erased function (give the caller an async_kept or an async_boundary row)` |
| a kept export re-exported (`export { k } from`, or `export { k }` over its import) | `re-export of a kept async function (a module that awaits it imports it from the module that declares it)` |
| an imported kept export called but not awaited; read as a value; handed to a host as its callback | UM1's `call of a kept async function anywhere but as the operand of await in a kept or boundary function`; R1's `async function used as a value (...)`; UM3's `host callback that is not an async arrow, ...` (wrap it in an async arrow) |
| host file: `public` not one of the two words; `public` on an `[[async_boundary]]` row; an `async def` function adapter no kept row names | `async_kept <name> of <module>: public must be "boundary" or "none", not "<word>"`, `async_boundary <name> of <module>: public is a field of async_kept rows (a boundary is the public sync name itself)`, `adapter <name> of <module>: the adapter module defines async def <py_name>(...) and no async_kept row names it (an erased call would drop its coroutine: give it the row, or for a kept export compiled in another call the exporter's row)` |

**Not in the subset.** A kept export as a host callback value (hand the host an async arrow that
awaits it). A class extending a compiled class whose chain has an async method (`extends anything
but an Error class`), so a kept method is never overridden (J105-SY2 lifted every other compiled base). A namespace import of a module with a
kept export (`namespace import`).

## ADLC B3 (#27): constructs added for the ex-workflow closure

Each entry below is one row of the B3 spec's R2 table (`docs/adlc/specs/B3-spec.md`), pinned against Node 26.13.0 by
`tests/b3_<name>.rs` and the fixture it names under `tests/fixtures/b3/`. The entries are taken from the unit reports in
`.shiftwork/reports/`. A construct outside the stated form stays refused; a run-time refusal is a `TypeError` naming the subset.
Where an earlier table above says "refused" for a form listed here, this section is the later ruling.

- **R2.1, `Object.values(o)` (ADLC B3, #27; `b3_object_values`).** One argument. The own enumerable string-keyed values in
  `Object.keys` order (array indices first); a string yields its characters, an array its elements, another primitive `[]`;
  `null` / `undefined` throw V8's TypeError. Other arities are refused.
- **R2.2, `Object.freeze(x)` / `Object.isFrozen(x)` (ADLC B3, #27; `b3_freeze`).** A plain object, an array (also `new Array(n)`),
  a class instance or a primitive (frozen already). The freeze is shallow and recorded by identity. A write to a frozen value
  (property or index assignment, compound assignment, `delete`, `Object.assign` target, `push` / `pop` / `unshift` / `splice` /
  `reverse` / `sort` / `copyWithin`, a hole write) throws Node's TypeError with Node's message, on the inline fast paths too
  (each emitted write is guarded by `_JS_FROZEN`). Run-time refusals: `Object.freeze` / `Object.isFrozen` of a Map, Set or
  function; `Object.assign` onto an array. `Object.seal`, `Object.preventExtensions`, `Object.isSealed` stay refused.
- **R2.3, `xs.at(i)`, `s.at(i)`, `xs.findIndex(cb)`, `xs.flat()` / `xs.flat(depth)` (ADLC B3, #27; `b3_array_methods`).** `at` applies
  ToIntegerOrInfinity, counts a negative index from the end, answers `undefined` out of range, and on a string answers the UTF-16
  code unit. `findIndex` visits holes as `undefined`. `flat` defaults to depth 1 and accepts `Infinity`. Run-time refusal: `flat`
  of an array with holes (or a nested holey element it would spread); any other receiver raises `.<name>() on <type> is outside the subset`.
- **R2.4, a data property named like a builtin method (`ev.at`, `p.map`) (ADLC B3, #27; `b3_member_data`).** Compiles to the general
  property read and answers the value. Still refused at compile time: a name some compiled or adapter class declares as a method,
  and `this.<method>`. Run-time refusal: reading a builtin method name off a list, string, Map, Set, RegExp or number
  (`reading the method '<name>' as a value is outside the subset`).
- **R2.5, a call of a function held in a property, `o.f(...)` (ADLC B3, #27; `b3_field_call`).** `f` is no builtin, class method or
  known JS method name. Checked at run time: a nullish receiver raises "Cannot read properties of undefined (reading 'f')", a
  non-function raises "<chain> is not a function" with V8's callee text; no `this` is passed; the receiver is read before the
  arguments are evaluated. Refused at compile time: a callee chain that holds anything but identifiers, `this`, static members, computed
  members (literal or identifier key) that are not the last link, and calls (V8 words the others differently); a computed last link
  (`o["f"](1)`, `o[k](1)`) was refused (`unsupported call of a computed callee`) while `o[k].f(1)` is accepted (J105-FM3: it is
  `_js_call_key(o, k, text, 1)(1)`, the receiver its `this`, the `1` the number of arguments: J105-FMX B1); names of JS builtin methods the runtime lacks (`trimEnd`). Calling a
  compiled class without `new` throws V8's TypeError (J105-G1CXe). J105-FM3: `f(1)(2)` (a call of a call) is `_js_call_value(f(1), "f(...)", 2)`.
- **R2.6, optional call `f?.(a)`, `o.f?.(a)`, `o?.f?.(a)`, `o.f?.(a)?.x` (ADLC B3, #27; `b3_optional_call`).** The callee is read once;
  `null` / `undefined` short-circuits the whole chain without evaluating the arguments; a non-function throws
  `<callee> is not a function` with V8's text (`?.` as written). Refused: a builtin or class method as the callee
  (`xs.join?.()`), a parenthesized or cast callee holding an optional link, a global callee (`String?.()`),
  a Promise-returning callee. Spread arguments are accepted (R2.14). Run-time refusal: a compiled class as the callee.
- **R2.7, object-literal method shorthand `{ name(p): T { ... } }` (ADLC B3, #27; `b3_object_method`).** Accepted when plain (not async, not
  a generator, no `this:` parameter) and its code names no `this`, `super`, `arguments` or `new.target`; it behaves as the property
  `name: (p) => { ... }` (callable, detached, listed by `Object.keys`, skipped by `JSON.stringify`, copied by spread, write-guarded
  when frozen). Inside a loop it follows R2.9 (a method that captures nothing, or only per-iteration `const` / `let` bindings, is accepted and answers as Node); a concise callback whose body holds one (a getter or setter too) becomes a `def` (J105-GY3). Getters, setters, async and generator
  methods stay refused. No run-time refusal.
- **R2.8, computed property keys `{[expr]: v}` (ADLC B3, #27; `b3_computed_key`).** Keys and values are evaluated in source order; the key
  goes through ToPropertyKey at run time (a string as is, a number / boolean / `null` / `undefined` / BigInt as `String(key)`); a string literal
  key folds at compile time; integer-like keys enumerate in index order. A computed method or accessor key (`{[k]() {}}`) stays refused.
  Run-time refusal: an object, array or Symbol key (`a computed property key that is not a primitive is outside the subset`).
- **R2.9, a function defined inside a loop that captures per-iteration bindings (ADLC B3, #27; `b3_loop_closure`).** For an arrow or object
  method inside `for-of`, `for (;;)`, a C-style `for` or `while`, each loop-scoped `let` / `const` it reads is bound at definition time, so every
  iteration keeps its own value; outer variables stay shared. Still refused at compile time: a closure that assigns a loop-scoped binding, whether or not it also reads it (`fs.push(() => { j = 3 })`, `j++`, `j += 3`,
  a destructuring write; the refusal names the binding: `function defined inside a loop: it assigns `j`, declared in the loop`), because a sibling closure of the
  same iteration would not see the write; reading a
  loop-scoped `let` the loop assigns after declaring it, reading a binding before its declaration completes, reading a catch binding.
  J105-SC1: a closure in the body over a `for (let ...;;)` head binding reads its iteration's copy (JS copies the binding into
  each iteration before the update runs), bound as `i=i`; still refused: one the body assigns after the closure is made, or in a
  loop around both (`it reads `i`, a `for (let ...;;)` head binding the body assigns after the function is made`), and a function
  defined in the head itself (fixtures `sc1/l*`). J105-SCX (SCR M2): a loop `let` (or `for (let ...;;)` head) a closure reads and a later
  write changes is a per-iteration cell (`v = [value]`, read `v[0]`, a closure binds the iteration's cell, a C-style head copies it
  before the update), so the closure reads the iteration's binding as it is when called; still refused: a closure made before the
  declaration, a `for-in` or destructured `for-of` head (`it reads or writes a binding of this loop head that a later write changes`),
  and a loop closure over a catch binding the handler assigns (fixtures `scx/b*`, `l*`, `n17`-`n22`). No run-time refusal.
- **R2.10, `++` / `--` and compound assignment on a property chain (ADLC B3, #27; `b3_prop_update`).** `chain.k++`, `--chain.k`, `chain.k op= v`
  (`+`, `-`, `*`) as a statement, and `++` / `--` as a statement or a value, where `chain` is a local or module name, `this`, or non-optional static members of those (J105-OP2 widens all of this: any receiver, every compound operator, and compound assignment as a value; see the *Statements* and *Expressions* tables). The
  receiver is evaluated once; the property is read once, ToNumeric'd and written through the frozen-guarded put (a new key goes last);
  a getter-only accessor raises V8's TypeError. Still refused: optional chains. Run-time refusal: `++` / `--` of a BigInt.
- **R2.11, assignment as a value (ADLC B3, #27; `b3_assign_expr`).** `x = e`, `x += e`, `x -= e`, `x *= e`, `x ??= e`, `x ||= e`, `x &&= e`, with `x` a
  local of the enclosing function (or captured from an enclosing one); the value is the right-hand side (or the unchanged `x` when a logical
  form short-circuits); chains are right-associative and the evaluation order is JS's. J105-OP2: every compound operator, a module `let` from a function, and member targets
  (*Expressions* table). Refused: destructuring targets (statement forms only), assignment inside a callback lowered as a lambda or in a
  comprehension (a member target's plain `=` excepted: `_js_set` needs no walrus), closures over loop bindings the loop assigns.
- **R2.12, object rest in a declaration (ADLC B3, #27; `b3_object_rest`).** `const { a, b: c, ...rest } = e` and `const { ...copy } = e` (also `let`) bind
  `rest` to a fresh unfrozen plain object of the own enumerable string keys of `e` not named in the pattern, in `Object.keys` order.
  `rest` is a plain identifier (any other is a SyntaxError in JS); a default naming `rest` stays refused (J105-SCX, SCR m1: a computed key is accepted, see *Not supported*). A nullish source
  raises V8's TypeError when the source is a name, `null` or a `.name` chain; any other nullish source expression raises a run-time
  "outside the subset" TypeError.
  J105-SCX (SCR n32 / n34, driver ruling 2026-12-22): a pattern without a rest too: `const { b } = v` over `null` / `undefined`
  is V8's `Cannot destructure property 'b' of 'v' as it is null.` (`_js_destructure_guard` before the first read; a call
  source is worded `f(...)`, as V8 words it), not Python's read error; an object or array literal initializer needs no guard.
- **R2.13, destructuring parameters (ADLC B3, #27; `b3_pattern_params`).** An object pattern (`{ a, b: c, ...rest }`, defaults) or a flat array pattern
  (`[a, , b]`) as a parameter of a function, method, constructor or arrow, with an optional `= {}` default applied only for `undefined`;
  bound left to right; V8's null / undefined TypeErrors are reproduced. J105-SC1, J105-GY2: nested patterns, an array rest and defaults at every level, in
  a callback too (`nested_patterns`). Refused: a default reading a later parameter or a body local. Run-time refusals: an array parameter given a
  value that is not an array, string, Map, Set, primitive or plain object; null / undefined after an object-pattern parameter.
- **R2.14, rest parameters and spread arguments (ADLC B3, #27; `b3_rest_params`).** `...name` last in a function, method,
  constructor, static method or arrow is a fresh mutable array. `f(a, ...xs, b)` iterates `xs` through the iterator protocol (array, string by
  code point, Map entries, Set, generator call) for compiled functions, methods, `new C(...)` of a compiled class and `Math.max` / `Math.min`;
  a non-iterable raises Node's TypeError. A rest that is a pattern (`...[a, { b }]`, J105-GY5) takes that array apart after the other parameters. Refused: a spread into a builtin of a fixed argument count (J105-GY2: one whose row takes any number takes a spread). Run-time refusals: more than 100000
  spread items; a nullish operand whose source V8 prints in a form the subset does not model.
- **R2.15, `switch` case bodies (ADLC B3, #27; `b3_switch_block`).** A clause may be a single `{ ... }` block ending in `break`, `continue`, a return or a throw
  (its `let` / `const` are scoped to the block); the last clause may end without `break`. J105-CF1 lowers a non-last clause that falls through, a `default`
  that is not last and a `break` that does not end its clause (*Statements*). Still refused: a brace-less `let` / `const` under one case that another
  clause mentions.
- **R2.16, the comma operator (ADLC B3, #27; `b3_comma`).** Accepted in a value, as an expression statement and in a C-style `for` update; operands run left
  to right and the last is the value. Refused: a comma expression as a callee (`(0, o.m)()`), a `for` init other than a `let` declaration, a non-update
  operand in a `for` update, an `x++` operand where `x` is named elsewhere in the statement.
- **R2.17, `do S while (c)` (ADLC B3, #27; `b3_do_while`).** The body runs once before the test; a `continue` in the body runs the test; closures in the body follow
  the loop-closure rules (R2.9). Refused: a test that needs hoisted statements (J105-CF1 lowers a labelled `do-while`). No run-time refusal.
- **R2.18, an Error subclass constructor with statements before `super(...)` (ADLC B3, #27; `b3_error_prologue`).** The statements may compute `super`'s arguments from locals or
  throw (no instance is made); they run before the class fields, which run right after `super` returns. A prologue that names `this`, `super`, `new.target`
  or `return` is refused, as is a conditional, nested, second or expression `super`, and a prologue in a class with `[[python_args]]`. No run-time refusal.
- **R2.19, `new WeakMap()` / `new WeakSet()` (ADLC B3, #27; `b3_weak`).** `get` / `set` / `has` / `delete` and `add` / `has` / `delete` by identity;
  a primitive key throws V8's TypeError; `has` / `get` / `delete` of a primitive answer false / `undefined` / false; `typeof` is `"object"`, `JSON.stringify` is `{}`.
  J105-RF2 (object model 7.3; `rf2_reflection`): construction from an iterable (`new WeakMap([[k, v]])`, an entry that is no object is V8's `Iterator value x is
  not an entry object`), a symbol key that `Symbol.for` did not register, `new WeakRef(target)` and `ref.deref()` (an invalid target is V8's
  `WeakRef: invalid target`), `String(w)` / a template / `Object.prototype.toString.call(w)` (`[object WeakMap]`, `[object WeakSet]`, `[object WeakRef]`) and
  `Object.keys(w)` (`[]`). A key Python can weakly reference (a promoted object, a class instance, a function) is held weakly and leaves the map when it is
  collected; a `dict`, a `list` or a symbol cannot be (Python refuses a weak reference to one), so it is held strongly: the difference shows only through
  collection timing, which no answer of the subset can observe (no size, no iteration). Refused: a second constructor argument (`argument count for new
  WeakMap`), `instanceof WeakMap` / `WeakSet` / `WeakRef` (until the globals are values: FM4), `console.log` of a WeakMap or WeakRef, `FinalizationRegistry`.
  J105-NG1: `new WeakSet(iterable)` is the row `global.WeakSet.new` (each member added; a primitive or a `Symbol.for` symbol is V8's TypeError
  `Invalid value used in weak set`; `null` / `undefined` an empty set), and `console.log` of one prints `WeakSet { <items unknown> }`. Run-time refusals:
  iteration, `clear`, other members. See *Known limits* for what Node answers and this subset refuses.
- **`Object.prototype`, `Function.prototype` and native detection (J105-RF2, docs/compiler/object-model.md 5.5, 7.2; `rf2_reflection`).**
  `Object.prototype.hasOwnProperty`, `isPrototypeOf`, `propertyIsEnumerable`, `toString`, `toLocaleString` and `valueOf` are
  method values (`.call` / `.apply` / `.bind` as J105-FM3's), and the same values answer an inherited read off an object
  (`({}).hasOwnProperty`, `o[k](...)`), where the inherited-name refusal stood. `Object.keys(Object.prototype)` is `[]`, its
  names are `in` it. `Function.prototype` is a callable answering `undefined`, the prototype of every function, its own
  prototype `Object.prototype`. `Function.prototype.toString.call(f)` is `function hasOwnProperty() { [native code] }` for a
  builtin method value, `function () { [native code] }` for a bound function and `Function.prototype`, the source text for a
  compiled function (DR20's sidecar), V8's TypeError for a non-function. Merged with J105-FM4 (J105-RFX): a builtin
  constructor or function read as a value is FM4's (`Function.prototype.toString.call(Map)` is `function Map() { [native code] }`,
  `getNative(root, 'Map')`), `Object.prototype.constructor` and `({}).constructor` are FM4's `Object` value, and one
  table (`_JS_OBJECT_PROTO_FACES`) holds the `name`, `length` and native text of every `Object.prototype` method value.
  Refused: `__proto__` and the legacy accessors (J105-PM1's), `Function.prototype()` called in place; writing, defining or
  deleting on a builtin prototype stops loudly at run time. `o.hasOwnProperty(k)` and `o.propertyIsEnumerable(k)` called directly are rows
  `method.hasOwnProperty` / `method.propertyIsEnumerable` (`object.toml`): the receiver's [[Get]] of the name, so a
  class's or a prototype's own method runs, else `Object.prototype`'s; `null` / `undefined` are V8's TypeError, a
  receiver without the method (a null-prototype object) is V8's TypeError worded by the call's text (J105-RFX, RFR B6)
  in a module that can make one, else stops loudly.
- **`Object(value)` and `new Object(value)` (J105-RF2, docs/compiler/object-model.md 5.6; rows `global.Object.call`, `global.Object.new` in `dictionary/ecma/object.toml`).**
  ToObject: an object is returned as it is, `null`, `undefined` or no argument give a new `{}`, a string, number, boolean or
  BigInt gives a fresh wrapper object: `typeof` `object`, `===` only to itself, `==` and `String` through its primitive, a
  string's `length`, indices and `Object.keys` read through, `in` answers the primitive's own and prototype names (lodash's
  `baseHasIn`), `Object.prototype.toString` its tag, JSON its primitive. Refused: `Object(symbol)` (a loud stop), `instanceof`
  against `Number` / `String` / `Boolean` (J105-FM4's builtin constructors as values), a spread argument.
- **`new Proxy(target, handler)` and `Proxy.revocable` (J105-RF2, docs/compiler/object-model.md 7.1; `rf2_reflection`).** Every trap
  (`get`, `set`, `has`, `deleteProperty`, `ownKeys`, `getOwnPropertyDescriptor`, `defineProperty`, `getPrototypeOf`,
  `isExtensible`, `preventExtensions`, `apply`, `construct`) runs where JS runs it, in ECMA-262 10.5's order, with its
  invariants checked against the target in V8's words; a handler without the trap forwards to the target. A proxy is read and
  written by every helper (`in`, `delete`, `Object.keys` / `entries` / `values`, for-in, spread, JSON with `toJSON`, `String`,
  `Object.prototype.toString`, `Array.isArray`, `Reflect.*`, `Object.getOwnPropertyDescriptor` / `defineProperty` /
  `hasOwn` / `getPrototypeOf` / `isExtensible` / `preventExtensions`), `typeof` is `function` for a callable target, a proxy is
  a weak key, and `Reflect.set(t, k, v, proxy)` writes through the proxy's own traps (zod's transparent proxy). `revoke()` makes
  every later operation but `typeof` V8's `Cannot perform '<op>' on a proxy that has been revoked`. The target's allocation
  site is a reflective receiver (rule P). Refused: a third constructor argument (`argument count for new Proxy`); `Proxy` read
  as a value (`typeof Proxy`, `Proxy(...)` without `new`: `global Proxy`, FM4's value rows); `new p(...)` of a local holding a
  proxy (`new p`, J105-PM1's `new` of a value; `Reflect.construct(p, args)` runs the trap). A proxy of an array (J105-RFX,
  RFR B3/B4) is not a `list` to the runtime: `Array.isArray(p)` is `_js_is_array` in a module whose text names `Proxy` (IsArray
  through the proxy, V8's TypeError once revoked); `for-of`, spread, an array pattern, `Array.from` and `new Set(p)` take
  Node's trap sequence (`@@iterator`, then `length` and the index per step); an array method called on
  it (J105-G1RT4, `_JsPxView`) runs Array.prototype's algorithm through the traps in Node's order. Known limit (loud): a
  method a `get` trap replaces, `copyWithin`, `lastIndexOf`, a hole met on the way, a write past the end (a hole), a delete of
  an element of the target, and a `set` trap that keeps the `length` a method shortens where no `deleteProperty` trap is.
- **R2.20, `Math.round(x)` and `Date.parse(s)` (ADLC B3, #27; `b3_round_parse`).** `Math.round` follows ECMA-262 (a tie toward +Infinity; NaN, the infinities and the sign of
  zero kept: `Math.round(-0.4)` is `-0`). `Date.parse(s)` of a string in the ECMA-262 date-time format (`YYYY`, `YYYY-MM`, `YYYY-MM-DD`, optionally `THH:mm`,
  `:ss`, `.fraction` of up to 9 digits and `Z` or `±HH:mm`; six-digit `±YYYYYY` years). A date-only form is UTC; a day up to 31 runs into the next month as in V8; an
  out-of-range date-time is NaN. Refused at compile time: any `Math` or `Date` member not in the tables above (J105-OC2 and J105-OC4 added rows for `Math.sqrt`, `log`, the trigonometric and hyperbolic functions and the constants; J105-VR1 added `Math.ceil`; `Date.now()`, `Math.floor` and `Math.max` are accepted by earlier tables). Run-time refusals: `Date.parse` of a non-string, of a non-ISO string (J105-DT3: beyond the listed shapes, see the `Date.parse` forms entry)
  (V8's fallback formats). J105-DT1: a date-time with no `Z` or offset is local time, answered under `TZ=UTC` or `TZ=America/New_York` (1970..2037) and refused otherwise. See *Known limits*.
- **R2.21, `s.localeCompare(t)` (ADLC B3, #27; `b3_locale_compare`).** Exactly one argument, compared by the ASCII part of ICU's root collation and answering -1, 0 or 1: letters ignore
  case, digits sort before letters, punctuation and symbols sort before digits in ICU's order, control characters U+0000-0008, U+000E-001F and U+007F are ignored, and only
  when the strings are equal at that level does a lower-case letter sort before the upper-case one. A non-string argument is compared as its string. Run-time refusal: a
  non-ASCII character in either operand. A locales or options argument and a call with no argument are refused at compile time. See *Known limits* for the locale limit.
- **R2.22, `structuredClone(v)` / `globalThis.structuredClone(v)` (ADLC B3, #27; `b3_structured_clone`).** One argument: a deep copy of primitives, plain objects, arrays (holes kept), Maps and
  Sets, each source container copied once so cycles and shared references keep their shape; the copy is not frozen. Refused at compile time: an options argument, any other use
  of `globalThis`, `structuredClone` read as a value. Run-time refusals (not catchable by `try` / `catch`): a class instance, a function, a WeakMap / WeakSet or any other value;
  nesting deeper than 1000 levels. See *Known limits*.
- **R2.23, re-exports (ADLC B3, #27; `b3_reexport_default`).** `export { a }`, `export { a as b }`, `export { default as X }`, `export { default }`, `export { x as default }` from a compiled module of the call re-export
  the target's binding; `import { X } from './index'` and `import D from './index'` resolve through it (chains and cycles included); a re-exported class keeps its identity (`instanceof`,
  `new`, static calls, `extends`). An explicit re-export beats `export *`; `export *` skips `default`; a name two `export *` provide from different bindings is exported by neither.
  Still refused: a re-export of a name the target does not export, a re-export of a module-level `let` that its module assigns (J105-MA3: one its module never assigns
  after its declaration is re-exported, see the `let` row above), an exported name the module already exports, two re-exports lowering to one Python name, an import attribute,
  a source that is no compiled module. `export * as ns` compiles since J105-MA1 (see the `export * as ns` row above). No run-time refusal.
- **R2.24, a method whose comments name `this` / `super` / `arguments` / `new.target` (ADLC B3, #27; `b3_method_comment`).** The R2.7 check ignores comments, so such a comment does not refuse the method. It still reads
  string and template text, so a method whose string literal spells one of those words stays refused (conservative).

Also added by the B3 closure work (not R2 rows): the table rows (*Expressions*) for `forEach` and `xs.length = n` are authoritative. In short: `m.forEach(cb)` on a `Map` / `Set` walks the table live as V8 does (an entry added during the walk is visited, one deleted before it is reached is not, one deleted and added again is visited again, `clear()` ends it), and so do `for...of` over a Map or Set and over its `keys()`, `values()` and `entries()` (`Set.entries()` yields `[item, item]`). `a.length = n` needs `n` to be a whole number in [0, 2^32 - 1], else `RangeError: Invalid array length` (as Node; a non-integer `n` such as 1.5 raises it); a longer length is exact on an array made by `new Array(n)` and refused at run time on any other.

Iterators of a Map or Set (`m.keys()`, `m.values()`, `m.entries()`, `s.entries()`) can be destructured: `const [a, b] = m.keys()` steps the iterator lazily in V8's order (one step per name, holes included, `undefined` after the end), an iterator held in a variable is not closed, so a later destructuring or loop resumes where it stopped. Rest (`[a, ...r]`), nested and defaulted array patterns over them are refused at compile time. Other uses of the iterator object are refused at run time with a labelled `TypeError` where Node answers: `.length`, `[i]`, `String(it)`, `Object.keys(it)`, `structuredClone(it)`, JSON of it; `instanceof Object` is refused at compile time, and `.concat` of an iterator at run time (J105-TF1: `.concat` is a row; an iterator has no `concat` of its own).

## Dynamic RegExp, regex literals and the engine (ADLC DR, #48)

Spec: `docs/adlc/specs/DR-spec.md`. The parity reference is Node 26.13.0 (ICU 78.3, Unicode 17.0). A construct is
either answered as Node answers it or refused loudly: at compile time when it is static (a regex literal, a call
shape), and at run time, uncatchably (`crabpot: ... is outside the subset`; `_js_catch` re-raises it, so a generated
`catch` never sees it), when only the value can tell (a pattern or flag string built at run time). Where Node throws a
`SyntaxError`, crabpot throws the same catchable one. No change to the compiled source or its dependencies is ever
needed for an ordinary regex.

| Construct | Emitted | Meaning |
|---|---|---|
| regex literal `/p/f`, every flag set (DR8; DR-T12F1 retired the old shared `re.Pattern` constants, so the B3 set no longer differs) | `_js_regexp_fresh(_JS_REP_<n>)`, with the module constant `_JS_REP_<n> = _js_regexp_program_literal(<source>, <flags>)` built at import | a fresh `_JsRegExp` per evaluation (own identity, `lastIndex` 0) over a shared immutable program. Every literal is checked by oxc at compile time; a literal Node rejects is a syntax error. A pattern the runtime defers refuses where the literal is evaluated, so one such literal does not stop its module from loading |
| `new RegExp()`, `new RegExp(p)`, `new RegExp(p, f)` (DR1, DR-T4) | `_js_regexp_new(p, f)` | a fresh `_JsRegExp` with `lastIndex` 0. An absent or `undefined` pattern is the empty pattern (source `(?:)`); a `_JsRegExp` pattern gives its source, and its flags when `f` is `undefined`; any other value goes through `_js_str`; flags `undefined` are `""`, any other value goes through `_js_str`. A regex literal as the pattern answers as Node (it is a `_JsRegExp`). The program is shared through a bounded cache of 512 entries keyed by `(source, flags)` |
| `new RegExp(`...${n}...`)` whose substitutions are whole `{n}` repeat counts (J86) | `_js_regexp_dynamic("<pattern>", n, ...)` | a fresh `_JsRegExp`, built through the same program cache and fast path as `_js_regexp_new(p)` (DR-TT1; it used to build a `re.Pattern` the methods refused). A count that is not an integer in 0..65535 is a refusal. A template the J86 grammar refuses, or one with a flags argument, takes the general `_js_regexp_new` path |
| `_JsRegExp` | a runtime class holding its program (source, flags, parsed pattern, chosen matcher) and its own `lastIndex` | `typeof` is `"object"`, `JSON.stringify(r)` is `{}`, `r instanceof RegExp` holds, equality is identity, `structuredClone` resets `lastIndex`. A `_JsRegExp` is a value of the subset at the host crossing |

The `regex` proven fact (a compiled `re.Pattern` without `g`) and the `_js_re_exec` / `_js_re_replace` / `re.search`
fast paths of the Types tables were retired with the `re` literals; no regex fact is proven any more.

### Engine and fast path

A pattern and its flags go to one decider, `_js_regexp_program(source, flags)`, in the runtime, for a literal (at
import) and a dynamic pattern alike: it parses and validates the pattern as Node does, decides between the fast path
and the engine, and compiles. The fast path is `re` over UTF-16 code units compiled with `re.ASCII`. The engine is
a port of the ECMA-262 §22.2.2 backtracking semantics in pure-stdlib Python, run as a VM with an explicit backtrack
stack (no recursion per subject character). Tests tell the path by `r.program.fast` / `r.program.engine` (whichever is not `None`). The choice
never changes an answer; the fast path is chosen only when one of these rows holds (spec DR6):

> **FP-0 (B3 subset).** Flags ⊆ {`g`, `i`}. `i` only when `ascii_pattern(source)` holds. The runtime fast translator
> accepts the pattern, and it accepts exactly what `translate_regex` accepts (DR7). Proof of equivalence: B3's
> existing proofs. This is the rule literals have used since J86 and J103-U6. The text is `translate_regex`'s
> output, prefixed with `(?i)` under `i`.
>
> **FP-U (`u`, widening).** Flags are `u`, or `u` with `g`. There is no `i`, `m`, `s`, `y` or `d`. The pattern
> passes the `u`-mode parser. Its non-`u` translation passes FP-0. Its least width is at least 1. Every atom's match
> set contains no surrogate (U+D800–U+DFFF) and no astral code point. That means no `.`, no negated class, no
> `\D \W \S`, and no literal, escape or class member at or above U+D800. `\s` is allowed: its set is BMP and has no
> surrogates.
> *Proof.* Under these conditions every atom matches only one non-surrogate BMP code unit, which is the same
> character in both views. So the `u` and non-`u` meanings agree at every position that is not inside a surrogate
> pair. A match of least width ≥ 1 starts at a unit its first atom matched, which is not a surrogate. So no match
> starts inside a pair. That holds for the search loop, for `lastIndex`, and for the `u` rule that moves a mid-pair
> `lastIndex` back to the pair start (the pair is astral, so no atom matches there either). Lookarounds and `\b`
> see a surrogate unit (non-`u`) where `u` sees an astral code point. No atom or word test matches either, so the
> answers agree. `u`'s stricter syntax is checked by the parser before translation. So `u` changes nothing but the
> syntax. X1–X4 all satisfy FP-U.

Every other pattern runs on the engine. A row may widen only by a spec change that states its proof and a test that
pins it. The fast path and the engine are tested against each other on the same inputs.

**Memoization (DR19, #48).** Node's backtracking is exponential on a pattern such as `(a*)*b`, `(a+)+b` or `(a|aa)+$`.
The engine records each state that has already failed and fails at once when it reaches that state again (after Davis
et al., IEEE S&P 2021, and Ruby 3.2's Onigmo cache). **It applies only to a pattern that runs on the engine**, and
only if the pattern has no backreference and no lookaround. It starts late: a run memoizes only after it has popped
more than `4 * (n + 1) + 64` entries for a subject of `n` units, so a pattern that does not backtrack much pays
nothing. **Answers are unchanged**: the same match, captures, `lastIndex`, `SyntaxError` and refusals as without it,
except that a match which hit the backtrack ceiling (*Budgets and limits*) before may now answer.

*Which patterns run on the engine (DR6).* A pattern takes the Python `re` fast path when its flags are within `g`, `i`
and `u` (`i` only on an all-ASCII pattern, and `u` only under the FP-U row, not with `i`) and the fast translator
accepts it. Any other flag (`d`, `m`, `s`, `y`, `v`), a repeated flag, a non-ASCII pattern under `i`, or a pattern the translator
refuses sends it to the engine. The fast path does not memoize, so a pattern on it keeps Python `re`'s cost. For a
nested quantifier that cost is exponential, as in Node. Probe at this commit, subject `"a"*n + "c"`, `new RegExp(src,
flags).test(subject)`: `/(a+)+b/` with no flags is on the fast path, 0.19 s at 22 a's and 0.74 s at 24 (it
quadruples every two units); `/(a|a)*b/` with no flags 0.35 s at 22 and 1.41 s at 24; `/(a|aa)+$/` with no flags 0.0045 s
at 22 and 0.031 s at 26 (exponential, with a smaller base). The same three patterns with flag `s` run on the engine
and answer in under a millisecond at each size. `/(a*)*b/` with no flags is already on the engine (the fast translator
refuses a quantified group that can match empty), so it is memoized without a flag.

Measured (DR-T19, `dr-bench`; the benchmark forces the engine, by flag `s` or `engine_re`, so these figures are for
engine runs): against Node, `(a*)*b` 0.002x, `(a+)+b` 0.003x and `(a|aa)+$` 0.017x of Node's time on the same subject;
linear in the subject, `(a*)*b` 0.365 s at 50,000 units and 0.728 s at 100,000 (`(a+)+b` 0.459 / 0.922, `(a|aa)+$`
0.498 / 0.996; ratios 1.99–2.01 for a doubled subject); peak memory 21–44 MB; the non-catastrophic cases move by at
most 1.12x (`X3` 1.043x, `(?:a|b)*c` 1.102x). A pattern outside the scope keeps V8-like exponential cost: a
backreference or a lookaround (`(a*)*\1b`), and a pattern the fast path takes (the three above with no flag that sends
them to the engine; `(a|a)*b` stays exponential unless a literal prefilter answers first). Nothing caps the time of such
a pattern; it answers, it does not refuse. The same pattern with a flag that sends it to the engine, such as `s`, is
memoized and runs in linear time; the answer does not change.

### Flags, syntax and errors

- **Flags** `d g i m s u y` in any combination but `u` with `v`. A flag string is validated as ECMAScript does (every
  character in `dgimsuvy`, no repeat, not `u` with `v`); a bad one throws a catchable `SyntaxError`,
  `Invalid flags supplied to RegExp constructor '<flags>'`. `.flags` lists them in the order `dgimsuvy`.
- **Syntax.** The parser accepts exactly what Node accepts, in each mode: the ES2025 grammar under `u`, and ES2025
  Annex B without it (a lone `]` or `}`, a `{` that starts no quantifier, legacy octal escapes, `\8` and `\9`, a
  decimal escape above the group count, `\c` as a backslash, identity escapes, `\k` as an identity escape when the
  pattern has no group names, a class escape at the end of a range, and a quantified lookahead). Also covered:
  named groups, duplicate names in different alternatives, `\u{...}` under `u`, variable-length lookbehind, `[]`
  and `[^]`, and modifier groups `(?ims-ims:...)`.
- **Errors.** An invalid pattern throws a catchable `SyntaxError` (`e.name === "SyntaxError"`, `e instanceof
  SyntaxError`) with V8's `Invalid regular expression: /<source>/<flags>: <reason>` for the 21 reasons the runtime
  reproduces (table M of the spec). For any other reason (for example `Too many captures`) the error is thrown but
  reading its `message` is refused (`crabpot: the message of this RegExp SyntaxError is outside the subset`). A literal
  Node rejects is a syntax error with a source location at compile time. oxc's check is corrected where it differs
  from Node (`\A`, `\Z`, `\z` and `\c` before a non-letter under `u`; `\0` before a digit under `u`; a decimal escape
  above the group count under `u` in a pattern with modifier groups; a group name used twice outside alternatives;
  `\c` in a class range). The check is per literal. A literal whose syntax the check cannot tell apart from Node's
  is a load-time refusal, never a wrong answer.
- **The flag `v`** is refused, and so is every pattern given with it, including a pattern Node itself rejects with
  a `SyntaxError` (the flag string validates first, so a bad flag string still throws Node's error).

### Semantics

- Without `u` the engine matches UTF-16 code units (an astral character is two units, a lone surrogate is matched as
  written); with `u` it matches code points. `\d` and `\w` are ASCII, `\s` is the ECMAScript set, `.` excludes the four
  line terminators unless `s`, `^` and `$` with `m` see all four. Every iteration of a quantified group clears its
  captures, and an empty iteration after the minimum fails (`(a*)*` on `b` is `["", undefined]`).
- **Lookaround, backreferences, named groups.** Lookahead and lookbehind are atomic; captures of a positive one are
  kept, of a negative one dropped; a lookbehind matches leftwards (`(?<=(\d+)(\d+))$` on `1053` is `["", "1", "053"]`).
  A backreference by number or name matches empty when its group has not taken part (a forward reference, a group in
  another alternative, one still open); with duplicate names `\k<n>` follows the group that took part. `groups` holds
  every group name in source order (`undefined` for a group that did not take part; a duplicate name takes the
  participating group's value) and is `undefined` when the pattern has no names.
- **Search under `u`.** The engine reproduces V8's search, which tries every UTF-16 position: inside a surrogate pair
  no character starts or ends and a backreference fails, but a zero-width construct (`\B`, `(?!.)`, `^` under a
  lookaround) can match there, and a `lastIndex` inside a pair is tried at the pair's start and then at itself.
- **Case-insensitive matching (`i`).** Without `u` two characters match when their upper cases are one character each
  and equal (a non-ASCII character never matches an ASCII one: `ſ` is not `s`, `K` is not `k`, `ß` is not `ẞ`). With
  `u` simple case folding is used (`ſ` is `s`, `K` is `k`, `ß` is `ẞ`, `σ ς Σ` are one, Deseret, Cherokee, Osage and
  Adlam fold, `ǅ ǆ Ǆ` are one), `\w` and `\b` also hold U+017F and U+212A, and a bracket class matches a character
  when any case variant of it is in the class (so `[^\W]` holds U+212A). A backreference compares by the same rule.
  The fold, and the categories of a group name's characters, are Unicode 17.0's (Node 26.13's) on every Python: tables
  that `scripts/gen-unidata.py` writes under Python 3.15.2 into the lazily loaded `_unidata.py` (J105-PY1, moved there by J105-PYX), not the running Python's.
- **Modifier groups.** `(?m:` `(?s:` `(?-m:` `(?-s:` switch those flags for their body. A modifier group that changes
  `i` (`(?i:` while `i` is off, `(?-i:` while it is on) is refused at construction (see the list below) unless its body
  is only bare literal characters (no nested group, not even a modifier group of the same kind), it is unquantified,
  and it is not inside a capture group, a lookaround or a quantified group: `(?i:a)` and `/(?-i:abc)d/i` answer;
  `(?i:[a-z])`, `(?i:\w)`, `(?i:a+)`, `(?i:\b)` and `(?i:a(?-i:b)c)` refuse. The reason is that V8 answers these
  differently per regexp tier (interpreter, optimized and unoptimized code) and as the process ages, for example
  `/(?i:\b)(.)\1/u.exec("aA")` is `null` by default and `["aA","a"]` unoptimized, so Node has no single answer; 250 of
  190,080 grid cases with a nested modifier group disagreed, and the earlier "8.3M clean" claim is withdrawn. The
  evidence is empirical: no other disagreement was found (docs/adlc/dr-test262.md has the counts). The test
  `v8_tiers_still_disagree_on_those_patterns` fails on purpose once V8 fixes this, which says the refusal may be
  lifted. Groups that change only `m` or `s` are unaffected. The run-time text is `crabpot: a RegExp modifier group that
  changes the flag i around anything but literal characters (V8's regexp tiers answer it differently) is outside the
  subset` (DR21.2: it, and the sentinel test, stay until the pinned Node carries a V8 fix).

### Objects, `lastIndex`, properties and methods

- **`lastIndex`** follows RegExpBuiltinExec: read only with `g` or `y`; the search starts there (`y` anchors the match
  there); a failure sets it to 0, a success under `g` or `y` sets it to the match end; a value past the length fails;
  under `u` a `lastIndex` inside a surrogate pair is tried at the pair's start. `re.lastIndex = n` (also `+=` and `++`)
  stores a number; ToLength runs where `exec` reads it. A write of anything that is not a number is outside the subset,
  as is writing `source`, `flags` or any other property of a RegExp.
- **Properties.** `source` (the pattern as `RegExp.prototype.source` writes it: `/` outside a class escaped, line
  terminators written as `\n` `\r` `\u2028` `\u2029`, the empty pattern `(?:)`), `flags`, `global`, `ignoreCase`,
  `multiline`, `dotAll`, `unicode`, `unicodeSets` (always `false`), `sticky`, `hasIndices` and `lastIndex`; any other
  key reads `undefined`. `String(re)`, a template and `toString()` give `/source/flags`. Reading a method (`re.test`)
  as a value stays outside the subset.
- **`test` and `exec`** work on any `_JsRegExp`, a `g` literal included (`/x/g.test(s)` and the `exec` loop answer as
  Node). `exec` returns `index`, `input` and `groups`; under `d` it adds `indices`, an array of `[start, end]` pairs
  (`undefined` for a group that did not take part) with `indices.groups`.
- **`match`, `matchAll`, `replace`, `replaceAll`, `search`, `split`** take a regex literal or a `new RegExp` value.
  With `g`, `match` and `replace` set `lastIndex` to 0 first and leave it at 0 (also after an `exec` loop); an empty
  match moves on by one code point under `u` (a unit otherwise); `matchAll` works on a copy that starts at the regex's
  `lastIndex`, leaves the regex alone, is lazy, and may be stored and consumed by `next()`, a for-of, a spread or
  `Array.from` (`.length`, `[i]` and array methods on the iterator refuse at run time); a string argument is made
  `new RegExp(x, "g")`. `matchAll` and `replaceAll` of a regex without `g` throw Node's TypeError. A sticky regex is
  matched at its `lastIndex` only. `s.search(re)` answers the first match's index or -1 and leaves `lastIndex` as it was;
  a string, number, boolean, `null` or `undefined` argument is first made `new RegExp(x)`.
- **`replace` and `replaceAll` replacements** (DR-TX1): a string whose `$$ $& $\` $' $n $nn $<name>` patterns are
  expanded as GetSubstitution does, or a function called as Node calls it (`match`, the captures with `undefined`
  for one that did not take part, the position, the subject, and the `groups` object when the pattern has named
  groups); any other value goes through ToString. A class as the replacer is refused at run time. A declared function
  that takes fewer or more parameters than it is called with gets `undefined` for the rest or ignores the extra
  arguments, as JS does (also `map`, `filter`, `find`, `findIndex`, `some`, `every`, `flatMap`, `reduce`, `forEach`,
  `sort`, `Array.from`, the `JSON.stringify` replacer and `then` / `finally` handlers); a function value that is a
  variable, a parameter or a member is still refused at compile time.
- **`split`.** Without `y`, `s.split(re)` is V8's plain search, and only while the regex's own `lastIndex` is a
  Smi (an integer in 0..2^31-1, which includes the default 0); with `-0`, a negative, a fraction, NaN, Infinity or a
  value from 2^31 up, the sticky splitter of the spec runs. With `y` the sticky splitter runs. Under `u` a zero-width
  match of the plain search may split a surrogate pair, as V8's does. `split` never changes `lastIndex`. A limit (a
  second argument) is refused at compile time.
- **`+`.** `number + boolean`, `+ null` and `+ undefined` answer as Node (ToNumber); a function operand (`1 + f`) is
  converted to its source text as *Function to string* below says (`"1function f() ..."`). A plain object or an instance is converted by ToPrimitive on both operands.

### Function to string (ADLC DR, #48, DR20)

| Construct | Emitted | Meaning |
|---|---|---|
| `String(f)`, `` `${f}` ``, `'' + f`, `1 + f`, `[f].join()` and `f.toString()` of a function declaration, a function-valued `const`, a nested arrow or a class | `_js_str`, `_js_to_primitive`, `_js_m_toString` (all through `_js_function_source`); the emitted `.py` is byte-identical to the one without this feature | the TypeScript source text of the function, as Node 26.13 answers it: the slice from `function` (or `class`, or the arrow's parameters; `export` is not part of it) with every type-only range (annotations, generics, `as`, `satisfies`, `!`, `implements`, `private`, `readonly`) blanked to whitespace of the same UTF-8 length, comments, spacing and line terminators kept. `f.toString(99)` answers the text, as Node does. It answers only when the sidecar identifies the function; otherwise it refuses |

- **The sidecar.** The compiler writes `<stem>.crabpot-src.json` beside each module that has at least one entry, where
  `<stem>` is the module file's name up to its first `.`: `-o out.py` writes `out.crabpot-src.json`; `--out-dir` writes
  it beside each `.py`; the package layout writes `__init__.crabpot-src.json` for a package's `index.ts` (and
  `sub/m.crabpot-src.json` beside `sub/m.py`); `--runtime-module` writes it the same way. `--emit-runtime` and `--emit-adapters`
  write none, and a module with no entry writes none (a stale `crabpot` sidecar at that path is removed; a file that
  is not a crabpot sidecar is left alone; a foreign file at the path of a module that has entries is overwritten).
  It is UTF-8 JSON: `{"crabpot_function_sources": 1, "source_sha256": "<the module's header sha>", "functions": [{"qualname", "line", "text"}]}`.
- **It must ship beside the `.py`.** The first conversion of a function reads `sys.modules[M].__file__`, finds the sidecar
  and the `.py` of the same stem beside it, and checks the sidecar's `source_sha256` against the `# source-sha256:` line
  in the first 2,000 bytes of the `.py`. A missing sidecar, a missing `.py`, a missing header or a different sha makes
  every function of that module refuse. **A mypyc build must still ship the `.py` and the sidecar** beside the `.so`:
  with only the `.so`, every function refuses (loud, never a wrong text).
- **What identifies a function.** The entry for `(__module__, __qualname__)` whose `line` equals `co_firstlineno` (or a
  class's `__firstlineno__`). The compiler writes an entry only when the qualname occurs exactly once in the emitted
  module, and none for a function that contains TypeScript outside the pinned strip corpus (a type alias in the body, a
  decorator, a parameter property, a `this` parameter).
- **Trust.** It rests on the `.py` header's `source_sha256`. A `.py` edited by hand that keeps the header (and the line
  numbers) is outside the contract: it still answers the TypeScript text of the sidecar. The text itself is not checked.
- **The table is cached for the process,** per module name, with a failed load cached as absent. Reloading a module
  (`importlib.reload`) or loading another file under the same name does not read the sidecar again; a function that kept
  its qualname and line but changed text would answer the old text. Restart the process after rebuilding.
- **Compile-time refusals, so not stripped forms.** `export default function f() {}` (`unsupported export default of
  anything but a class, function or const this module declares`), `declare` (`unsupported function overload signature`
  for `declare function`) and `abstract` (`unsupported abstract class`) never reach the runtime. An async function, or
  an async arrow, used as a value is refused too (`unsupported async function used as a value (it may only be called, as
  the operand of await)`; `unsupported async arrow function (declare an async function instead)`), so no async text is
  ever converted. A declared function exported with `export default name;` is converted.
- **Object-literal method shorthand** (`{ m() {} }`) gets no entry: Node's text starts at the key, which the compiler's
  span does not include. `String(o.m)` compiles and refuses at run time.
- **Run-time refusals** (uncatchable, `_js_catch` re-raises them): `crabpot: String() of a function whose source text is
  not known is outside the subset`. It is raised for: a nested function or lambda in a mypyc build whose module has no `.py` beside it, or that mypyc names as another one that takes other parameters (J105-MYC1);
  a wrapper or runtime helper; a missing, stale or edited sidecar or `.py` (including a hand edit that moves a line); a
  qualname seen twice; a function whose TypeScript is outside the corpus; a bound method; a class with a static
  `toString` or `valueOf` (JS would call it, which is a separate feature); an object whose module has no sidecar.
- A method read as a value (`o.m`, `C.s`) and `.bind` give no source text (J105-FM3: V8's `function () { [native code] }` for a bound
  function); a builtin read as a value (J105-FM4) is V8's `function <name>() { [native code] }`.
- **Cost.** The first conversion from a module with a 1 MB sidecar took 3–4 ms (limit 50 ms); later ones are a dict
  lookup (under 0.004 ms). Importing the runtime or a module opens no file.

### Budgets and limits

- A match whose backtrack stack plus undo log would pass 16,000,000 integers (128 MB) is refused at run time. This
  includes a quantifier with a huge count over a body that is not empty-only (`(a?){4294967295}`, `(|a){huge}`),
  where Node throws a `RangeError`. A quantifier whose body can only match empty (`(?:){4294967295}`, `(){2147483648}`,
  assertions) answers at once, as Node does. A quantifier over a single-character atom pushes one entry, so
  `/^a*$/s` on 1,000,000 `a` answers. Nothing recurses with the subject's length.
- **Huge counts (DR21.1).** `(|a){99999999999}`, `(a?){4294967295}` and `(?:a|){4294967295}b` keep the refusal
  `crabpot: a RegExp that backtracks this deep is outside the subset`. Node throws a catchable `RangeError` there at a
  depth that is not one fixed number, so no exact limit can be stated, and lifting the refusal would be a guess.
  Memoization does not change this verdict (`tests/dr_budget.rs::counts_node_cannot_run_are_refused`).
- There is no time limit. A catastrophic pattern in the scope of *Memoization* above (it runs on the engine) runs in linear time. One outside
  it (a backreference, a lookaround, or a pattern the fast path takes) keeps V8-like exponential cost, is not capped, and
  answers, it does not refuse (before DR19 these patterns ran 25–45 times slower than Node).
- `crabpot::RUNTIME` is at most 455,000 bytes (measured 452,216 after DR-T22); the shipped form is at most 309,000
  bytes (measured 306,984). DR-T22 raised them from 450,000 / 305,000 by the owner's ruling: `RUNTIME` went 2,216 B past
  the old 450,000 limit, and DR20's reader alone is about 2,350 B shipped (spec DR16).

### Verification

`built-ins/RegExp` of test262 `2d7b22ad` was run against Node 26.13.0 (`docs/adlc/dr-test262.md`): no silent
mismatch. Patterns with `\p{..}` made of a string at run time, the flag `v`, subclassing, the `Symbol.*` protocol and property
descriptors are outside the subset. The `docs/adlc/dr-r16.md` replay and the B3 closure (`parity`, `evidence`) are the
non-regression records.

### Property escapes in a literal (J105-GY3)

`\p{...}` and `\P{...}` in a `u` literal compile, inside a class or outside: the compiler writes the code points of the
property into the pattern, so the answer does not depend on Python's Unicode data. The tables
(`src/lower/regex_properties.txt`, made by `scripts/gen-regex-properties.mjs`) are those of Node 26.13.0, Unicode 17.0: every
`General_Category` value, `Script`, `Script_Extensions` and the binary properties, under each of their names. `source`,
`toString` and `flags` show the literal as it was written. A copy of the literal answers as Node too (J105-GY4):
`new RegExp(literal)`, `new RegExp(literal, flags)` (without `u`, `\p` is the letter `p`, as in JS), a copy of a copy, and
the splitter of `s.split(literal)`. A pattern made of a string still refuses the escape (run time, below):
`new RegExp(text, 'u')`, `new RegExp(literal.source, 'u')`.

### Refusals, as emitted

Compile time (the compiler's line is `<file>:<line>:<col>: unsupported <construct>`):

| Construct | Refusal |
|---|---|
| a regex literal with the flag `v` | `unsupported regex flag v` |
| `\p{...}` or `\P{...}` in a `u` literal, naming a script oxc accepts and Node does not (`Script=Hrkt`, `Katakana_Or_Hiragana`; a name oxc rejects is a syntax error, below) | `unsupported regex property escape \p` |
| a literal nested deeper than 256 groups | `unsupported regex nesting deeper than 256 groups` |
| `\c` before a non-letter in a `u` literal (Node: SyntaxError) | not an `unsupported` line but a compile-time `syntax error: <message>`: `/[\c_]/u` gives `syntax error: Invalid Unicode escape`; `/\c1/u`, `/\c/u` and `/a\|\c1/u` give `syntax error: Invalid regular expression: Could not parse the entire pattern`; `/(\c1)/u` gives `syntax error: Invalid regular expression: Unterminated capturing group` |
| `new RegExp(...x)` | `unsupported new RegExp with a spread argument` |
| `new RegExp(a, b, c)` | `unsupported new RegExp with more than two arguments` |
| `RegExp(p)` without `new` | `unsupported global RegExp: RegExp` |
| `re.lastIndex = <a string, template, boolean, null, BigInt, array, object or undefined>` | `unsupported assignment of a non-number to lastIndex` |

Run time (each is an uncatchable `TypeError`; the text is exactly what is raised):

| Cause | Refusal |
|---|---|
| the flag `v` | `crabpot: the RegExp flag v is outside the subset` |
| `\p{...}` or `\P{...}` under `u`, in a pattern made of a string at run time | `crabpot: a RegExp property escape \p{...} is outside the subset` |
| a pattern nested deeper than 256 groups | `crabpot: a RegExp nested deeper than 256 groups is outside the subset` |
| a pattern nested too deeply for the matcher | `crabpot: a RegExp nested this deeply is outside the subset` |
| lookarounds nested too deeply | `crabpot: a RegExp with lookarounds nested this deeply is outside the subset` |
| a match past the backtrack ceiling | `crabpot: a RegExp that backtracks this deep is outside the subset` |
| a modifier group that changes `i` around anything but bare literal characters | `crabpot: a RegExp modifier group that changes the flag i around anything but literal characters (V8's regexp tiers answer it differently) is outside the subset` |
| a bracket class, `\w` or `\W` in a `u` pattern after a modifier group that changes `i` | `crabpot: a u RegExp class or word escape after a modifier group that changes the flag i is outside the subset` |
| `\k<name>` of a duplicated name written inside one of the groups it names | `crabpot: a RegExp backreference to a name from inside one of its groups is outside the subset` |
| a pattern character beyond the code units that the matcher cannot take | `crabpot: a RegExp pattern character beyond the code units is outside the subset` |
| any other construct the matcher does not take | `crabpot: this RegExp syntax is outside the subset` |
| `re.lastIndex` written with a value that is not a number | `crabpot: a RegExp lastIndex that is not a number is outside the subset` |
| writing an accessor (`source`, `flags`, a flag name) or a method name of a RegExp, or any property of a frozen one (J105-PMX: any other key is an expando, read and deleted by name) | `crabpot: assigning 'k' on a RegExp (an accessor, a method or frozen) is outside the subset` (`'k'` is the key) |
| listing or serialising the own keys of a RegExp that holds an expando (`Object.keys`, `JSON.stringify`, `Object.hasOwn`, a descriptor, inspect; J105-PMX) | `crabpot: <what> of a RegExp with an expando property is outside the subset` |
| `delete re.lastIndex` (J105-PMX) | `crabpot: deleting a RegExp's lastIndex is outside the subset` |
| reading `message` of a RegExp `SyntaxError` whose reason is not in table M | `crabpot: the message of this RegExp SyntaxError is outside the subset` |
| a regex literal that oxc accepted and the runtime parser rejects (a disagreement the agreement tests keep empty) | `crabpot: regex literal /<source>/<flags> rejected`, at its first use, or when the module loads if the runtime might refuse the literal (`_js_regexp_waits`) |
| a class as a replacement function | `crabpot: a class as a replacement function is outside the subset` |
| `s.split(x)`, `match`, `matchAll`, `replace`, `replaceAll`, `search` with an `x` whose symbol method (`Symbol.split`, ...) is no function | `crabpot: a Symbol.<name> that is no function is outside the subset` |
| `s.matchAll(x)`, `s.replaceAll(x, y)` with an object `x` whose `Symbol.match` is truthy | `crabpot: an object with Symbol.match as a pattern is outside the subset` |
| a J86 template substitution that is not an integer in 0..65535 | `crabpot: a RegExp repeat count that is not an integer in 0..65535 is outside the subset` |
| `String(f)` and the other conversions of *Function to string* when the sidecar does not identify the function | `crabpot: String() of a function whose source text is not known is outside the subset` |

## Functions as values (J105-FM2, `docs/compiler/function-model.md`)

- **Argument count.** JS passes `undefined` for a missing argument and ignores an extra one. A
  JavaScript module's (`.js`, `.mjs`, `.cjs`) functions, methods and constructors spell every
  parameter `=_JS_UNDEFINED` and take extra arguments in `*_js_extra`; in TypeScript an
  unannotated parameter is spelled so too, and a direct call of a module function that passes
  fewer arguments than its annotated parameters passes `_JS_UNDEFINED` for them (more: they are
  evaluated in order, then dropped). A parameter after the first default always has one
  (`function b(x, y = 1, z)`: `z` reads `undefined`; FM1 probe p03 was Python that does not parse).
  J105-FM4 (driver note 3): every arrow's parameters are spelled `=_JS_UNDEFINED`, annotated or
  not (an arrow is a value a caller the type checker does not see may call with fewer arguments:
  `pick as unknown as () => string`). A TypeScript function declaration or method with annotated
  parameters called so through a value is still Python's TypeError (loud; a follow-up).
  A callback slot (`_js_loosen`) computes its cut once per slot, not per call.
- **Function expressions** (FM1 spec 1, 8.3). A `function (...) { ... }` that reads no `this`,
  `super`, `arguments` or `new.target` (a word in a string or comment counts) is, as a value, the
  nested `def` an arrow used as a value is: every parameter `=_JS_UNDEFINED`, extra arguments in
  `*_js_extra`, closing over the enclosing function's locals; at module level it is a module `def`
  made before the binding, as a module arrow initializer is. It is a value, a callee and a callback
  (`map`, `filter`, `reduce`, `sort`, ...: the `thisArg` such a method passes is not observed, since
  the body reads no `this`). A named function expression's name is bound, inside it only, to the
  function itself (recursion through it; a parameter of the same name shadows it); an assignment to
  that name is refused (`assignment to the const binding`), as is a named one made in a loop that
  reads its own name (`function defined inside a loop: it reads its own name`: each iteration's
  `def` is rebound). An async one, and one that reads `this`, stay
  refused (`function expression`; `this` is J105-FM3's). A function expression assigned to
  `F.prototype.m` (or `F.prototype[k]`) or to a property of a module function is refused at
  compile time (C06b, above); any other value assigned there keeps today's run-time stop.
- **Nested function declarations and functions made in a loop** (FM1 spec 8.1, 8.2). A plain
  function declaration at the top level of a function body (not in a block, a loop or a `switch`;
  not async, a generator, or one that names `this` or `arguments`) is the loose `def` of its own
  name, made before the body's first statement: callable before its line, recursing through its
  name, reading the enclosing bindings live (a `const` read before its line is Python's `NameError`,
  loud, where Node throws its TDZ `ReferenceError`). One in a block or a loop stays refused
  (`nested function declaration`). A callback a builtin method runs before it returns and does not
  keep (`xs.forEach((v) => { low = v })` in a loop; no compiled class declares a method of that
  name) may read and assign the iteration's own bindings and a `for (;;)` head's: it runs inside
  the iteration, where the binding and the function's Python local hold the same value. What a
  function made in it reads or assigns is bound as R2.9 says, by the callback (`gf4`). A function
  made in a loop that outlives its iteration keeps R2.9's refusals.
- **Callbacks that are not inline arrows** (FM1 spec 3.4). In a builtin's callback slot (`map`,
  `filter`, `forEach`, `reduce`, `sort`, `Array.from`'s mapFn, ...): a function expression (as
  above); a function value by name (a parameter, a local, a module binding that holds one) is
  handed over through `_js_callback`, which cuts it to the arguments it declares (`_js_loosen`) and
  stops loudly on a value that is not a function or is a class (V8's TypeError text for it is not
  modelled); `String`, `Number`, `Boolean`, `parseInt`, `parseFloat`, `isNaN` and `isFinite` by name, or read
  off `globalThis`, are their call rows, called with as many of the callback's arguments as the builtin takes
  (`['1', '2', '3'].map(parseInt)` is `1,NaN,NaN`); J105-FM4: any other builtin with a value row
  by name (`xs.map(encodeURIComponent)`) is its value object, and a member read
  (`options.sort`) is read, then checked as a name is. A literal that is no function is refused
  (`callback that is not an inline arrow function`) where no class or object of the compile has its own method of the name.
- **IIFEs and `(0, f)(...)`** (FM1 spec 3.5, 9.3). An arrow called where it is written, `(() => { ... })(args)`, is the `def` an arrow value is, called at once
  (J105-EV2; inside an expression-bodied callback it stays refused, as every arrow value is). `(function () { ... })(args)` is the
  function expression's loose `def` called at once (inside a function or a module initialiser).
  `(0, f)(args)` (literal leading operands, a name last) is `f(args)` through `_js_call_value`,
  so a value that is not a function throws V8's `TypeError: (0 , f) is not a function`. J105-FM3:
  `(0, o.m)(...)` (a member last) passes no `this`; `o[k](...)` with any key and `f()()` compile
  (`_js_call_key`, `_js_call_value`); `this.#m(...)` stays refused (`call of a computed callee`).
- **A member named like a method, read as a value** (J105-FM2b, FM1 spec 6.1). On a receiver
  the compiler does not prove is a string, an array, a Map, a number, a match array, a compiled
  class itself or an instance of a compiled class with that method (a parameter typed as an
  interface or a union, `any`, a cast, a call's answer), the read is `_js_get(o, "k")` /
  `_js_opt_get(o, "k")`, as any other member is: an own property (an event's `at`, a token's
  `end`, a record's `split`, a tag's `test` holding a function, called as `tag.test?.(v)`) is
  answered, and a method of a class instance or of a builtin prototype stops loudly at run time
  (`crabpot: reading the method 'k' as a value is outside the subset`), never a different answer.
  `typeof o.k` / `typeof o?.k` of such a member is `_js_typeof_get` / `_js_typeof_opt_get`:
  `function` for a class's or builtin prototype's method (or one a plain object inherits) without
  reading it, else the type of the property. On `this` (J105-FM3) and on a proven receiver above
  it stays refused (`method .k read as a value`). A function value (an arrow or a function
  expression) made among an optional call's arguments (`tag.resolve?.(v, (msg) => ...)`) is a
  `def` made before the statement, as anywhere else.
- **`name` and `length` of a function value** (J105-FM2b, FM1 spec 2.2, 5.1, 5.2). The sidecar
  entry of each function the compiler writes (DR20's `<module>.crabpot-src.json`) also carries
  its JS face: `"name"`, by ECMAScript's NamedEvaluation from the syntax (its own name; `default`
  for `export default function () {}`; the binding of a `const` / `let` / `var`, of an assignment
  `x = ...` / `x ||= ...` / `x &&= ...` / `x ??= ...`, of a parameter or destructuring default; the
  key of an object-literal property or method or of a class field, `#p` for a private one; `''` as
  an array element, an argument, a returned value, a conditional's or a logical operand, ...; any
  other place names nothing and writes no `name`), and `"length"`, the parameters before the first
  default (a destructured one counts, TypeScript's `x?` counts, the rest parameter does not). An
  entry whose source text is not certain is written for its face alone (`"text": null`:
  `String(f)` stays refused). `f.name` / `f.length` of a function value the compiler does not
  prove reads it (`_js_function_face`); a callable without a face (a class, a helper, a bound
  method, a builtin) keeps the loud stop `reading 'name' of a function`. No `.py` line changes.
- **`Boolean` and a member's value as a callback** (J105-FM2b row 5, FM1 spec 3.4, 6.1):
  `xs.filter(Boolean)` / `xs.every(Boolean)` and `Boolean(x)` take the `global.Boolean` dictionary
  row (`_js_boolean`, ToBoolean; proof `dictionary/proofs/global.Boolean.jsonl`). A member read
  in a callback slot (`keys.sort(options.sort)`, `.sort(ctx.sortMapEntries)`,
  `xs.map(tools.pick)`) is the property's value, read where JS reads it, handed over as a function
  value by name is (`_js_callback_member`, cut to the arguments it declares); a function value of
  the subset reads no `this`, and a method of a proven receiver stays refused by the read.
  `undefined` in a `sort` / `toSorted` slot is the default order; any other value that is not a
  function is a loud stop (V8's text for it is not modelled). Not on `this` (FM3).
- **A call through a string-literal key** (J105-FM2b, FM1 spec 6.1): `o['delete'](k)` is
  `o.delete(k)`, `_js_call_key(o, "delete", "o.delete", 1)(k)`: a compiled class instance's method,
  a Map's / Set's / WeakMap's / WeakSet's builtin, else the property holding a function
  (`_js_call_member`), read before the arguments run; V8's `o.delete is not a function`
  otherwise. Not on `this` (FM3) nor `arguments`. **V8's callee text** (spec 9.3): a callee in an
  optional chain prints its `?.` as written (`memo?.attach is not a function`), and a member key
  prints as a callee (`contributors[def.check]`, `a[b['c']]` as `a[b.c]`); a key holding a call
  stays refused.
- **A builtin method name called with more arguments than any of its rows takes** (J105-G1A row 2,
  J105-G1X / G1R m1), on a receiver nothing proves (a name not annotated, or `any` / `unknown`, not
  proven a string, number, boolean, array, Map, match or BigInt): `picomatch.test(s, re)` is the
  property's value called with JS's arity rule; `_js_member_extra(o, "slice", "o.slice", 3, 2)(a, b, c)`
  runs the row's helper (`_js_m_slice`) with the first arguments the builtin reads when the receiver is a
  string, array, number, regular expression, Map or Set at run time (every argument evaluated first, in
  order; JS ignores the rest), and `_js_call_member` on anything else. A callback method (`forEach(fn,
  t, extra)`) keeps the property call, a loud stop on a builtin; a proven receiver keeps the compile-time
  refusal `argument count for .m`.
- **A hoisted function declaration used before a binding it reads** (J105-FM2b, FM1 spec 8.1,
  probe p48): a nested function declaration named by a statement of its body before a `const` /
  `let` / `class` of that body it reads is refused where it is first named
  (`function declaration used before a binding it reads is initialized (k)`, C09). JS reads the
  binding in its temporal dead zone if the call runs then (a catchable `ReferenceError`); Python
  would read an unbound free variable (a `NameError` no `catch` sees). A read is a use of
  the binding itself: an object key, a member name, or a parameter, local, loop or `catch` binding of the same
  spelling is none (J105-GY3). The reads count wherever they stand in the function, run or not: a refusal, never
  a different answer.
- **`arguments`** (J105-FM2b, FM1 spec 5.5, strict: a module is). A function (a declaration, a
  nested declaration or a function expression) whose every `arguments` is its own (its text
  holds no other `function`, no `class`, no `super`; J105-FM3: `this` is allowed) takes its arguments as
  `def f(*_js_args)` and binds its parameters from the tuple (a missing one `undefined`); a module
  function of that kind has one untyped body, a direct call passes exactly what JS passes, and a
  callback slot passes it every argument. Five forms read it: `arguments.length`
  (`len(_js_args)`), `arguments[i]` (`_js_arguments_at`: an index in range, `undefined` for any
  other number, a loud stop for a non-index key), `...arguments` in a call or an array literal,
  `Array.from(arguments)` and `Array.prototype.slice.call(arguments, ...)` (a new list); J105-FM3:
  `f.apply(t, arguments)` (a new list too). An arrow
  inside reads the same. Assigning a parameter does not change `arguments[i]` (strict).
  J105-G1X (G1R B2): in sloppy code (a CommonJS module without `'use strict'`, outside a class) a
  function with simple parameters (no default, pattern or rest) has a mapped arguments object:
  while `i < arguments.length`, `arguments[i]` is parameter `i`. When the function may assign a
  parameter (`fn_arguments::writes_any`: `p = `, a compound or logical assignment, `++` / `--`, a
  `for (p in / of` head, a destructuring assignment), the five forms read the parameters' current
  values (`arguments[0]` is `(p if len(_js_args) > 0 else _JS_UNDEFINED)`, any other read the
  sequence `(*(p0, p1,)[:len(_js_args)], *_js_args[2:])`); a function that assigns none keeps the
  `*_js_args` reads. Refused (LOUD, C06): the arguments object read as a value in such a function
  (`the arguments object of a sloppy function that assigns a parameter (mapped arguments)`: it is
  made when the call starts and would not follow a later write); a write through `arguments[i]`
  stays the run-time stop `changing the arguments object is outside the subset`. Fixtures
  `g1b/g1x_*`.
  `arguments.callee` throws V8's TypeError (`'caller', 'callee', and 'arguments' properties may
  not be accessed on strict mode functions or the arguments objects for calls to them`). J105-PM1
  / J105-PM2: every other read is the arguments object (*The prototype model* below); a read
  where the function does not own it stays refused `arguments read as a value` (C06).
- **`new.target` in a function** (FM1 spec 5.6; J105-PM2, J105-PMX PMR B1: *The prototype
  model* below): the keyword-only `_js_new_target` that only `new` passes. In a class (an arrow in
  a constructor reads the constructor's) only `new.target.name` in a constructor compiles, as before.
- **`this` in a function** (J105-FM3, FM1 spec 3). A non-arrow function (a declaration, a nested
  one, a function expression, an object literal's method) whose text names `this` (outside string
  and template text) takes it as the keyword-only parameter `_js_this=_JS_UNDEFINED` and is
  registered (`_js_this_fn`, by code object); a module function of that kind has one untyped body.
  The call passes it: `o.m()`, `o[k]()`, `o.m?.()` and `o?.[k]?.()` (`_js_call_member`,
  `_js_call_key`, `_js_opt_ref`) the object. J105-FMX (B1): every call of a value (`o.f(x)`,
  `o[k](x)`, `_js_call_value`, a class method `_js_invoke`, a bound or `.call`ed this-taking
  function) is made as JS makes it, whatever the function declares: `undefined` for a parameter
  not passed, an argument not declared dropped (one length test when they agree; a member call
  passes its argument count, `-1` for a spread); a plain call, `(0, o.m)()` and a detached method
  `undefined` (strict); an arrow reads the enclosing function's. A primitive `this` stays one
  (`typeof this` of `f.call(5)` is `number`); a read or write through a nullish one throws V8's
  TypeError. Module top level: `undefined` in an ES module; in a strict CommonJS module the
  `exports` object, unless the module reassigns `exports` or `module.exports` (refused `this
  outside a class`). Still refused there: `this` in a static method or static field, `this` in
  a class body outside an instance member; since J105-OC1 a static field may hold an arrow or function (`this` in an arrow is the class) and a static field's initializer may read `this`.
- **Class fields and callbacks** (J105-OC1, J105-OC3, J105-OC6): a static or instance field may hold an arrow or function, and a field initializer may bind a local name the constructor has too. An instance's arrow field is called through a binding (`const k = new K(); k.f()`) or in one expression (`new K().f()`, J105-OC6). A concise callback may assign (`(r) => (x = r)`, `(x) => (t += x)`, member and index targets; refused: an assignment to a `const`, a default parameter in a callback). A block-bodied callback may stand in an initializer or in another callback. `globalThis.String`, `Number`, `Boolean`, `parseInt`, `parseFloat`, `isNaN` and `isFinite` work as callbacks. A class's or a plain object's own method named like an array callback method takes any value; an array still needs a function (loud).
- **`f.call`, `f.apply`, `f.bind`** (J105-FM3, FM1 spec 5.4): `_js_fn_call`, `_js_fn_apply`,
  `_js_fn_bind`. `apply` takes `null`/`undefined` (no arguments), an array, an array-like
  object (`length` and index keys, past 2**24 a loud stop) or `arguments`; a primitive throws V8's
  `CreateListFromArrayLike called on non-object`. `bind` makes a `_JsBound` (partials, `name`
  `bound f`, `length` max(0, length - partials), source text `function () { [native code] }`, a
  bound function bound again keeps the first `this`; J105-G1X from J105-G1C: it holds own properties as a
  compiled function does, so `w.listener = f`, `'x' in w`, keys, for-in, `Object.assign`, `delete` answer Node's;
  its `prototype` stops loudly); `new` of one, and binding or calling a class
  without `new`, are refused or stop loudly. `.call` of a value that is not a function throws V8's
  `<text> is not a function`; an object's own `call` / `bind` method, and a class's, is called as
  a method. A callback method's `thisArg` (`every filter find findIndex findLast findLastIndex
  flatMap forEach map some`) is the callback's `this`.
- **`Object.prototype.toString`** (J105-FM3, FM1 spec 7.3): `.call(v)` is `_js_object_tag(v)`
  (`[object Undefined]`, `Null`, `Number`, `String`, `Boolean`, `Array`, `Object`, `Date`,
  `RegExp`, `Map`, `Set`, `Function`, `Error`, `BigInt`, `Symbol`; a compiled class instance
  `Object`, an Error subclass's `Error`); any other value stops loudly. Read as a value it is a
  function of its `this` (`name` `toString`, `length` 0).
- **A compiled class's method read as a value** (J105-FM3, FM1 spec 3.6, 6.3): on a receiver
  proven an instance of compiled classes each of which has the method as a sync, non-kept method,
  `k.m` is one `_JsMethodValue` per class and name (`m === new K().m`). Called with an instance
  of its class as `this` it runs; with a nullish `this`, where every candidate's first step reads
  `this.<p>`, it throws V8's `Cannot read properties of undefined (reading '<p>')`; a method
  that names no `this` runs with any `this`; any other call stops loudly. A static method read as
  a value (`C.s`) is such a value that ignores `this`; a class's `name` is its JS name (`length`
  stays loud).
  J105-OC5: on a receiver the compiler does not know, and in a pattern (`const { send } = m`), the
  run time makes the same value (`_js_object_get`, `_js_cls_method`). Called with a nullish
  `this` a method runs with it: `this.x` throws V8's `Cannot read properties of undefined (reading
  'x')` (or `Cannot set ... (setting 'x')`), which a `catch` inside the method sees too
  (`_js_cls_this_error`). One that names `this.constructor`, `super` or a private name stops loudly
  on such a call.
  J105-OC6: `this.m` in the class is that value too, read of the instance (`_js_object_get(self,
  "m")`: a subclass's own `m`, or what was assigned), so `this.m.bind(this)` and `xs.map(this.m,
  this)` answer as in Node; `this.f`, `f` a field that holds a function, is a callback as any
  member is. An async or a private method, and `length` of the value, stay refused or loud;
  `(...a) => this.m(...a)` is what to write instead.
- **`await` of a thenable** (J105-FM3, CMR M2). In erased code, `await v` where `v` may be an
  object (not proven a primitive or an array, and not a call of a compiled async function), and
  an erased async function's `return v`, adopt a thenable (`_js_adopt`): a plain object's or a
  compiled instance's (own field, declared method) `then` is called with `resolve` and `reject`
  (`this` the thenable), the first settles, a value resolved is adopted again, one rejected (or a
  throw from `then`) is thrown. A `then` that settles neither before it returns stops loudly
  (Node would wait for it). In a kept function an awaited thenable stops loudly (Node's extra
  turns beside concurrent work are not modelled).
- **Integer literal keys.** `{ 0: v, 1: w }`: the key is its decimal digits, as ToPropertyKey
  makes it (an index key: reflective reads answer it first, J105-MA3).

## Refusal classes left (for 1.0.0)

The classes are the ones `scripts/corpus/classify.py` gives each refusal line. The examples are what the frozen corpus
packages still hit, and what a one-line probe is refused for. No line may be in class "other" (C14); the gate's G3 row
counts them: 0 as-is, 0 with the rename device.

| Class | Still refused (examples) | Reason |
|---|---|---|
| C00 syntax error | a source that does not parse | not JavaScript or TypeScript |
| C01 CommonJS | `require(expr)` in a CommonJS module, a `require` inside a function, `with` and other sloppy-only syntax | the module set must be known at compile time; `with` makes names unknown until run time |
| C02 ESM forms | `import(expr)`; an import with no compiled module and no adapter | the module or name cannot be resolved at compile time |
| C03 module state | a module-level read before its declaration whose Python name is a builtin (`map`) | Python would find its builtin where Node throws a `ReferenceError` |
| C04 other class syntax | an `enum`; a `namespace` that holds code | a TypeScript-only construct that emits code is not lowered |
| C06 / C06b function objects and prototypes | `extends` of a built-in other than `Error` (`extends Array`); a few function expression and `instanceof` forms the compiler cannot place | a built-in's exotic instances are not modelled |
| C07 operators | a hole in an array literal beside a spread element (`[...xs, , 2]`) | that literal is not built as a holey array |
| C07 operators | a tagged template (`String.raw`) | the array of strings a tag gets is not modelled |
| C08 functions as values | a call of a computed callee (`(a || b)[k]()`) | the callee and its `this` are not known at the site |
| C09 block scoping | the name collisions and redeclarations listed under *C14 lines given a class* | Python has one local per name per function |
| C10 control flow | a `yield` read as a value; a `yield`, a `return` or a jump out in the `finally` of a `try` that yields | the generator is a Python iterator: `next(v)` has no place in it, and Python cannot go on in a generator it is closing |
| C11 async | the package-mode forms listed under *Async functions* | Node's order cannot be kept there |
| C12a binary data | typed arrays the dictionary does not model, read as values (`Float32Array`, `Int8Array`, ...) | no row yet |
| C12b reflection | `Object`, `Function`, `Proxy`, `WeakMap`, `WeakRef`, `WeakSet` read as values in some positions | the built-in has no value form in that position |
| C12c other built-ins | `Math.f16round`, `Math.sumPrecise`, `Intl`, `BigInt64Array`, `SharedArrayBuffer`; `Array`, `String`, `Math`, `JSON` and others read as values in some positions | no row yet |
| C13 cascade | `Atomics`, `FinalizationRegistry`, `Float16Array`, `HTMLElement`, `window` | a name no row or import binds |
| C15 nesting | 100 `if` inside one another, 201 nested calls | CPython does not load such a file (*How deep a program may nest*) |

Some cases are accepted at compile time and stop loudly at run time (`TypeError: crabpot: ... is outside the subset`):
see *Refusals, as emitted*, *The prototype model* and *J105-SY2: class heritage* below. The *Refused* list after this
section does not repeat this table.

## Refused (not exhaustive: anything unlisted above is refused)

A generator method in an object literal (`*g() {}`; a class's is accepted), a `yield` used as a value (J89-4a and GY1 lower the rest), the async
forms *Async functions* refuses (J103-C1 lowers the rest),
a jump to a label no enclosing statement carries (J105-CF1 lowers labelled statements, `break label` and `continue label`), any builtin or method not in the tables
above (`Math.f16round`,
`Uint16Array.from`, ...; J105-VR1 lowers `Math.pow` (see below) and `s.trimEnd()`), `var` other than as *Statements* lists it (J105-MS1), an arrow inside a loop that assigns a loop-scoped binding or reads one R2.9 refuses, an
arrow inside a callback lambda (J88-2 accepts one anywhere else),
destructuring forms other than J105-SC1's in a declaration, a parameter or a for-of head, and J105-EX1's / J105-EXX's in an assignment pattern (the *Expressions* table's destructuring row; J105-SC1: array rest `[a, ...r]` in a declaration or parameter, a new array of what the iteration has left; defaults and nested patterns in array and object patterns, an array pattern with one stepped element by element as V8 does, `_JsPatternIter`, with IteratorClose on a throw; a string key no identifier spells, `{ "~standard": _, ...r }`; J105-SCX (SCR m1, m6): an array rest that is a pattern (`[a, ...[b, c]]`, the rest array destructured), a pattern that binds nothing (`[]`, `[, ,]`: the value is opened and stepped as V8 does), a computed key (`{ [k]: v, ...r }`: the key evaluated once, in order, `_js_property_key`; the rest leaves it out), a digit-led string key (`{ '10': a }`), a for-of declaration head with a default, a nested pattern or a rest (each item stepped; V8's `.for is not iterable`), an array pattern's literal or object-literal initializer named as V8 names it, and a hole beside a source binding spelled `_` (it is `_js_hole`, a callback's extras `*_js_extra`); still refused: a computed key in a module with async members, a default naming a binding its declaration binds at or after it, a run-time refusal for a non-iterable given to an array pattern nested in an object pattern, which V8 words with the enclosing pattern's source; ADLC B3, #27: *ADLC B3* section above accepts object rest in a declaration, destructuring and rest parameters, computed keys of a primitive value and the optional call), `delete`, `++`/`--` of anything but
a local name, a property or an element, or used as a value other than as the Expressions table allows (ADLC B3, #27; J105-OP2), typed arrays other than `Uint8Array` / `Uint32Array` (`Float64Array`; J105-VR3 adds those two, `ArrayBuffer` and an integer `DataView`), (J105-OP2 accepts every compound operator on every member target; J105-EX1 adds `this[k]`, `_js_update_at(self, k, ..)` / `_js_put(self, k, ..)`, fixture `ex1/m07`, and a `Float64Array` element: `_js_ta_update`, `_js_ta_get` / `_js_ta_put`, `_js_ta_set` as a value, fixtures `ex1/t01`, `t02`), assignment inside an expression other than
the Expressions table's (J105-OP2), a name under TS's `!` as an assignment target (`x! = v`), assignment to a `const` binding by any form, a closure's included (ADLC B3, #27: JS throws a `TypeError`; the refusal names the binding; J105-CP1: a `let` of the same name in another block is not that binding and is assigned), a closure over a block-scoped binding whose name is declared again in the function other than the block `const`s J105-CP1 binds as defaults, assignment to a module-level name other than a module `let` or `var` from a module
function or a closure (J89-2, J105-MS1), the comma operator outside the forms the *ADLC B3* section lists, a C-style
`for` whose init is not a `let` or `var` declaration or an expression (J105-MS1) or whose update is not an assignment (J87-3; J89-4a
lowers a `continue`), a `for-in` whose head is a member or a pattern (J105-CF1 lowers the rest), a write of a non-number to a regex's `lastIndex` (ADLC DR, #48: a number is stored, as Node does),
computed or integer-like object keys, tagged
templates, non-finite number literals, a regex literal with the flag `v`, with a `\p{...}` / `\P{...}` under `u` that names what Node does not know, or nested deeper than 256 groups, a regex literal Node rejects (a compile-time syntax error), `new RegExp` with a spread or more than two arguments, `RegExp(...)` called without `new`, and the run-time refusals listed under *Refusals, as emitted* in *Dynamic RegExp* below (J103-U6's `i`-only-on-ASCII, B3's `\B`, named groups, backreferences, lookbehind, empty-repeat and repeated-capture refusals for literals, and the `new RegExp`-template-only rule are lifted: those regexes run on the engine). The J86 `{n}` template keeps the whitelist grammar's compile-time refusals (`translate_regex`: its reason is in the line), and a repeat count above 65535 or a nesting deeper than 64 groups there,
the class members listed
under Classes, `enum`, `namespace`, imports that resolve to no compiled module and no adapter,
renamed re-exports other than those the *ADLC B3* section lists (R2.23), (J103-U6 lowers a renamed import, `import { a as b }`, to
`from .m import a as b`, `b` in Python spelling, a class keeping its own), a block binding that shadows an enclosing one in module-level code (J105-SC1 lowers every other; J105-SCX, SCR M3: one directly in a `switch` body too), decorators in every position (ADLC B3, #27: on the class, a method, accessor or field, a parameter and a rest parameter), a local that
shadows a module-level name in module-level code (J105-SC1 lowers every other, J105-SCX one directly in a `switch` body too; J105-MAX: a namespace import's name included), a block declaration of `x` lowered outside its block (J105-MA2: a fail-safe that no
compiled program is known to reach; a block twin with its own Python local is lowered only with that local in force, so two bindings never share one local), and any global identifier other than `undefined`, `Infinity`,
`NaN` and the builtins in the tables above.

**Arrays behind a `Proxy`** (J105-SZ2, J105-GF8). Array methods work on a `Proxy` over an array; `flat`, `flatMap`, `toSorted`, `toReversed`, `toSpliced` and `with` read it through its traps. `indexOf` and `slice` read as values work. Still loud: `const m = p.map; m.call(p, f)`, `copyWithin`, `lastIndexOf`, `toString`, a hole, `unshift` of 2 or more items, a `deleteProperty` trap that forwards the delete, `Object.assign([], p)`, `fn.apply(null, p)`, `toSorted(compare)` on the proxy.

**Loop and nested-function names** (J105-GF5, J105-GF7). A closure sees its own iteration's binding also where an earlier part of the same statement writes it, and a nested function's parameters and locals do not take an enclosing binding's Python name. Refused: a `do ... while` test that holds a block-bodied callback; a `switch` whose clause declares such a name. Loud: `.then` read as a value.

**Functions and generators as values** (J105-EV3). A generator declaration read as a value is a function (`const h = g; h(1) instanceof h` is `true` for a module's generator; other generator functions stop loudly). Spread and rest see a function's symbol keys. Loud: a well-known symbol stored on a function, `Reflect.ownKeys` and `Object.getOwnPropertyDescriptors` of a function, symbols of a class.

**A method read as a value (J86-R finding 3).** A member whose target is callable may only be
the callee of a direct call: `const f = a.get`, `a.get === a.get`, `[xs.push]`, `g(s.trim)`,
`xs['map']` were refused until J105-OC5 (`this.m` until J105-OC6). They compile now: an object's or an instance's own function is read, and a built-in's own method read this way (`new Map().get`, or `a.get` where `a` turns out to have no property of its own) may stop loudly at run time; `a.get(k)` and `this.m()` are plain calls. In JS such a read is a
function (`this` lost on a later call, the same function on every read); in Python it was a fresh
bound method or `undefined`. On any receiver but `this` the NAME decides: a method of String,
Array, Map, Set, RegExp, Number, Function or `Object.prototype` (`JS_METHOD_NAMES` in
`src/lower.rs`, the whole prototype, not only the methods the call table lowers), or a method any
compiled or adapter class declares; on `this` the class's own method list decides exactly.

J87 (#316): **a data field named like a method is read as data where the receiver's declared type
says so.** When the receiver is a binding (a `const`/`let`, a parameter, a module `const`) whose
annotation is an object type literal, an interface or a type alias of either, declared in the
module, and that type declares the member as a property signature whose type is data (a
primitive, a literal, an array or tuple, an object type with no call signature, a `Record`/`Map`/
`Set`, or a union of those, never a function type), the read is `_js_get(o, "get")`. So
`const o: { get: number } = { get: 5 }; o.get` is `5` and `function f(x: Opts) { return x.map }`
with `interface Opts { map: string }` reads the field (`tests/types.rs`, pinned to Node). The
annotation only lifts the compile-time refusal: `_js_get` still raises at run time for a name that
is a method of the value's actual JS type (an array, a string, a `Map`, an instance), so a value
that is not what its annotation says (`any`, an adapter, `JSON.parse`) cannot read a method as
data. J105-FM2b: an untyped or `any` receiver, a method signature, a function-typed field and a
read through `as` read through `_js_get` too (*Functions as values*); only a receiver proven a
builtin value, a compiled class or an instance of one with the method stays refused. A computed key the compiler cannot see
is checked at run time (below).
J89-5: the annotating type may also be IMPORTED from a compiled module of the same call (`import {
type Pool } from './store.js'`, `import type { ... }`): it declares there what it declares in the
module that declares it. An annotated ARROW parameter (`(o: Omission) => o.count`) declares its
fields as a function parameter does (`tests/g3_store.rs`, `j89_5_*`, pinned to Node).
J89-5a: a method name that only a class NO EXPORT NAMES declares (queries.ts's `CountsView`) is a
method name in its own module only, as an `ImportedClass` adapter's is in a module that imports
it: there its calls dispatch (`_js_dispatch`) and a read of it as a value is refused; in the other
modules of the call a builtin call of that name is the builtin's helper (`m.get(k)` is
`_js_m_get`), which refuses an instance of the class at run time (`crabpot: .get() on _CountsView is
outside the subset`), and a property read of it is `_js_get`, which `_js_object_get` refuses on an
instance. Such a class reaches another module only as a value a function returned, so the other
modules never answer differently from Node: they answer as Node does or refuse. An exported
class's method names still reach every module (`tests/g3_store.rs`,
`j89_5a_a_private_class_keeps_its_method_names_in_its_module`, pinned to Node).
J103-U5: **the name decides only where the receiver could be what the refusal protects against.**
Five refinements lift the compile-time refusal; each read they allow is `_js_get` (or J103-U3's
`dict` read), which still refuses at run time a method of the value's actual JS type, so a value
that is not what its declaration says is refused, never answered differently.
(1) `index` / `input` of a binding proven what `exec` answers (the `match` fact: `None` or a match
array) is data. (2) `o["k"]`, a string literal key, on a receiver declared a string-keyed record
(`Record<string, T>`, an object type of string index signatures only, an alias or interface of
one; with `| null` / `| undefined`) or proven a plain object (`dict`, J103-U3) is data, unless `k`
is a name a plain object inherits (`Object.prototype`'s) or a function's (`apply`, `bind`,
`call`); `this`, a cast and an undeclared receiver stay refused. (3) A member the receiver's
DECLARED type makes data is data: J87's annotations, plus a class type (its data fields: a field
whose annotation is data or names a class, or whose initializer is a literal; never one a method or
accessor of it shares), and the declared type of an unannotated `const` / `let` (its initializer:
`new C(...)`, a call of a module-level function of the call with a declared return type, `a ?? b`
/ `a || b` of two declared values, `e!`, another declared binding), of each element of
`const [a, b] = f()` (a declared tuple), and of a call used as the receiver (`stat(p).present`).
A function with no declared return type, a method call's answer and a cast declare nothing.
(4) The method names of a compiled module's EXPORTED classes are method names, for a property
read, only in that module and in the modules that import it, directly or through other modules
of the call (type-only imports and re-exports too): J89-5a's rule widened to exported classes, so
a module joining the call no longer refuses reads in modules that cannot import its classes
(`docseams.ts`' `XmlElement.first` in `tokenledger.ts`). An instance can still reach such a module
as a value handed to it; there `_js_object_get` refuses the read (`crabpot: reading the method
'first' as a value is outside the subset`). Calls keep the whole call's names (their dispatch).
(5) The async-member set (SUBSET.md, *Async functions*): a call `r.m()` whose receiver is DECLARED
one or more classes (as in (3)), each a compiled class or a class adapter row's class (read from
the row's TypeScript module), each NOMINAL (a `private` / `protected` / `#` member, so TypeScript
lets only its own and its subclasses' instances stand there), each declaring `m` as its own sync
method (not `async`, not annotated as answering a `Promise`), and no class of the call or of those
modules extending one of them (by name, directly or not; any class whose base is not a plain name
counts as extending every class) declaring `m` async, is a sync call. CX-8 is the property half.
Pinned by `tests/j103_u5.rs` (each row's accepted form against Node, its refused twins, and the
run-time refusal where an instance arrives).

Some operations are checked at run time instead, because only the value can tell: each raises
a `TypeError` naming the subset rather than answering differently from JS. A RegExp refusal listed under *Dynamic RegExp* below; a J86 `{n}` template's repeat count that is not an integer in
0..65535; reading an `Object.prototype` name (`constructor`, `toString`, ...) that a plain
object or instance does not own (JS answers with an inherited function); assigning
`__proto__`; `Object.freeze` of a Map, Set or function (ADLC B3, #27: a plain object, an array, a class instance and a primitive are accepted); `throw` of a value that is not an
Error; a method on a receiver of the wrong type (`crabpot: .<method>() on <type> is outside the
subset`); a computed key that names a method of the receiver's JS type (`xs[k]` with `k` equal
to `'push'`, a class method on an instance: `crabpot: reading the method '<k>' as a value is outside
the subset`).

### C14 lines given a class (J105-MA3)

Every refusal the generality research left in C14 "other" either compiles now (J105-MA1..MA3: an
ambient `declare const`, an `abstract` class, an integer-like key in an object literal, a member
named `_x`, names whose Python spellings fold, an exported `let` its module never assigns) or is
refused under a named class, with its reason. `scripts/corpus/classify.py` (`NAMED`, the gate's
default rules) holds the same classes and reasons; after job MA no line is C14, and the gate fails
on any C14 line.

| Refusal | Class | Reason |
|---|---|---|
| `C-style for loop: ...`, `try: ...` (a statement at module level) | C03 | a C-style for loop or a try statement at module level is module-level code writing module state (job MS); inside a function both compile. J105-MS1 compiles both at module level (`_js_top<n>`) |
| `new (<expr>): ...` (`new (A \|\| B)`, `new (a?.B ?? C)`, `new (x.constructor as T)`) | C06b | the class is a value chosen at run time, not a compiled class. J105-PM1 lowers it (`_js_ob_construct`, *The prototype model*): the row classifies an old line |
| `class: class extends <expr> {}` | C06b | a class expression that extends an expression. J105-PM2 lowers one with an empty body (`_js_ob_class_extends`); any other class expression keeps the refusal |
| `catch binding that shadows a binding` | C09 | one Python local per name per function (`DeclSite::resolve`, J105-CPR F5). J105-SC1 lowers it (*Statements*): no line remains, the row classifies an old line |
| `array destructuring rest that is a pattern`, `nested object pattern with no property`, `nested or defaulted destructuring` (J105-SC1; no corpus line) | C09 | a rest pattern form that is neither an array nor an object pattern (J105-SCX, SCR m1, lowers `[a, ...[b]]`); an array-element form left unmodelled. J105-GY2: `{ a: {} }` under a source whose text is unknown is a run-time refusal for `null` / `undefined` only; the row classifies an old line |
| `assignment to `x` in another clause of the switch that declares it` (J105-SCX, SCR M3; no corpus line) | C09 | a write from one `case` to a declaration made directly in another `case` of the same `switch`: the clause that declares it may not have run (TDZ). J105-SCX (SCR M4): a write before its shadowing declaration is no longer refused (Node's ReferenceError) |
| `assignment to a catch binding from a nested function` (J105-SCX, SCR m4; no corpus line) | C09 | a function made in a catch block assigns the catch binding: the local holding what was caught is not the function's to rebind |
| `enum: ...`, `declaration: namespace ...` (J105-G1K; no corpus line) | C04 | TypeScript-only declarations that emit code |
| `tagged template: ...` (J105-G1K; no corpus line) | C07 | a call with the array of the strings, the same one each time, which is not modelled |
| `yield: ...`, `yield, return or jump inside the finally of a try that yields: ...`, `yield* read inside an expression lowered as a lambda: ...` (J105-G1K, GY1; no corpus line) | C10 | a `yield` read as a value (`next(v)`), or a place where the Python generator cannot stop |
| `default that is not the last, separate switch case` | C10 | switch fall-through order (job CF). J105-CF1 lowers it (*Statements*): no line remains |
| `generator method` | C04 | an async generator method (`async *m()`): an async iterator (job AS); plain generator methods compile (J105-SY1) |
| `module-level let X imported from m, which that module assigns` | C03 | an import copies the binding once; a `let` its module assigns is a live binding (job MS). J105-MS1 reads it through the module object; the line remains only for a renamed re-export of one |
| `name collision under Python's NFKC (A and B both lower to N)` (J105-NK1; no corpus line) | C09 | two source names Python reads as one (it reads identifiers in NFKC: `ﬁx` and `fix`, `ｘ` and `x`) where neither may be respelled: exported names, which another module imports by their spelling, and class names |
| `var that redeclares a module-level name` (J105-MS1; no corpus line) | C09 | a module `var` of the name of a module function, class, `let` or `const`: a redeclared name, a SyntaxError in an ES module |
| `class name that shadows a Python builtin` (J105-NKX, NKR B2; no corpus line) | C09 | J105-LMF7 lowers it (*Names*: `len_`): no line remains, the row classifies an old line. It was: an exported or default class, or a class imported under another name (`import { Box as len }`), whose Python name, as Python reads it (NFKC), is a name of Python's `builtins` in 3.10 to 3.15 (`len`, `ｌｅｎ`, `sum`; `pyfmt::is_py_builtin`, the list J105-MSX's dead-zone refusal reads): the class keeps its spelling, so it would shadow the builtin in its module, where the generated code calls `len(...)` (fixtures `nkx/r16`, `r39`, `r40`, `x06`-`x08`). A private class is `_len` and compiles |
| `var of a name a parameter or a block declaration binds` (J105-MS1; no corpus line) | C09 | a function `var` of a parameter's name or of a name a block declaration binds: one Python local per name per function, the two bindings would be one |
| `class name that is a Python keyword` (J105-FX1 row 8; no corpus line) | C09 | J105-LMF7 lowers it (*Names*: `None_`): no line remains, the row classifies an old line. It was: a class whose Python name, as Python reads it (NFKC), is a Python keyword (`lambda`, `None`): a class keeps its spelling, so it cannot take the trailing `_` a function or binding gets. It classified as C14 until J105-FX1 |
| `assignment to a function's prototype (prototype model)` (J105-FM2) | C06b | a function expression assigned to `F.prototype.m` (events' `EventEmitter.prototype.emit = function ...`). J105-PM1 lowers it (*The prototype model*): no line remains; `classify.py` keeps the row for old lines |
| `property assignment on a function (expando)` (J105-FM2) | C06b | a function expression assigned to a property of a name proven a function (`EventEmitter.init = function () ...`). J105-PM1 lowers it (a function's property table): no line remains; `classify.py` keeps the row for old lines |
| `global arguments`, `arguments read as a value` (J105-FM2) | C06 | `arguments` outside a function, or read as anything but the strict forms FM2 compiles; `global arguments` classified as C13 until J105-FM2 |
| `expression: new.target` (J105-FM2) | C06 | `new.target` where FM2 does not compile it; it classified as C14 until J105-FM2 |
| `property key: <n>` (a numeric-literal key in an object literal: `{ 8: 'b' }`; J105-MOX, MOR B1: the qs dependency closure of J105-MO1 unmasks 5, object-inspect `lowbyte`) | C06 | its key is the number's ToString and an integer key reads back in index order: the object-literal model, lifted by job FM3 |
| `import of <name> from <spec> (<why> (Node: ERR_...))` (J105-MOX, MOR m2; no corpus line) | C02 | an import of a mapped package's specifier that Node's resolver throws for (a subpath its `exports` does not export, an invalid target, an invalid package config): refused with Node's reason and error code. A `require` of one reads `global require (<why> (Node: ERR_...))`, C01 |
| `sloppy-mode syntax (<what>)` (J105-MOX, owner ruling Q-MOR-1 (A); no corpus line) | C01 | a construct of a CommonJS module without `'use strict'` that strict mode rejects (a legacy octal number or escape, `with`, `delete` of a name, a repeated parameter, `eval` / `arguments` bound, a reserved name, a function-level `'use strict'`): refused where it stands, the rest of the module compiles in sloppy mode |
| `array hole` (J105-PMX; lodash-es `_createSet`'s `new Set([,-0])`, unmasked by the prototype model; J105-G1B narrows it) | C07 | an elision in an array literal beside a spread element (`[...xs, , 2]`). J105-G1B (row 3) lowers every other literal hole (`[, -0]`, `[a, , b]`, `[a, ,]`) to a hole of the runtime's holey array (`_js_ob_array_holes`, the slot `new Array(n)` makes, `_JsHoleyArray`): length, `in`, `Object.keys`, `Object.hasOwn`, JSON, `join`, for-of and spread answer as Node, and what tells a hole from `undefined` stops outside the subset while one is left |
| `Array.prototype.<m> read as a value` (J105-G1B row 1; no corpus line) | C06 | a method of `Array.prototype` other than slice, splice or push read as a value through `Array.prototype` or a module alias of it (`var arrayProto = Array.prototype`); `[].<m>` keeps the ordinary read |

## Supported behaviour that was once a limit (history)

Neither item below is a limit; they are recorded here because earlier versions of this document listed them under *Known limits*.

- J86 removed the J85 limit that strings were indexed and split by code point: every position is
  now a UTF-16 code unit (Strings above).
- ADLC B3 (#27), X6: iterating a `Map` or `Set` (`for...of` over it, or over its `keys()`, `values()`
  or `entries()`) walks the table live as V8 does (the `forEach` walk): an entry added during the
  loop is visited, one deleted before the loop reaches it is not, one deleted and added again is
  visited again at the end, and `clear()` ends the walk (what is added after it is visited). The
  loop's watcher is taken off the collection when the loop ends, by `break`, `return` or a throw.
  A spread, `Array.from` and a `new Map` / `new Set` of one are the entries at the moment they are
  taken (the walk is drained at once), except that an `Array.from` mapFn that adds to the
  collection is visited as V8 visits it. `s.entries()` of a Set yields `[item, item]`.

## Known limits (documented, not refused)

The following differences are accepted limitations for 1.0.0, not completed parity claims. They remain limitations until a separately specified change is validated; no delivery date is promised.

- J89-3: the general `.sort(compare)` (`_js_m_sort`) is CPython's `list.sort`, which orders an
  INCONSISTENT comparator (one a NaN makes so) differently from V8 (561 of 30,000 seeded sorts); the
  key sort above uses V8's own algorithm (`_js_m_sort`) for that case.
- J89-3: a Float64Array longer than 2^26 elements is refused at run time (Node allocates one of
  10^10 lazily; Python would build the list).
- J105-VR1: `Math.pow(x, y)` is the platform's `pow` after the cases JS and C answer differently (an exponent of 0, a NaN, `(+-1) ** +-Infinity`, a zero base to a negative power) and V8's two special
  cases (`x ** 2` is `x * x`, `x ** 0.5` is `sqrt(x)`). The platform's `pow` is not correctly rounded and V8's last bit may not be the same function of the input on another platform, which is why
  J89-2 refused it: the row was probed equal to Node on 471,000 base/exponent pairs on ONE platform (macOS, Node 26.13.0) and not on Linux or Windows.
- J105-GF2: a pattern with its own `Symbol.split` family made by another compile that shares the runtime, applied to a receiver proven a string, gives the string rule's answer (docs/compiler/dictionary.md 2.7).
- J105-OC8: an argument that calls a function by name which replaces the method being called (`o.send(change(o))`, where `change` writes `o.send`) calls the new one; Node calls the old one. A replacement written in the argument itself is read as Node reads it.
- J105-GF6: `this` in a callback of a sloppy script is `undefined`; Node gives `globalThis`.
- Error texts that differ: `o.toString is not a function` is worded `{(intermediate value)}.toString ...` where no text of the compile gives an object a `toString` that may be no function (J105-OC11): an object from outside, or from `JSON.parse` of a text not written there.
- `eval(...)` and `new Function(...)` throw the `EvalError` Node throws under `--disallow-code-generation-from-strings`, not what Node does by default.

### ADLC B3 (#27): where Node answers and this subset refuses

Each item below is a case the compiler or the runtime refuses although Node gives an answer (a refusal, never a different answer). They are limits of the subset, found while measuring the ex-workflow closure; the closure itself reaches none of them (`docs/adlc/b3-coverage.md`).

- **WeakMap / WeakSet read as ordinary objects.** J105-RF2: `String(wm)`, a template, `+ ""`, `Object.keys` and a property read (`.size`: `undefined`) answer as Node; a method read as a value (`const g = wm.get`) and an inherited `Object.prototype` name read off one raise a run-time `TypeError`, not catchable by `try` / `catch`.
- **`Date.parse` forms.** Run-time refusal where Node answers, among the ISO shapes: lower-case `z` or `t`, `Z` on a date-only string, more than 9 fraction digits, leading or trailing whitespace, a year of 5 or 2 digits (`10000-01-01`, `99-01-01`), a signed 4-digit year (`-0001-01-01`), `T` with an offset without a colon (`2026-12-21T10:00+0530`), and a non-string argument (Node coerces it). A date-time with no `Z` or offset is local time (`TZ=UTC`, or `TZ=America/New_York` for 1970..2037). J105-DT3 answers, beyond ISO, a fixed list of shapes proven against Node in both zones (`_date.py`, `_JS_DT_FORMS`): `YYYY/M/D`, `M/D/YYYY`, `YYYY-MM-DD HH:MM[:SS[.f]]` (with `Z`, `+HH:MM` or `+HHMM`), RFC 2822 and `Date.prototype.toString` / `toDateString` (`Mon, 21 Dec 2026 10:00:00 GMT`, `Mon Dec 21 2026 10:00:00 GMT-0500 (Eastern Standard Time)`), and `Dec 21 2026` / `Dec 21, 2026` / `December 21, 2026` / `21 Dec 2026`, each optionally with a time and a zone (a weekday is ignored, as V8 does; month names in any case; four-digit years 1000..9999; month 13, day 0 or 32, hour 25 are NaN). A string with no ASCII digit (`""`, `"hello"`, `"Dec"`) is NaN (V8 never reads one; probed on 337,000 strings). Every other string with a digit that is not ISO (two-digit years, `AM`/`PM`, a named zone such as `EST`, minute 60, `Dec 21st 2026`, `20261221`, whitespace around the string) is refused at run time where V8's legacy parser answers.
- **Date-only strings with a field out of range.** A date-only string such as `2026-13-01` is refused at run time where Node answers `NaN` (for some years Node answers a number through its legacy parser, and in a time-zone-dependent way). Date-time strings out of range answer `NaN`, as Node does.
- **`JSON.stringify` of a URL error (J105-NG2).** Refused, as for every error value (`crabpot: JSON.stringify of _JsURLError is outside the subset`).
- **URLSearchParams from an object whose iterator the subset does not model (J105-NG2X).** A function, or a value with a Python iterator that is not an array, Map, Set, generator, live iterator, typed array or URLSearchParams, is refused at run time (`new URLSearchParams of this value`, `a URLSearchParams pair of this kind`). J105-NG2X answers every other init as Node does (a Set of pairs, a pair that is a Map or a Set, a class instance as a record, a URL as an empty record; `params.set(name, undefined)` writes `"undefined"`, `params.set(name)` throws `ERR_MISSING_ARGS`; every URL host code point, J105-NG2X M2).
- **`localeCompare` and the default locale.** The compiled `localeCompare` is ICU's root collation restricted to ASCII. The parity reference is Node 26.13.0 with an `en-US` / root default locale (the host's `LANG=en_US.UTF-8`). Node answers by its process locale, so under `th` (which ignores punctuation), `cs` or `da` the ASCII order differs and the compiled program does not follow it. A non-ASCII operand is refused at run time; a locales or options argument is refused at compile time. This was an owner-visible ruling of B3-T21 and is unverified for any locale other than `en-US`.
- **`structuredClone` of a class instance.** Node clones an instance as a plain object (the prototype is dropped); the subset refuses it at run time (`crabpot: structuredClone of <name> is outside the subset`). This is the owner's ruling (refuse). A function (Node throws `DataCloneError`), a WeakMap / WeakSet and any other value are refused too.
- **`structuredClone` nesting deeper than 1000 levels.** Past 1000 levels (the root is level 1) the clone raises `crabpot: structuredClone nesting deeper than 1000 levels is outside the subset`. Node 26.13.0 answered 2000 levels of plain object / array nesting and threw `RangeError` at 5000 in the probe of B3-T22F1; its limit depends on the stack size.
- **The `__proto__` key.** Assigning `__proto__` (`o["__proto__"] = v`) is refused at run time, where Node answers.

## How deep a program may nest

| Construct | Refusal |
|---|---|
| more than 10,000 brackets inside one another, or a place behind more than 200,000 tokens of the statements and list items around it | `unsupported nesting deeper than 10000 brackets`, `... than 200000 tokens`: the file is not parsed |
| a program whose Python CPython 3.11 to 3.15 would not all load | `unsupported nesting deeper than Python loads (<limit>)` |

The limits of CPython, on the Python that is written: 99 levels of indentation (98 `if` inside one another at module
level, fewer in a function), 20 loops or `try` statements inside one another in one function, 200 brackets, an
expression of 2,950 levels (`a + b + ...`, `? :` chains, `else if`), and its parser's own room, which nested calls that
take arrows reach near 190. Blocks, parentheses, types, patterns and constant templates write no nested Python, so only
the first row binds them. The place named is where the source is deepest.

## The prototype model (J105-PM1, J105-PM2, J105-PMX; `docs/compiler/object-model.md` 5-6)

Pinned against Node 26.13.0 by `tests/pm1_prototype.rs`, `tests/pm2_constructors.rs` and
`tests/pmx_review.rs` (fixtures `tests/fixtures/pm1/`, `pm2/`, `pmx/`). The code is the `_object`
submodule's (`_js_ob_*`); the core keeps one-line hooks.

| JS | Python | Notes |
|---|---|---|
| `function F(...) { this.k = ...; }`, `new F(...)`, `new x.constructor(...)`, `new (A \|\| B)(...)`, `new C(...)` of a constructor value (a parameter, a record's member, a bound function) | `_js_ob_ctor_fn(F)` after the declaration (one that reads `this` or `new.target`, or that the module names in `new F` / `F.prototype`); `_js_ob_construct(callee, "<V8's callee text>", ...)` | a fresh object whose prototype is `F.prototype` (`Object.prototype` when that is not an object) is `this`; the answer is it unless `F` returns an object. A compiled class is called; a bound function constructs its target with its partial arguments first; a value that is not a function is V8's `X is not a constructor`; an arrow, a method, an async or generator function (its source says so) is V8's TypeError too. A function the compiler cannot place stops loudly |
| `F.prototype`, `F.prototype.m = function () {...}`, `F.prototype = {...}`, `Object.defineProperty(F.prototype, ...)` | the function's property table (`_JS_FN_PROPS`; `_js_ob_fn_get` / `_js_ob_fn_put`) | one lazy object per constructor: a non-enumerable `constructor`; `prototype` itself writable, non-enumerable, non-configurable. Instances made later read the current `prototype` |
| an object made by `new F` or `Object.create(p)`: `o.k`, `o.k = v`, `k in o`, `for (k in o)`, `String(o)`, `o.constructor`, `JSON.stringify(o)` | `_js_get` / `_js_put` / `_js_in` / `_js_for_in` route a `_JsObj` whose prototype is not `Object.prototype` to `_js_ob_chain_get`, `_js_ob_put`, `_js_ob_chain_has`, `_js_ob_for_in` | [[Get]] walks the chain (a getter runs with the receiver); [[Set]] runs an inherited setter, throws V8's TypeError for an inherited read-only property (a frozen plain prototype's too, PMR B4) and adds an own property otherwise; for-in lists own keys, then each level's (shadowed and non-enumerable ones skipped); an inherited `toJSON` is called (PMR B5); V8's TypeError texts name the object by its chain's `constructor` (`#<F>`, PMR B6). A builtin method row called on such an object (`this.set(k, v)`) calls the method found along its chain (`_js_chain_method`) |
| `x instanceof F`, `x instanceof K` (a compiled class) | `_js_ob_instance_of(x, F)`; `_js_instanceof(x, K)` | an own `Symbol.hasInstance` decides first (its answer ToBoolean'd); then the chain is walked for `F.prototype`; a compiled class is `isinstance`, then, for an object with a prototype of its own, a walk for `K.prototype` (PMR B3). V8's TypeErrors for a right side that is not an object, not callable, or whose `prototype` is not an object |
| `Object.create(p, props?)`, `Object.setPrototypeOf(o, p)`, `Object.getPrototypeOf(x)`, `o.__proto__`, `o.__proto__ = p` on such an object | rows `object.create` (`_js_ob_create`), `object.setPrototypeOf` (`_js_ob_set_prototype_of`), `object.getPrototypeOf` | `null` makes a null-prototype object; a compiled class's prototype makes an instance with no constructor run; a primitive is V8's TypeError; a cycle is V8's `Cyclic __proto__ value`. `Object.getPrototypeOf` of a class instance is the class's prototype object (`K.prototype`, o71); of a class that extends another, that class; of a root class `Function.prototype` (SY2R B3) |
| `K.prototype` of a compiled class (read) | `_js_ob_class_proto(K)` | one object per class: a non-enumerable `constructor`, then the methods and accessors `K` declares; its prototype is the base class's prototype object (`null` for `extends null`). Changing it stops loudly (PMR B2: the class's instances read the Python class), but for `Object.defineProperty(K.prototype, "k", { get, set })` (J105-EV3): a new accessor, not enumerable, on a class nothing extends yet is made one of the Python class, and an own property shadows it. A field of that name, in `K` or in a class that extends it later, stops loudly |
| `f.k = v`, `f.k`, `delete f.k`, `'k' in f`, `Object.keys(f)`, `Object.defineProperty(f, 'name' \| 'length' \| k, ...)` of a function | the function's property table | expandos as on an object; `name` and `length` read-only with V8's text unless redefined |
| `arguments` read as a value in a function that owns it | `_js_ob_arguments(_js_args)`, once per call | an unmapped, array-like object: index keys, a non-enumerable `length`, `@@iterator`, a `callee` that throws V8's strict-mode TypeError, `[object Arguments]`; FM2b's five forms keep their fast paths |
| `new.target` in a function | the keyword-only `_js_new_target` (`_js_ob_new_target_fn(F)`) | the constructor only for the call `new` made; `undefined` for a plain call, `Parent.call(this)` in another constructor, a method called from one (PMR B1); an arrow reads the enclosing function's |
| a static method that reads `this` (not `super`): `this.k`, `new this(...)` | `@_JsObStaticThis` and a keyword-only `_js_this` | `C.m()` passes `C`, `Sub.m()` passes `Sub`; a detached call passes `undefined` |
| `class [Name] extends <expr> {}` (an empty body) as a value | `_js_ob_class_extends(base, "Name")` | the heritage evaluated once; a compiled or Error class (anything else is V8's TypeError, or a loud stop for `null` or a function) |
| a source name holding `$` | `_jsx_<hex>` (J105-NGX) | as *Names* says; PM2's own spelling gave way to NGX's in the merge |

Loud stops (`TypeError: crabpot: ... is outside the subset`) the model adds, each where Node
answers something the model cannot carry:

- `changing the arguments object` (a write, delete or definition: each read may be a fresh object);
- `changing K.prototype (the prototype object of a compiled class)` (PMR B2);
- `new X of a function not known as a constructor`, `instanceof a function not known as a constructor`;
- `new of a value that is not a constructor, with a callee V8 words differently`;
- `a Symbol.hasInstance that is not a function`, `a @@toPrimitive that is not a function`;
- `a class that extends null or a function`;
- `a prototype chain through <kind>`, `a prototype chain this long`, `for-in along a chain through <kind>`;
- `an object whose prototype is <kind>`, `a module namespace as a prototype`, `changing the prototype of this value`;
- `assigning 'prototype' of a function not known as a constructor`, `defining 'prototype' of a function not known as a constructor`, `assigning 'k' on a function (shadowing Function.prototype)`;
- `the own property names of a function (J105-PM1's property table)`, `a property of <type>`;
- `new of <class> as a value`, `instanceof <class> as a value`, `the constructor of a <type>`.

`scripts/corpus/classify.py` still names the compile-time refusals the model removed (FM2's
`assignment to a function's prototype (prototype model)` and `property assignment on a function
(expando)`, NGX's `object literal __proto__ (a prototype link)`, all C06b), so an older line keeps
its class.

## J105-SY2: class heritage

Pinned against Node 26.13.0 by `tests/sy2_heritage.rs` (fixtures `tests/fixtures/sy2/`).

| JS | Python | Notes |
|---|---|---|
| `class B extends A {}`, `A` a class compiled in this program (declared above, or imported) whose chain has no async method | `class _B(_A):` (a base imported in an import cycle: `class _B(_jsm_a.A):`, the cycle ordered as Node evaluates it, J105-MO1; an Error base too) | Python's MRO is JS's prototype chain: inherited methods, getters, setters and statics; `instanceof`; the base constructor runs first, then the class's fields, then the rest of the body (the base constructor sees a subclass override, whose fields are still `undefined`); a class with no constructor forwards its arguments; `Object.getPrototypeOf(B)` is `A` |
| `super.m(...)` / `super.x` in a constructor, field initializer, method or accessor | `super(_B, self).m(...)` for a method of the base chain; else `_js_cls_super_get(_B, self, "x")` (`_class.py`) | a getter runs on `this`; a field is `undefined` (it is an own property, not the base's); past the compiled classes `constructor` is the base, an Error base's `name` / `message` / `toString` are Error.prototype's; Object.prototype's other members stay refused at run time |
| a base its import cycle has not initialized when the class statement runs | Node's `ReferenceError: Cannot access 'A' before initialization`, raised at import | the module that runs first decides, as in Node |
| `super.m(...)` / `super.x` in a static method | `super(_B, _B).m` (a static method of this module's base chain; `_js_get(_A, "m")` where the nearest class has a static field or accessor of the name, J105-OC10; else `_js_cls_super_static(_B, "m")`) called; where that method, or one it hands on to, reads `this` (J105-PF1), `super(_B, _js_this).m` for a subclass, else through `_js_with_this(..., _js_this)`; a read `_js_get(_A, "m")` | the base's method runs on the `this` the method was called with, a subclass too; in an async or generator method, or beside a use of `super` that is no call, it runs on `_B` |
| `class C extends <expr> {...}` (a call, a member, a local holding a class) | `class _C(_js_cls_heritage(<expr>, "<text>")):` | evaluated once, when the class statement runs; a compiled class is the base; any other value is V8's `Class extends value <v> is not a constructor or null` (a primitive as its string, `#<Object>`, `#<Class>`, `[object Array]`); a function or builtin that is no compiled class is refused at run time. A global name (`Array`, `Map`, ...) stays refused at compile time |
| `class N extends null {...}` with no constructor | `class _N(_JsObject):` whose `__init__` raises | `new N()` is Node's `TypeError: Super constructor null of N is not a constructor`; its statics work; with a constructor, refused |
| `this.constructor` in an instance member | `type(self)` | the class that built the instance (a class may not declare a field named `constructor`) |
| `{ [k]() {...} }`, a method that names no `this` under a computed key | `{_js_property_key(k): <the method>}` | as a computed data key (PM2 q07) |
| a derived constructor whose statements before `super(...)` name `this` | refused (`constructor in a class that extends Error whose statements before super(...) name this, super, new.target or return`) | Node throws its ReferenceError there |
| `return <value>` in the constructor of a class that extends no other (J105-SY2X) | `return` for `this` and for a primitive; else `return _js_cls_ctor_return(self, <value>, <Class>)` (`_class.py`), and the class is written `class <Class>(..., metaclass=_JsClsNew)` | JS ignores `this` and a primitive (`new` answers `this`, as Python's `__init__` does); an object is what `new` of the class, and of every class that extends it, answers. J105-NGX (driver gate, semver's `new SemVer(version)` answering `version`): `new` of the class itself answers it (the constructor ends with `_JsClsAnswer`, a `BaseException` no lowered `catch` takes, a `finally` runs; `_JsClsNew.__call__` answers its value); fixtures `ngx/g3_ctor_returns_object`, `sy2/b1_root_ctor_return_object*`. J105-SY3: `new` of a compiled class that extends it answers the object too: each derived constructor's `super()` is wrapped (`try: ... except _JsClsAnswer as _js_answer: _js_cls_rebound(_js_answer.value, ((key, value), ...)); raise`), which defines that class's public fields on the object in order (a plain object, or a class instance; Node's `Cannot define property k, object is not extensible` on a frozen one) and passes it on to `new` (`ngx/g4_derived_ctor_return`, `sy2/b1_base_ctor_return_object_*`, `sy3/cr*`). A derived class that needs more of `this` (a field initializer naming `this`, a private member, statements after `super()`), an object of another kind (an array, a function), or a hand-written Python subclass in the chain, is refused at run time. A derived constructor's value `return` stays refused at compile time |

Refused at run time (`TypeError: crabpot: ...`; a `catch` never sees them), each because Python cannot give JS's answer there:

| Text | Reached by | Why |
|---|---|---|
| `class extends <text> (not a compiled class) is outside the subset` | `class C extends <expr>` whose value is an arrow, a Symbol, a BigInt, a builtin (`Map`) or anything else callable that is neither a class compiled in this program nor a constructor function (J105-G1CXb, below) | a Python class can only extend a compiled class (`_JsObject`); a builtin's exotic instances and V8's other heritage errors are not modelled (J105-SY2X, SY2R m3). A non-constructor value (a primitive, an array, a plain object, an instance, an Error) is V8's own `Class extends value ... is not a constructor or null`, the Error as `name: message` (SY2R B2) |
| `reading the inherited '<name>' is outside the subset` | `super.<name>` past the compiled classes, for an Object.prototype member other than `constructor` (`hasOwnProperty`, `toString`, `valueOf`, ...) | Object.prototype's functions are not values the runtime holds (a call through them would need a `this` the subset does not bind); an Error base's `name`, `message` and `toString` are answered |
| `a constructor's return of an object other than this is outside the subset` | the row above, with a hand-written Python class between the returning class and `new`'s | that class's `__init__` cannot take the object as its `this` |
| `a derived constructor that uses this after a base constructor returned another object is outside the subset` | the row above: a derived class with a field initializer naming `this`, a private member or statements after `super()` (J105-SY3) | those would run on an object that is no instance of the class (attribute access, the private brand) |
| `a class field defined on an object a base constructor returned, other than a plain object or a class instance, is outside the subset` | the row above, the object an array, a function or a reflected object (J105-SY3) | the field would be an own property of an exotic object the runtime holds as a Python list or callable |


## J105-SY3: the class rows SY2 left

Pinned against Node 26.13.0 by `tests/sy3_classes.rs` (fixtures `tests/fixtures/sy3/`).

| JS | Python | Notes |
|---|---|---|
| `{ get k() {...}, set k(v) {...}, ... }` (an object literal with an accessor; a string, number, identifier or computed key) | `_js_cls_obj_build((key, value), (key, _JsClsGet(<getter>)), (key, _JsClsSet(<setter>)), ...)` (`_class.py`): a `_JsObj`, the getter and setter hoisted methods that take `this` | each property in source order as PropertyDefinitionEvaluation defines it: a data property by CreateDataPropertyOrThrow, an accessor half by DefinePropertyOrThrow `{get or set, enumerable: true, configurable: true}` (it keeps the other half; a later data property of the key replaces the accessor in its first position). The object has no `dict_` fact, so every read takes `_js_get`'s path: a getter runs with the receiver as `this` (an object that inherits it too), a write to a getter-only accessor is Node's `Cannot set property k of #<Object> which has only a getter`, a setter alone reads `undefined`; `Object.keys`, `for-in`, spread, `Object.assign`, `JSON.stringify` read through the getter; descriptors, `delete`, `Object.freeze` as RF's object model answers them (fixtures `sy3/ac*`). An accessor that names `super`, `arguments` or `new.target`, or one written inside a callback (`hoisted_method`), stays refused |
| a class member named like a Python keyword: `static from(...)`, `in(x)`, `get class()`, a field `is`, `None`, `for` (J105-SY3, q14) | the attribute keeps the JS name; where Python syntax cannot spell it, `lower::kwattr` rewrites the lowered module: `o.from` is `getattr(o, "from")`, a statement `o.is = v` is `setattr(o, "is", v)`, and `def from(...)` is `def _jsk_from(...)`, moved after the class block by `setattr(C, "from", C.__dict__["_jsk_from"]); delattr(C, "_jsk_from")` | every runtime path reads the member by its JS name (`_js_get`, `_js_invoke`, `_js_own`, `Object.getOwnPropertyNames`), in the declaring module and in a module that imports the class (fixtures `sy3/kw*`, `sy2/q14_new_this_static`, `sy3/u06_python_named_methods`). A spelling `kwattr` cannot rewrite (an augmented assignment straight on the attribute, which the lowering does not emit today) keeps the refusal `class member named <name>`. Names starting `__` or `_js` stay refused |
| `this.x` / `this.m(...)` for a member the class does not declare, in a class whose heritage is known only at run time (`extends pick()`, a local holding a class: `_js_cls_heritage`) (J105-SY3, q18) | `_js_get(self, "x")`; `_js_call_member(self, "m", "this.m", n, getattr)(...)` | the member may be inherited, so it is read through the chain as JS reads it: an inherited method is called with `this`, a getter runs, an absent member reads `undefined`, a non-function call is Node's `this.m is not a function` (fixture `sy3/ob02`). A reserved name (`_js*`, `__*`, `then`, an `Object.prototype` name) keeps `this.x for a member the class does not declare` (`sy3/ob03`). A function constructor as the heritage (q18): J105-G1CXb, next row |
| `class C extends F`, `F` a constructor function (J105-G1CXb, object-model.md 6.6) | `_js_cls_heritage` answers a class made for `F` and its `prototype` (`_js_cls_fn_base`, `_class.py`) | `super(...)` runs `F` with `this` the instance and `new.target` its class; `F.prototype`'s chain gives the inherited members (methods, data, accessors), `F` the inherited statics (read live); `instanceof`, `Object.getPrototypeOf`, `in` and `for-in` answer as in JS. Loud at run time: a later change to an object of `F.prototype`'s chain (`changing F.prototype ...`); a chain through anything but objects made with their own prototype (a plain literal assigned as `F.prototype`, a compiled class); a symbol, read-only or `_js` / `__` key on it; `F` returning another object, or with its own `Symbol.hasInstance`; writing through `C` what `F` has as an accessor or read-only; `for-in` over `C` |
| a symbol-keyed class member (J105-SY3, q07) | `*[Symbol.iterator]()`: `__iter__` (J105-SY1) | iterates as Node's (`sy3/sm01`); any other computed symbol key on a class (`[tag]()`, `static [Symbol.hasInstance]()`, `get [Symbol.toStringTag]()`) keeps `static or computed method` (`sy3/sm02`, `sm03`). In an object literal a symbol key is RF's (`sy3/ac18`, SY2 `q07`) |
| `this.k = v` / `this.k op= v` used as a value in a function's own `this` (an object-literal method or accessor, a function declaration that reads `this`; J105-SY3) | the general member assignment (`_js_set(_js_this, "k", ...)`), not the class path | the value assigned; a call without a receiver is Node's `Cannot set properties of undefined (setting 'k')` (fixtures `sy3/ac22`, `ac23`; a function constructor's `var data = this.__data__ = new C()`, `sy3/ac24`). In a class the J105-EX1 row above holds |

## J105-G1B: package rows (p-limit, uuid, events, lodash-es)

| JS | Python | Notes |
|---|---|---|
| `import { createHash } from 'node:crypto'`; `createHash(alg).update(data, enc?).digest(enc?)` (row 5, `dictionary/node/crypto.toml`) | `_js_bin_create_hash` (`_binary.py`, on `hashlib`) | md5, sha1, sha224, sha256, sha384, sha512 under Node's names and aliases; strings in Node's encodings, every ArrayBufferView; a Buffer or an encoded digest; Node's errors (a second digest, an unknown or non-string algorithm, bad data, odd-length hex). An algorithm Node has and Python's `hashlib` does not, and the options argument, stop loudly |
| `AbortSignal.abort(reason?)` (row 4, `abortsignal.abort` in `ecma/global.toml`) | `_js_node_abort_signal_abort` (`_node.py`) | an aborted signal: `aborted`, `reason`, `onabort` (null), `throwIfAborted()`, `add/removeEventListener` (a listener added after the abort is never called); the default reason a DOMException AbortError (`name`, `message`, `code` 20 inherited, `instanceof Error`, tag `[object DOMException]`). Any other member stops loudly; a reason that is no Error thrown by `throwIfAborted` is `throw value`'s loud stop |
| a function expression or declaration that reads its own `arguments` beside a `'function'` string or a nested function with reads of its own (row 2, `src/lower/fn_arguments.rs`) | the `def` takes `*_js_args` | ownership is read from the function's tokens (strings, template text, comments and regex literals skipped; each nested `function` body owns its reads; an arrow's are its enclosing function's). A text naming `class` or `super` keeps the word-count answer (refused). Assigning to a named function expression's own name is refused (`assignment to the const binding`) |
| `[, -0]`, `[a, , b]`, `[a, ,]` (row 3, `src/lower/array_holes.rs`) | `_js_ob_array_holes(pattern, *values)` (`_object.py`) | a `_JsHoleyArray`, as `new Array(n)`'s: see the `array hole` row above |
| `Object.create`, `Object.getOwnPropertySymbols` read as values (row 1, `ecma/object.toml`) | `_JS_OB_V_CREATE`, `_JS_OB_V_GETOWNPROPERTYSYMBOLS` (`_object.py`, `_JsBuiltin`) | one object each (`===`), `typeof` function, truthy, Node's `name` / `length`, called with JS's arguments |
| `Array.prototype.m`, `[].m`, `arrayProto.m` (a module `var arrayProto = Array.prototype` only read through) read as a value, `m` slice / splice / push (row 1, `src/lower/builtin_values.rs`) | `_js_ob_array_method("m")` (`_object.py`) | one object per method, Node's `name` / `length`; `.call` / `.apply` with an array `this` is that array's method; another `this` (an array-like object, a string) or `splice` with no argument stops loudly. `[].slice.call(arguments)` / `Array.prototype.slice.call(arguments)` is `list(_js_args)` |
