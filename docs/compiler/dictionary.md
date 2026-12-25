# The meaning dictionary (v1 specification)

Status: specification for crabpot 0.2.0 (job105 unit J105-DX1, 2026-12-20). J105-DX2 built the loader
(`src/dictionary.rs`: sections 2, 3, the core layer of 4.1, 4.3 rules 1, 4 and 5) and moved the five tables
into `dictionary/ecma/*.toml`; J105-DX3a added `crabpot dict verify` (`src/dictverify.rs`: sections 5.1 to 5.4 and the Python half of 5.5). Everything specified here is implemented but the community layer (4.2). Units DX2 (loader and migration), DX3 (`crabpot dict verify` and proofs) and DX4 (host layer) build
it; section 9 says which part each one builds. Base: `c99a8147e17fee333caefd65fcc60e32331e9062`
(`experimental/adlc`). J105-DX4 built the host layer (section 5.4c, and 4.4 for `[[facade]]`). Line numbers below are of `src/lower.rs` at that commit. Scripts named
J105-GE1 built the guard evaluator, the selection at every dictionary site, positions, `status = "refuse"`, `emit = "value"`, `returns = "function"` and `warn` (section 5.4d). Scripts named
`J105-DX1-scripts/...` are the unit's evidence, kept outside this repository (bantamkit
`.shiftwork/briefs-job105/J105-DX1-scripts/`); so are the `J105-P-scripts` / `J105-P2-scripts` of section 7.4.

In this document **MEASURED** means a command was run (the command is named); **ESTIMATE** means it was
not. Owner rulings of 2026-12-20 bind: rows load only with a proof (no `--allow-unproven`, QUESTIONS-P1
Q3), K2's facade rows join the host layer (Q6), and `eval` / `new Function` throw the catchable error Node
throws under `--disallow-code-generation-from-strings` (eval-class ruling).

---

## 1. The model, in plain words

"Have you eaten yet?" is said differently in two dialects, but it means the same thing. TypeScript and
Python are the same: the words differ, the meaning is often the same. crabpot is a **dictionary of
meanings, not of words**. Each entry (a *row*) has four parts:

1. **The meaning**: what the JS phrase says (`Math.round(x)`: "round half up").
2. **When it applies**: the context, from a short fixed list of things the compiler can prove: the types
   of the receiver and the arguments, how many arguments there are, whether an argument is a literal
   (and which), and where the phrase stands (called, read as a value, a statement, after `new`).
3. **How Python says it**: a crabpot runtime helper that behaves as JS does (`_js_round`). A plain Python
   word (`==`, `round`) only when the context proves the two languages agree.
4. **The proof**: the same inputs run in Node 26.13.0 and in the compiled Python give the same answer,
   including the hard values (`-0`, `NaN`, an empty string, a lone surrogate, `undefined`...).

Words Python does not have (`undefined`, the JS RegExp engine, a UTF-16 string length, the global object)
are **loanwords**: Python borrows them from crabpot's runtime (`_JS_UNDEFINED`, `_JsRegExp`, ...). A row
points at the loanword; it never contains code.

A phrase that cannot be translated (run text as a program: `eval`, `new Function`) still gets a row: by
the owner's ruling it means exactly what Node means when code generation from strings is switched off
(a catchable `EvalError`), and the compiler warns that it does.

**What stays compiler code** (rows can never express it):

- **choosing the meaning**: reading the types and the context and picking the row (`src/types.rs`, the
  guard evaluator of section 3);
- scopes, closures and block bindings; `this` at the call site and the function/prototype object model;
- the number model and the string model (doubles, `-0`, UTF-16 units);
- exceptions (which Python exception carries which JS error);
- async and the event loop;
- the RegExp engine;
- the module system (ESM, CommonJS, imports, the adapter seam);
- refusing what cannot be translated (the diagnostic machinery itself);
- the runtime helpers themselves: Python code in `python/crabpot/runtime.py` (and, after HP3, its lazily
  loaded submodules). A row only names a helper.

Today crabpot already has the rows, compiled into `src/lower.rs` as five Rust tables (`METHODS`,
`STATIC_CALLS`, `GLOBAL_CALLS`, `JS_METHOD_NAMES`, `OBJECT_PROTO_NAMES`). 0.2.0 moves them into data
files, gives every row a proof, and lets a project add rows of its own with the same proof burden.

---

## 2. Row schema

Rows live in TOML files (the host configuration is already TOML). A file holds any number of
`[[meaning]]` rows and `[[names]]` lists. Unknown keys are a load error (no silently ignored typo).

### 2.1 `[[meaning]]` keys

| Key | Type | Required | Meaning | Today's column |
|---|---|---|---|---|
| `id` | string, `[A-Za-z0-9][A-Za-z0-9_.:-]*` | always | Stable name of the row. Unique in the effective dictionary (all layers). Convention: `<group>.<name>` (`math.round`, `method.split`, `global.parseInt`, `op.loose-eq.same-string`). | (none: the JS name was the key) |
| `js` | string, grammar below | always | The JS phrase this row means. | the name columns |
| `when` | inline table (section 3) | no | The guard: when this meaning applies. Omitted = always (for its `js`). | none (code) |
| `py` | string | unless `status = "refuse"` | How Python says it: a runtime helper (`_js_[a-z0-9_]+`, `_js_m_[A-Za-z0-9_]+`) or a runtime loanword constant (`_JS_[A-Z0-9_]+`); with `emit = "binop"`, a Python operator from the fixed list of 2.3. Never a Python builtin name. J105-LM0a (2.7): with `emit = "value"` and `returns = "number"`, a numeric literal (X1) or a negated number loanword, `-_JS_[A-Z0-9_]+` (X2); at `position = "call"` or `"new"`, a runtime class `_Js[A-Z][A-Za-z0-9]*` (C). J105-LM7 (2.7, T): with `emit = "template"`, one text of the fixed template list. | helper column (`STATIC_CALLS`, `GLOBAL_CALLS`); for `METHODS`, `_js_m_<name>` by convention |
| `emit` | `"call"` \| `"value"` \| `"binop"` \| `"not"` \| `"template"` | no (default `"call"`) | How the site is written (2.3). | none (code) |
| `arity` | `[min, max]`, `min` an integer, `max` an integer or `"inf"` | for `js` kinds method, static, global; forbidden for `op:` | How many arguments the meaning accepts. Outside it the call is refused (`argument count for ...`, section 7.3). | `min args`, `max args` (`usize::MAX` = `"inf"`) |
| `returns` | `"boolean"` \| `"string"` \| `"number"` \| `"array"` \| `"match"` \| `"any"` \| `"function"` \| `"undefined"` \| `"bigint"` \| `"proto"` \| `"same"` \| `"index"` \| `"same-as-receiver"` \| `"element-of-receiver"` \| `"array-of-string"` | if `status = "verified"` | What the compiler may assume of the answer (feeds the type facts). `"undefined"` to `"same"` are J105-LM0a's (section 2.7, R1), `"index"` is J105-LM0c's (2.7, I), the last three J105-LM8's (2.7, R). | `Ret::{Bool, Str, Num, List, Match, Any}`; `"function"` is new (VR, section 2.4) |
| `callback` | integer | no | Index of the argument that must be a callback (an inline arrow, or a module or adapter function named directly). | `Option<usize>` of `METHODS`; `Array.from`'s `1` is code today (`lower.rs` static_call) |
| `protos` | array of strings | no | Informational, and read by the proof generator: the builtin types whose method the helper implements (`["String", "Array"]` for `.slice`). Not a guard: the helper decides at run time, and refuses loudly on any other receiver. J105-DTX (DTR M1): a method row whose `protos` is exactly `["Date"]` claims its `returns` only for a Date; its helper passes any other receiver's own method answer through, so the site claims no type (`row_ret`, `src/lower/answers.rs`). | none |
| `node` | string, exactly `"26.13.0"` in core | if `status = "verified"` | The Node version the proof ran on. | none |
| `node_flags` | array of strings, from `["--disallow-code-generation-from-strings"]` only | no | Flags Node runs with for this row's proof (the eval-class rows). | none |
| `proof` | string, a path (core: relative to `dictionary/`; host: relative to the config file) | if `status = "verified"` | The row's proof cases (section 5.1). | none |
| `status` | `"verified"` \| `"refuse"` | always | `verified`: the row translates and its proof passes. `refuse`: an explicit, documented refusal. Nothing else exists (section 6). | none |
| `why` | string, one line | always | `verified`: what the helper preserves, in plain words. `refuse`: the refusal text printed as `unsupported <why>`. | the comments; for refusals, code strings |
| `warn` | string | no | A compile-time warning printed for every site the row translates: `<path>:<line>:<col>: warning: <warn>` on stderr. The exit status is unchanged. | none (new: the eval-class ruling) |
| `override` | boolean | no (default `false`); forbidden in core | The row replaces or narrows a row of a lower layer (section 4). Needs its own `proof`. | none |
| `bind` | array of strings, each a Python literal | no | J105-LM0a (2.7, B): literals written before the call's arguments (after a method's receiver). Only on a guarded `emit = "call"` row that is not an `op:` row; J105-LM5c: also on an `op:instanceof` row with `when.right`, one word: the right operand (2.7, O). | none (code) |
| `fresh` | `true` | no | J105-LM8 (2.7, R): the answer is a new array nothing else holds. Only with `returns` `"same-as-receiver"` or `"array-of-string"`. | none (code) |
| `own_method` | `true` | no | J105-LM8 (2.7, R): the helper calls an object's own method of the name and passes its answer on, so `returns` is claimed only of a receiver proven a builtin's. | none (code) |
| `own_symbol` | `true` | no | J105-GF2 (2.7, R): the helper calls the first argument's own symbol method (`Symbol.split`, ...) and passes its answer on, so `returns` is not claimed where a file of the compile can make such an argument. | none (code) |
| `narrows` | `{ arg = i, to = "array" \| "finite-number" \| "typeof" }` | no | J105-LM8 (2.7, R3): what argument `i` is where the predicate answers `true`. | none (code) |
| `as_callback` | string, a runtime helper (`_js_[a-z0-9_]+`) | no | J105-LM1b (2.7, K): the helper a callback slot calls when the row's global is named there (`xs.map(String)`). Only on a verified `emit = "call"` row of a global's call. | `String`'s `_js_fx_string` and a list of seven names in `args_py` |
| `own_args` | `[min, max]` as `arity`, or `[]` for none | no | J105-LMF6 (2.7, M): the argument counts with which the helper hands a plain object's own method every argument. Within the row's `arity`. Only on a verified `emit = "call"` row of a method's call. Default: in a host row, what the core's row of the same `js` says; else the `arity`. | `toString`, `set`, `has`, `delete`, `hasOwnProperty`, `propertyIsEnumerable` in `object_methods.rs` |

### 2.2 The `js` grammar

| Form | Example | Meaning |
|---|---|---|
| `.name` | `.split` | A call of the method `name` on any receiver (`x.split(...)`). The compiler cannot type every receiver, so a method row is keyed by name, as `METHODS` is today; the helper dispatches on the receiver at run time and refuses any receiver it does not model. A receiver-specific meaning is the same `js` with a `when.receiver` guard. J105-LM0b (2.7, P): with `position = "value"`, a read of the property (`x.length`), not a call. |
| `Ns.name` | `Math.round` | A member of a builtin namespace global, called (`Ns` not shadowed by a local, as today). |
| `Ns.a.b` | `Object.prototype.toString` | J105-LM0b (2.7, D): a dotted path of three names from a global, called or read. Four names or more is a load error. |
| `name` | `parseFloat`, `Function` | A global, called, constructed (`position = "new"`) or read (`position = "value"`). |
| `op:<operator>` | `op:==`, `op:unary+`, `op:truthy` | An operator meaning (job OP). Operands are `args[0]` (left) and `args[1]` (right). J105-OP1: the operators the lowering consults are `==`, `!=`, `unary+` (prefix `+x`), `void` and `truthy` (ToBoolean of a tested value), section 5.4e; J105-LM0c adds the operators of 2.7 O. Any other operator is a load error. |
| `node:<module>.<name>` | `node:crypto.createHash` | J105-MO1 (C02): the export `name` of the Node builtin module `node:<module>`, called through its import's local binding (`import { name as n } from 'node:<module>'`; `n(...)`). It loads from the core row group `node/<module>.toml` only (the loader checks the module against the file); in any other file, and in a host file, it is a load error as before. An import of `node:<module>` with no adapter binds each export that has a row; an export with no row keeps the refusal `import of <name> from node:<module>: no compiled module and no declared adapter`, a call no row's guard holds is `import of <name> from node:<module> (no dictionary row's guard holds here)`, and a read as a value with no `position = "value"` row is refused. A host `[[adapter]]` of the same export wins (it is the host's own module). `dict verify` writes the import first in the cases' module. The core's first `node/` group is `node/crypto.toml` (J105-G1B: `node.crypto.createHash`); the seam's test also loads `tests/fixtures/dictionary/node/buffer.toml`. |
| `npm:<package>/<export>` | `npm:ms/default` | Reserved for the community layer after 0.2.0 (section 4.2). A core or host row using one is a load error in 0.2.0. |

### 2.3 `emit`

- `"call"` (default): method rows write `py(receiver, arg0, arg1, ...)`; other rows `py(arg0, ...)`. The
  receiver and the arguments are evaluated left to right, as in JS, before the helper runs.
  J105-LM0a (2.7): at `position = "value"` the row writes `py()` where the JS reads a value (V), and
  takes no argument (`arity = [0, 0]`); a row's `bind` literals stand before the arguments (B).
- `"value"`: the site becomes the loanword `py` itself. Allowed only when every argument of the site is
  guarded as a literal (`when.literal`), so dropping them drops no effect.
- `"binop"`: the site becomes `left <py> right`, `py` one of `==`, `!=`, `<`, `<=`, `>`, `>=`, `+`, `-`,
  `*`. Allowed only with a `when.args` guard proving both operand types (the proof must show the two
  languages agree there); a load error otherwise.
  J105-LM5d (driver ruling 2026-12-24): ONE operand proven `string` is enough for `==` on `op:===` and `!=` on
  `op:!==`: `===` never equates a string with a value of another type, nor does Python's `==` a `str`. On
  `op:==` / `op:!=` it stays a load error: `"1" == 1` holds in JS.
  J105-LM5b (owner ruling Q-LP-3): also `is` and `is not`, Python's identity. Such a row must guard an
  operand as `null` (the type, or a literal of that kind) or `undefined`, the types with one value, which
  the runtime holds as one object (`None`, `_JS_UNDEFINED`); the other operand may be anything. Beside a
  number or string literal the site is written `==` / `!=` (J105-LM5d: `1 == _JS_UNDEFINED`): the same answer, without
  the SyntaxWarning Python prints for `1 is ...`. Without
  that guard it is a load error whatever else is proven: two equal strings or numbers may be two Python
  objects, and `NaN` is the same object as itself.
- `"not"` (J105-LM5d): the site becomes `not py(operands...)`. For `op:` rows with a helper and
  `returns = "boolean"` only; a load error otherwise. It says an operator JS defines as the negation of
  another (`!x`, `a !== b`, `x != null`); 5.4e says how such a row and the row it negates meet at a site.
- `"template"` (J105-LM7, 2.7 T): the site is one of a fixed list of Python texts with the operands in
  its holes (`len({x})`, `{0} in {x}`). Method rows with a `when.receiver` type only.

### 2.4 Mapping today's tuples (mechanical, for DX2)

| Today | Row |
|---|---|
| `METHODS` `(name, min, max, cb, ret)` | `id = "method.<name>"`, `js = ".<name>"`, `py = "_js_m_<name>"`, `arity = [min, max]`, `callback = cb` (omitted for `None`), `returns` from `ret` |
| `STATIC_CALLS` `(obj, name, helper, min, max, ret)` | `id = "<obj lower-cased>.<name>"`, `js = "<obj>.<name>"`, `py = helper`, `arity`, `returns`; `array.from` gains `callback = 1` (today `lower.rs` sets it in code) |
| `GLOBAL_CALLS` `(name, helper, min, max, ret)` | `id = "global.<name>"`, `js = "<name>"`, `py = helper`, `arity`, `returns` |
| `JS_METHOD_NAMES` | `[[names]]` `kind = "builtin-methods"`, one list per prototype (2.6) |
| `OBJECT_PROTO_NAMES` | `[[names]]` `kind = "object-prototype"` |
| `usize::MAX` | `"inf"` |
| `Ret::Bool / Str / Num / List / Match / Any` | `"boolean" / "string" / "number" / "array" / "match" / "any"` (`Num`: always a number, never `undefined`, as today) |

`returns = "function"` (new, needed by the `Function('return this')` row) means "a Python callable that
takes JS's arguments positionally"; DX2 does not add it (no migrated row uses it); VR adds the type fact.

### 2.5 Example rows (every one valid under this schema; checked by `J105-DX1-scripts/check_examples.py`)

A method (`String.prototype.split`). The migrated row keeps today's name key; the meaning is the
string method, and `protos` says so:

```toml
[[meaning]]
id      = "method.split"
js      = ".split"
protos  = ["String"]
py      = "_js_m_split"
arity   = [1, 1]
returns = "array"
node    = "26.13.0"
proof   = "proofs/method.split.jsonl"
status  = "verified"
why     = "split by UTF-16 code unit, a regex separator as RegExp.prototype[@@split]; a limit argument is refused (arity)"
```

A static (`Math.round`):

```toml
[[meaning]]
id      = "math.round"
js      = "Math.round"
py      = "_js_round"
arity   = [1, 1]
returns = "number"
node    = "26.13.0"
proof   = "proofs/math.round.jsonl"
status  = "verified"
why     = "round half up toward +Infinity, -0 and NaN kept; Python's round() is banker's"
```

A global (`parseFloat`, a VR row; today refused as `global parseFloat`, MEASURED, section 7.3):

```toml
[[meaning]]
id      = "global.parseFloat"
js      = "parseFloat"
py      = "_js_parse_float"
arity   = [1, 1]
returns = "number"
node    = "26.13.0"
proof   = "proofs/global.parseFloat.jsonl"
status  = "verified"
why     = "StrDecimalLiteral prefix after JS whitespace: '3.5px' is 3.5, '' is NaN, 'Infinityx' is Infinity"
```

An operator meaning with a guard (consumed by job OP; the general `op:==` row, `_js_loose_eq`, comes with
it):

```toml
[[meaning]]
id      = "op.loose-eq.same-string"
js      = "op:=="
when    = { args = ["string", "string"] }
emit    = "binop"
py      = "=="
returns = "boolean"
node    = "26.13.0"
proof   = "proofs/op.loose-eq.same-string.jsonl"
status  = "verified"
why     = "two proven strings: JS == compares them as === does, which is Python == on the same code units"
```

A fixed phrase with a literal guard (`Function('return this')`, lodash's idiom for the global object).
It is more specific than the eval-class `Function` row below, so it wins where both could apply
(section 4.3). Its proof runs Node WITHOUT the flag (MEASURED: under
`--disallow-code-generation-from-strings` Node throws here too, see the note after the eval rows):

```toml
[[meaning]]
id      = "global.Function.return-this"
js      = "Function"
when    = { position = "call", arity = [1, 1], literal = [{ arg = 0, kind = "string", value = "return this" }] }
py      = "_js_function_return_this"
arity   = [1, 1]
returns = "function"
node    = "26.13.0"
proof   = "proofs/global.Function.return-this.jsonl"
status  = "verified"
why     = "the fixed phrase Function('return this') is a function answering the global object"
```

Eval-class rows (owner ruling 2026-12-20 ~21:35). MEASURED with
`node --disallow-code-generation-from-strings` (v26.13.0, `probe-eval.js` in `J105-DX1-scripts/`):
`new Function(...)`, `Function(...)`, `eval(...)` (direct or indirect, ANY argument: `eval(42)` and
`Function()` throw too) all throw `EvalError` with the message
`Code generation from strings disallowed for this context`, catchable, after the arguments are evaluated:

```toml
[[meaning]]
id         = "global.Function.new"
js         = "Function"
when       = { position = "new" }
py         = "_js_code_fn"
arity      = [0, "inf"]
returns    = "any"
node       = "26.13.0"
node_flags = ["--disallow-code-generation-from-strings"]
proof      = "proofs/global.Function.new.jsonl"
status     = "verified"
warn       = "uses new Function: behaves as Node with code generation from strings disallowed"
why        = "throws EvalError 'Code generation from strings disallowed for this context' (catchable), as Node with the flag"

[[meaning]]
id         = "global.Function.call"
js         = "Function"
when       = { position = "call" }
py         = "_js_code_fn"
arity      = [0, "inf"]
returns    = "any"
node       = "26.13.0"
node_flags = ["--disallow-code-generation-from-strings"]
proof      = "proofs/global.Function.call.jsonl"
status     = "verified"
warn       = "uses Function(...): behaves as Node with code generation from strings disallowed"
why        = "throws EvalError 'Code generation from strings disallowed for this context' (catchable), as Node with the flag"

[[meaning]]
id         = "global.eval.call"
js         = "eval"
when       = { position = "call" }
py         = "_js_code_generation_disallowed"
arity      = [0, "inf"]
returns    = "any"
node       = "26.13.0"
node_flags = ["--disallow-code-generation-from-strings"]
proof      = "proofs/global.eval.call.jsonl"
status     = "verified"
warn       = "uses eval: behaves as Node with code generation from strings disallowed"
why        = "throws EvalError 'Code generation from strings disallowed for this context' (catchable), as Node with the flag"
```

The `warn` text of `global.Function.new` is the ruling's own sentence. **Note for VR and the owner:**
PLAN-P1 1a makes `Function('return this')` mean the global object, which is plain Node's answer; Node
WITH the flag throws there as well (MEASURED). The two rulings are compatible only as written above: the
fixed phrase is a separate, more specific row proven against plain Node, and gate row G5 compares every
other eval-class probe with the flag. VR records both Node runs side by side.

A refusal row (`eval` read as a value stood here until J105-EV gave it a meaning):

```toml
[[meaning]]
id     = "atomics.wait"
js     = "Atomics.wait"
when   = { position = "call" }
arity  = [0, "inf"]
status = "refuse"
why    = "Atomics.wait other than a sleep on a fresh buffer"
```

An arity-guarded second meaning (today `JSON.stringify` with 2 or 3 arguments is code at `lower.rs`
static_call, before the table; as data it is a guarded row, which DX2 may move byte-identically):

```toml
[[meaning]]
id      = "json.stringify.with"
js      = "JSON.stringify"
when    = { arity = [2, 3] }
py      = "_js_json_stringify_with"
arity   = [2, 3]
returns = "any"
node    = "26.13.0"
proof   = "proofs/json.stringify.with.jsonl"
status  = "verified"
why     = "SerializeJSONProperty with a function replacer and a space argument"
```

### 2.6 `[[names]]` lists

Some table data are not meanings but facts about JS's prototypes, read by the lowering's checks
("is this name a builtin method, so reading it as a value is refused"; "does a plain object inherit this
key"). They are lists:

| Key | Type | Required | Meaning |
|---|---|---|---|
| `kind` | `"builtin-methods"` \| `"object-prototype"` \| `"reserved-globals"`, or a kind of N (below) | always | `builtin-methods` = today's `JS_METHOD_NAMES`; `object-prototype` = `OBJECT_PROTO_NAMES` (and the runtime's `_JS_OBJECT_PROTO_NAMES`, which must stay equal); `reserved-globals` = the globals a binding in a nested block may not shadow (`is_mapped_global`, with the `scoped-globals` below and the globals a host file's rows mean). J105-LM2c: a core row does not reserve its name; the list does |
| `proto` | string | for `builtin-methods` | The prototype the names belong to (`String`, `Array`, `Map/Set`, `RegExp`, `Number`, `Function`, `Object`, `Buffer`) |
| `names` | array of strings | always | The names, in today's order |
| `node` | string | always | The Node version the list was checked against (5.6) |

```toml
[[names]]
kind  = "object-prototype"
node  = "26.13.0"
names = ["__proto__", "__defineGetter__", "__defineSetter__", "__lookupGetter__", "__lookupSetter__",
         "constructor", "hasOwnProperty", "isPrototypeOf", "propertyIsEnumerable", "toLocaleString",
         "toString", "valueOf"]
```

**N — the names kinds of job LM** (J105-LM0c), in `dictionary/ecma/names.toml`. Each holds one list the
lowering reads with `Dictionary::is_listed(kind, name)` (J105-LM6 moved them from Rust). A list may be
empty. None takes `proto`. Their Node checks are in 5.6.

| `kind` | A name is written | Meaning |
|---|---|---|
| `node-globals` | an identifier | every identifier-named property of `globalThis` and its prototype chain, in an ES module: a reference to one always resolves |
| `scoped-globals` | an identifier | a mapped global a block binding of the same name may still shadow (J105-NGX) |
| `this-arg-callbacks` | an identifier | an `Array.prototype` method whose second argument is the callback's `this` |
| `legacy-html` | an identifier | an HTML method of `String.prototype` (Annex B), a name no other listed prototype has |
| `pure-builtins` | `Ns.name`, a constant, or `Ns.name()`, a call; `Ns` one of `Array`, `Math`, `Number`, `Object`, `String` | reading the constant, or calling the function on any value, has no effect and does not throw. The two forms are apart: `Number.isInteger()` says nothing of a read of `Number.isInteger` |

### 2.7 The row forms of job LM (J105-LM0a)

Job LM moves the lowering's meanings (a JS phrase that picks a fixed Python form) into rows
(bantamkit `.shiftwork/briefs-job105/J105-LP-plan.md` sections 4 to 7). These forms let a row say
what the lowering's code says today. Each is backward-compatible: every row written before keeps its
meaning. Each is proven by the host rows of `tests/fixtures/lw_schema/<form>/` (`tests/lw_schema.rs`).

- **R1 — `returns` kinds.** `returns` accepts, besides the kinds of 2.1, `"undefined"`, `"bigint"`,
  `"proto"` (an object of the prototype model) and `"same"` (the type of the receiver). Where a row
  writes the site (`lower/rows.rs` `write`, `write_op`), its `returns` sets the facts the answer
  carries, as the lowering's code sets them for the same answer today: `undefined` is `is_undef` (the
  global `undefined`'s read); `bigint` is `is_bigint` and `is_big`, a `_JsBigInt` itself (`BigInt(x)`
  of a proven number); `proto` sets no Python type (`Object.prototype`'s read); `same` is the
  receiver's JS type as far as `typeof` tells it: a string, a number, a boolean or a BigInt (an
  object receiver gives no fact). `same` is for method rows (`js = ".name"`) only; a row of any other
  `js` with it is a load error. `dict verify` checks the declared kind against Node's `typeof` of
  each recorded answer of a case whose body is the row's phrase (not a `program`, not a
  `"guard": false` case; a throw says nothing): `undefined`, `bigint`, an object or a function
  (never `null`) for `proto`, the receiver's `typeof` for `same`. A mismatch fails the row
  (`returns = "<kind>", but Node's answer <canon> is of typeof <t>`), and so does a row of one of
  these kinds no case checks. J105-LMF3: the kinds of 2.1 are checked the same way, `any` excepted
  (it claims nothing): `string`, `number`, `boolean` and `function` are Node's `typeof`; `array` is an array
  or a builtin iterator, which the runtime answers as a list; `match` is `null` or an array, and the
  row's cases must show one of each. A `program` that ends in `result = <phrase>;`, the phrase a site
  that chose the row, is a case of the phrase too, and a `{"type": <t>}` property says the kind. A
  `position = "statement"` row has no such case, as its answer is discarded: it says `"any"`.
- **X1 — numeric literal as `py`.** `py` may be a decimal or float literal (`"9007199254740991"`,
  `"3.141592653589793"`, `"-1"`) for a constant with `emit = "value"`: the site is the literal itself,
  no helper, no runtime bytes. Allowed only with `returns = "number"` (the site is a proven double:
  `is_num`, `is_double`, pure), and only a literal Python reads as the double JS holds: an integer
  within +-2^53 with no leading zero and not `-0`; a finite float that, when integral within
  +-2^53, is written as the integer instead (Python prints `2.0` where JS prints `2`). Any other
  literal is a load error naming the rule. A negative literal is written in parentheses
  (`(-9007199254740991)`), as the lowering writes `Number.MIN_SAFE_INTEGER`, so `(-1) ** 2` stays
  `1`. That the value equals Node's is the row's proof: each case compares the answer.
- **X2 — a negated number loanword as `py`** (J105-LM1b). `py = "-_JS_<NAME>"` with `emit = "value"` and
  `returns = "number"`: the constant is the loanword negated, written in parentheses as a negative literal
  is (`Number.NEGATIVE_INFINITY` is `(-_JS_INFINITY)`), so `** 2` binds to the whole. The runtime must
  define the loanword; that it holds a number, and that its negation is JS's value, is the row's proof.
  With any other `emit` or `returns` it is a load error.
- **C — class loanword.** `py` may name a runtime class `_Js<Name>` (`_Js[A-Z][A-Za-z0-9]*`:
  `_JsMap`, `_JsBigInt`) for an `emit = "call"` row at `position = "new"` or `"call"` (a statement
  included): the site calls the class with its arguments (`BigInt(5)` is `_JsBigInt(5)`,
  `new WeakSet(xs)` is `_JsWeakSet(xs)`), as a helper row calls its helper. The runtime must define
  the class (the "every py is defined" rule of 2.1 covers it); at any other position or `emit`, a class
  is a load error.
- **B — bound leading argument.** `bind = ["<python literal>", …]`: literals written before the
  call's arguments, after a method's receiver (`_js_node_stream_write(1, chunk)`,
  `_js_date_method(d, "getTime")`). Literals only: a numeric literal (`1`, `-2.5`), a double-quoted
  string exactly as the compiler writes one (`'"getTime"'` in TOML), `None`, `True`, `False`; they
  have no effect, so JS's left-to-right evaluation of the receiver and the arguments is kept, and
  they do not count toward `arity`. `bind` is allowed only on an `emit = "call"` row of a method, a
  static, a global or a `node:` export, and only with a `when` guard: an unguarded verified row hands
  its site to the lowering's own code for the phrase (`Pick::Base`, GE1), which writes the arguments
  only, so a bound row is always written by the dictionary (`lower/rows.rs` `write`). Any other use is
  a load error.
- **V — getter at value position.** `emit = "call"` with `position = "value"`: the row writes `py()`
  where the JS reads a value (`process.pid` is `_js_node_pid()`, `navigator.languages` is
  `_js_node_languages()`), for a global (`name`) or a namespace member (`Ns.name`) read and not
  called. The read passes no argument, so a verified row of this form has `arity = [0, 0]` (any other
  arity is a load error; a `refuse` row at a value read keeps its own).
  Its answer carries what `returns` says and is not pure (a getter may answer differently each
  time), as the lowering's own `process.pid` read is. GE1 already wrote such a row
  (`global.self.value`); LM0a adds the arity rule and the proof rows.

- **D — dotted paths** (J105-LM0b). `js = "Ns.a.b"`: a path of three names from a global `Ns`, called
  (`position = "call"` or `"statement"`) or read (`"value"`); `Ns.name` stays the two-name form and
  four names are a load error, as is `position = "new"` (no site of the lowering constructs a path).
  The row is asked for only where every link is written plainly (`Ns.a.b`, through parentheses and TS
  casts; no `?.`, no `["a"]`), `Ns` is unshadowed (no local, module binding, import or catch
  parameter of the name; a `const` alias of a builtin counts as the builtin, as for `Ns.name`: the site
  then reads the alias first, `(<alias>, <the row's text>)[1]`, J105-LM1b), and
  the host declares no `[[adapter]]` of any prefix: `Ns`, `Ns.a` or `Ns.a.b`. A host adapter of a
  prefix wins: the site is then lowered (or refused) as if the row did not exist. A
  path is asked for before the rows of its last name alone (`.b`). The lowering has no code of its
  own for a path's row, so an unguarded one is written by the dictionary too. `Ns` counts as a
  namespace of the dictionary (a nested block may not bind it), as for `Ns.name`. An arm of the
  lowering that stands before the rows in its function (`process.stdout.write(...)`,
  `Object.prototype.toString`) keeps its sites until its unit of job LM moves it.

- **P — property-read rows** (J105-LM0b). `js = ".k"` with `position = "value"`: a read `x.k` of any
  receiver, chosen by `when.receiver` as a method row is (`.length` of a proven string is
  `_js_str_len(x)`). The receiver is evaluated once, then the row writes `py(x)` (`py(x, <bind>)`
  with bound literals; `emit = "value"` evaluates the receiver and answers the loanword), so a
  verified row has `arity = [0, 0]` (V). Read rows and call rows of one name are apart: a call
  `x.k(...)` never sees a read row, nor a read a call row, so a read row changes no call site. Where
  no read row holds, the read is the lowering's own (`_js_get(x, "k")`, or its fast path), not a
  refusal: that read is JS's for every key. The site is the plain member read: `x?.k`, `x["k"]`, a
  destructured `{ k }` and the read inside `x.k += v` keep the lowering's code, as does every read an
  arm of the lowering before the rows answers (`this.k` of a class, `super.k`, a compiled class's
  static, a typed array's, a path's row (D)). A row with no `when.receiver` meets every receiver,
  `null`, `undefined` and a class instance with a member `k` included: its helper must answer for
  each as JS does, or refuse loudly. A receiver whose fact is optimistic proves nothing (section 3),
  and the answer then claims nothing either. A general row beside a typed one of its name needs no
  `protos` for its proof: `dict verify` generates for a read row only the receivers the row itself is
  selected for (J105-LM0c), and the typed row's proof has the others. The general row's `returns` is
  `"any"`, as an object may hold anything under the name.
  J105-LM4: the core's read rows are `.constructor`, `.size` and `.length` (any receiver, a proven
  string, a proven array: `len({x})`, T), named `method.<name>.value` and `method.<name>.<receiver>`; a
  host row takes the place of one by its id (4.3 rule 2) or narrows it (a host's `.length` row in the place of
  the general one leaves a proven string's and a proven array's to their own rows, 4.3 rule 3). Four phrases over them stay
  code, keyed by the row's id and written only where the core's own row answers (7.2):
  `x.constructor.name` (`_js_constructor_name`), `s.split(sep).length` (`_js_split_len`), `[...s].length` of a
  proven string (`len(s)`) and `.length` of a string whose UTF-16 view is hoisted (`len(<view>)`). With a host row in the place of a part, each
  part is written by its own row.

- **I — `returns = "index"`** (J105-LM0c). A number that is an integer index: `"number"` with the facts
  the lowering's `len_idx` adds (`is_int`, `is_idx`), so `.length` of a proven string written by a row
  is added, compared and used as an index as the lowering's own read is. The fact's bound is
  `types::IDX_MAX`, 0 to 2^52 (two indices then add up to at most 2^53, a double's exact integer), so
  that is what `dict verify` holds each recorded answer of the row's phrase to, as it does R1's
  kinds: `-0`, a fraction, a negative or a larger number, or an answer of another type fails the row
  (`returns = "index", but Node's answer <canon> is no integer from 0 to 2^52`). For `emit = "call"` rows
  only, and not with `protos = ["Date"]`. Only a site a row writes carries it: an unguarded row the
  lowering's own code writes (`Pick::Base`) is a `"number"` there.

- **O — operator rows** (J105-LM0c). `js = "op:<op>"` also for `instanceof`, `===`, `!==`, `??`, `&&`,
  `||`, `typeof`, `delete`, `unary-`, `~`, `!`, `<`, `<=`, `>`, `>=`, `+`, `-`, `*`, `/`, `%`, `&`, `|`,
  `^`, `<<`, `>>` and `>>>` (`**`, `==`, `!=`, `unary+`, `void` and `truthy` were rows before). Guard keys of
  section 3: `left`, `operand` and, for `instanceof`, `right`. The unit that adds an
  operator's site sets its flag in `OPERATORS` (`src/dictionary.rs`; `pick_op` asserts it): J105-LM5 did for
  `instanceof`, `typeof`, `delete`, `unary-` and `~`, and
  J105-LM5b for `===`, `!==`, `??`, `&&` and `||`, J105-LM10 for comparison, arithmetic and the bitwise operators
  (5.4e), J105-LM5d for `!`, the last one. Before its flag was set such a row in a host file was a load error (`the lowering consults only
  the operators ...`), as it was before, so that no host row is ignored in silence; a core row loads and
  fails `dict verify`, since no case selects it. An `op:instanceof` row with `when.right` says how its
  helper takes the right operand (J105-LM5c): `bind` is one word written after the left operand, the
  builtin's runtime class (`["_JsMap"]`: `_js_instanceof(x, _JsMap)`; the runtime must define it) or a
  Python literal, its name (`['"Set"']`: `_js_instanceof_builtin(x, "Set")`); without `bind` the helper
  takes the left operand only (`_js_is_date(x)`). A compiled class, and `Promise` in package mode, are
  the class and async models' (no row). A case of an `op:` row
  is `(a) <op> (b)`, `-(a)`, or `<op> (a)`; a row with `when.right` has the left operand only in `args`,
  and the right one is the global's name. An `op:delete` row's cases are all `program`s, none generated
  (its operand is a reference, not a value); that `&&`, `||` or `??` leaves its right operand unevaluated
  needs a `program` too.

- **R — what an answer is made of** (J105-LM8; owner ruling Q-LP-5). Three `returns` forms and one key say of
  a method's answer what its kind alone does not: the facts of its elements, on which `.join`, `.map`, a read
  or a loop after the call takes a fast path. All are for `emit = "call"` rows of a method's call.
  - `"same-as-receiver"`: **of an array**, an array whose every element is an element the receiver had before the
    call (`.sort`, `.slice`). Of any other receiver nothing is claimed (a URLSearchParams' `sort()` answers `undefined`).
  - `"element-of-receiver"`: **of a Map**, one of its values, or `undefined` (`.get`). Of any other receiver nothing
    is claimed; an array's element (`.pop`, `.at`) has no fact today, so the form does not say it.
  - `"array-of-string"`: an array with no hole whose every element is a string (`.split` of a string by a string).
    The row must guard its receiver as a `string`, since it claims this outright.
  - `fresh = true` (with the first or the last form): the answer is a new array that only the site holds: not the
    receiver, no part of it, not what another call answered. It is what lets a binding keep the facts of the
    elements (`Fact::own`), so `.sort`, which answers the receiver itself, must not say it.
  - `own_method = true`: whose answer it is (reviews J105-LMR3 B1, B2 and J105-LMR4 B2). In
    `{ split: () => ({ length: 'mine' }) }.split(',')` the object's own method answers, and what it likes. A helper
    either refuses such a receiver (its `returns` then holds of every answer it gives), or passes the answer on, and then
    the row says so: `.split`, `.includes` (each with its two-argument row), `.has`, `.delete`, `.toFixed`, `.toString`,
    `.keys`, `.values`, `.entries`. The site claims the `returns` only where the receiver is proven a string, number,
    boolean, BigInt, array, Map or Set, or `own`; elsewhere the answer is `any`. For `emit = "call"` rows of a method's call
    whose `returns` claims something and whose guard lets an object through; anything else is a load error.

  - `own_symbol = true` (J105-GF2): the pattern's own method may answer. `'a,b'.split({ [Symbol.split]: () => 9 })` is 9, and so
    are `.replace`, `.replaceAll` (`Symbol.replace`), `.search` and `.matchAll`. The key is the symbol itself, so only a file
    that reads it off `Symbol` or the global object, or makes a Proxy, can make one: `src/symbols.rs` asks the text of every
    file of the compile (and of the host's adapters). Where one can, the site claims the `returns` only of a pattern proven a
    primitive or written as a regex; elsewhere the claim stands. A pattern made by another compile that shares the runtime,
    or by a Python caller, is not seen: the site reads its answer as the type the row says, and may answer wrongly.
  - *Whose object it may be* (J105-LM8b): the proof is of the value, not of the compile set. That no file of a compile
    makes an own method of the name (or, for `- & | ^ << >> ~`, a BigInt) proves nothing of a value that comes from
    outside, and any caller of an exported function, another module or a Python one, can pass such an object or a
    BigInt in; a module's exports are its interface in every mode. So there is no fact of the whole compile here. A Map or a
    Set made by `new Map` / `new Set` of the builtin is proven wherever its binding is read: no property is ever
    written on one (the write is refused at run time), so it has no own method.
  - *An own method in a loop* (J105-LM8b, `src/lower/own_answers.rs`): where the site claims nothing, a loop of a
    function tells the usual case by one test in line and hands only the rest to the general helper: a truth test
    (`t is True or t is not False and _js_truthy(t)`; the last arm of `has`), `s.split(sep).length` and a `for`-of over
    `s.split(sep)` (`type(s) is str`), a `for`-of over `keys`, `values`, `entries` (`type(m) in _JS_FOR_OF_TYPES`), and,
    of an answer that is a number unless it is a BigInt, a sum and an order against an integer literal (`type(t) is
    int`). Each operand is read once, in the source's order. It proves nothing: the answer is `any` as before.

  A form names a receiver its row's `when.receiver` (and `protos`, where given) allows, or the row does not load.
  The facts are of the site a row writes, and of the lowering's own code for a row (`answered`,
  `src/lower/answers.rs`). A receiver that is optimistic proves nothing, and neither does a call that a compiled class's
  method of the name may answer (`_js_dispatch`): there the site claims nothing, whatever `returns` says.
  Not said by a row: that `x.push(v)`, `x.set(k, v)` and `x.add(v)` put `v` into `x` (`fill_fact`) is a fact of the
  receiver's **binding** after the call, met with what it held (it can only take facts away), and it needs the
  arguments' own facts; `returns` is about the answer. What `.map` gives is what
  its callback answers, which the row cannot know.
- **An operator that BigInts share** (J105-LM8; review J105-LMR4 B1). The rows of `-`, `*`, `/`, `%`, `&`, `|`, `^`, `<<`, `>>` and
  `~` on any operands say `returns = "any"`, since two BigInts answer a BigInt. The site claims a number only where one
  operand is proven no BigInt (a number, string, boolean, array, `null` or `undefined`): a BigInt beside it is a
  TypeError. `>>>` has no BigInt form and always answers a number. An object proves nothing, as its `valueOf` may answer a BigInt.

- **R3 — `narrows`** (J105-LM8). `narrows = { arg = 0, to = "array" }` on a predicate: where the call answers
  `true`, argument `arg` is of that type, and a binding tested by it is so in the branch. `to` is one of:
  - `"array"` (`Array.isArray`): the binding is an array. Read the other way too: a plain object is none, so the
    test is `false` in the branch `typeof x === 'object'` splits for a `dict`.
  - `"finite-number"` (`Number.isFinite`, `Number.isInteger`): a number that is finite, on top of what is proven of
    it (it may be an int past 2^53, so this alone does not prove `number`).
  - `"typeof"` (`op:typeof` only): where the answer equals a word, the operand is of the type the word names:
    `string`, `boolean`, `bigint`; a plain object answers `object`. No fact for `number`, whose value may be past 2^53.

  The first two are for an `emit = "call"` row of a call `Ns.name(...)` with `returns = "boolean"` whose
  arity requires the argument; anything else is a load error. The lowering asks the dictionary by the phrase
  (`Dictionary::narrows`), before a row is chosen: every row that may answer the call must say the same, or nothing is
  proven. So a host row in the place of one of these, without the key, narrows nothing; nor does a
  phrase whose namespace is shadowed or that a host `[[adapter]]` answers.

  `to = "array"` is a Python list, and `Array.isArray` is true of a Proxy of an array too (J105-LMR5 M1). Where no file
  of the compile can make a Proxy (`src/proxies.rs`: no text of a module, a host's adapter or a host's row names one) the
  site is the test `isinstance(x, list)`, which proves what it answers whoever calls the module; elsewhere it is the
  call of the helper, and proves nothing. A Proxy from outside such a compile is then no array, never an error of Python's.
- **T — templates** (J105-LM7; owner ruling Q-LP-1). `emit = "template"`: `py` is one text of the fixed
  list below (`src/dictionary/template.rs`; a new text is a compiler change, never data), written with
  the receiver at `{x}`, the first argument at `{0}` and the tuple of every argument at `{*}`, in parentheses where
  Python's precedence needs them. A row says in Python's own words (`len`, `in`, `.append`) what a
  helper says for any receiver, so it must be guarded by the receiver's type: a method row (`js = ".k"`)
  whose `when.receiver` lies within the template's type. **A guard of `when.args` types alone is a load
  error** (`Number.isFinite(x)`, `Array.isArray(x)`: open with the owner; the rule is in one place,
  `template::check`). The rest of the guard must prove what the words need, or the row does not load:
  the position, the number of arguments, and the arguments the text reads as strings or leaves out.

  | Template | `receiver` | position | arguments | also needed at the site |
  |---|---|---|---|---|
  | `len({x})` | `array` | `value` | none | |
  | `_JS_FROZEN and _js_frozen_write({x}, len({x})); {x}.append({0})` | `array` | `statement` | 1 | the receiver is a pure read (it is written more than once), and the items keep JS's order (below) |
  | `_JS_FROZEN and _js_frozen_write({x}, len({x})); {x}.extend({*})` | `array` | `statement` | 2 or more | as for one item |
  | `{0} in {x}` | `array` | `call` | a string | the receiver or the argument is a pure read, and neither changes the other (below: Python evaluates the argument first) |
  | `{x}.startswith({0})`, `{x}.endswith({0})` | `string` | `call` | a string | the argument is an ASCII literal (then a code point is a code unit). J105-MYC2: where the answer is kept, not only tested, `{0}` is written as a tuple of one, `x.startswith(("a",))`: the same boolean, and one in a module compiled with mypyc too (runtime-package.md, *Compiling a consumer with mypyc*) |
  | `{x}.{strip}({chars})` | `string` | `call` | any, the literal `""` | the first argument is a regex literal that takes a run of listed ASCII characters off an end: `/^[C]+/` is `lstrip`, `/[C]+$/` is `rstrip`, `/^[C]+\|[C]+$/g` is `strip` |
  | `_js_b_format({x}, "b")`, `"o"`, `"d"`, `"x"` | `index` | `call` | the literal `2`, `8`, `10`, `16` | |
  | `ord({x})` | `string` | `call` | the literal `0` | the receiver is the `const` of a for-of over a proven string (one code point) |
  | `(ord({x}) if len({x}) == 1 else _js_m_codePointAt({x}, 0))` | `string` | `call` | the literal `0` | the receiver is a name |

  **A template keeps JS's evaluation order** (J105-LMF2, `src/lower/order.rs`): JS evaluates the receiver,
  then each argument, once, and only then does the method's work. An operand is *quiet* where evaluating it
  runs no code and cannot throw (a pure read, literals, names, arrays and plain objects written of them), and
  *fixed* where it is a literal or a binding nothing assigns after its declaration. A name that may be read in its
  dead zone is neither (J105-LMX1, `src/lower/dead_zone.rs`): one that stands before its declaration, one in a
  function made before a local's declaration ends, and one in module code that may run before the module's (4.3).
  - `push` tests the array before the items stand in its text. Quiet items are written there. Any other
    item may freeze the array, throw, or have an effect a frozen array must not lose: where the receiver is
    fixed the items are bound first (`_js_v1 = f()`, or the tuple of them, on the line before), else the row
    does not hold and `method.push.array` writes the site. The guarded store of a loop (`hot_stmt`) does the
    same. An item that holds a name in its dead zone (`z`, `[z]`, `{ z }`, `z + 1`, `z.length`) is so bound first, and
    throws there: a name the same function reads before its declaration is written as the throw (`_js_tdz("z")`),
    wherever it stands; a module's is its `NameError` (`_JS_TDZ_NAMES`). A local that a function may read or
    write before its declaration has run starts as the TDZ mark, and that function asks for it (`_js_tdz_read`;
    J105-LMX2). A parameter is in its dead zone until its own default has run.
  - `{0} in {x}` is written where both operands are quiet or one of them is fixed.

  A new template that writes an operand twice, or in another order than JS, needs the same test, and a hand
  case whose other operand mutates, freezes or reassigns it.

  "Also needed at the site" is recognition, not a guard key: it reads the shape of the operands, which
  `when` cannot say. Where it does not hold, the row does not hold, and the next less specific row (at
  last the general one) writes the site. A hand case must select its row, as for any row; a generated
  case whose operands lack the shape is answered by another row of the phrase, and its answer is still
  compared with Node's. The hand `program`s of a template row with `returns = "index"` answer the phrase
  itself, and are checked as its other cases are.

- **K — a builtin named as a callback** (J105-LM1b). `as_callback = "<helper>"` on the call row of a global:
  where the unshadowed global is named in a callback slot (`xs.map(String)`, `xs.map(parseInt)`), the site
  is `lambda _js_a0=_JS_UNDEFINED, ..., *_: <helper>(_js_a0, ...)` with as many parameters as the row's
  `arity` has at most. So the builtin gets the callback's arguments JS gives it and no others: `parseInt`
  reads the index as its radix, `Number` never sees it. The helper is named apart from `py` because the
  two calls may differ: `String(x)` written as a call is `_js_str` (ToString), and `String` called with a
  symbol answers its description (`_js_fx_string`). A global with no such row is handed over as its value
  object (`global.<name>.value`: `xs.map(encodeURIComponent)`), and a `const` alias of any builtin is too.
  The row that answers is the one that holds (section 3) for a call with three arguments nothing is proven
  of (the value, the index, the array), so a guard on a type or a literal never holds there. The key is
  allowed only on a `status = "verified"`, `emit = "call"` row whose `js` is a global (`name`), at
  `position = "call"`, with no `when.args` or `when.literal`, and with a maximum arity of 1 or more (not
  `"inf"`); anything else is a load error. A host row that takes the place of a core row with the key
  should name its own; if it does not, its `py` is called the same way. If it is `status = "refuse"`, the
  callback is refused with its `why`. `dict verify` generates the callback cases of a row that names the key
  (5.2): `[v, v, v].map(G)` for every hard value and a symbol, then `filter`, `find`, `some`, `every`,
  `flatMap`, `Array.from(xs, G)` and `reduce`, which pass other arguments. Each must select the row, and at
  least one must match Node, or the row fails.

- **M — an object's own method of the name** (J105-LMF6). `own_args = [min, max]` on a method's row: given a plain
  object that has a property of the row's name itself, the helper calls that property's function with every
  argument, for `min` to `max` of them; `[]`: with no count does it. JS looks a name up on the receiver first,
  so `{ toString(k) { ... } }.toString(16)` runs the object's function with 16, and a helper that calls it with
  none answers wrongly with no error. Where an object of the compile may declare the name (`subset.md`, "an object
  of the compile may declare itself"), a call with a count outside the range, or with a spread that may reach one,
  asks its receiver at run time and calls a plain object's property itself; a call within it is written as ever.
  A class's accessor of the name is asked for whatever the row says: no helper runs one.
  It is another thing than `own_method` (2.7, R): that key says that the own method's *answer* comes back, so what the site may
  claim of it; this one says which *arguments* the own method is given, so whether the site may call the helper at all. Neither follows
  from the other: `.has` has both, `.toString` passes the answer on but only of a call without arguments, `.hasOwnProperty`
  claims no type and hands nothing on.
  A core row without the key says its `arity`, and a test calls each core helper on such an object with
  each count (`tests/lm_object_methods.rs`): the own function gets exactly those arguments, or the call raises.
  A host row without it is taken to do as the core's row of the same `js` says (the one that calls the same `py`, else
  the one it replaces, else the first), or, for a method the core has no row of, to hand on every call of its `arity`.
  A host whose helper differs there says so.
  `dict verify` calls a host row's helper so too, and a claim it breaks fails the row (J105-LMF6b), one the row took from
  the core's as well. The key is allowed only on a `status = "verified"`, `emit = "call"` row whose
  `js` is a method (`.name`), not at `position = "value"`, whose `when.receiver` (if any) admits a plain object,
  and the range lies within `arity`; anything else is a load error.

- **Fast forms** (J105-LM7). The core rows of `.push`, `.includes`, `.indexOf`, `.join`, `.slice`,
  `.replace`, `.split`, `.startsWith`, `.endsWith`, `.toString` and `.codePointAt` with a `when.receiver` type say
  what the phrase's general row means, in fewer steps, for a receiver proven that type (`emit =
  "template"`, or `"call"` of a narrower helper). They are asked for where the general row holds, once
  the lowering has lowered the operands its own way (`fast_method`), so they do not make the phrase a
  typed one (section 4.3): a site whose receiver is unproven compiles as if they did not exist. A site
  records both rows. A host row of such a phrase is held against the general row only (4.3 rule 3), and
  where it holds it is taken before any fast form; a phrase with a typed host row uses no fast form.

Measured at the end of LM0a (`tests/lw_schema.rs`): each form's host rows pass their proofs, and the
rows that restate a meaning the lowering already writes (`BigInt(<int>)` as `_JsBigInt(5)`,
`d.getTime()` as `_js_date_method(d, "getTime")`, `Array.prototype` as
`_js_builtin_prototype("Array")`) write the lowering's own bytes. The units LM1 to LM10 move the
lowering's meanings into core rows of these forms.

---

## 3. The FIXED guard vocabulary

A guard (`when`) is a conjunction of the keys below and nothing else. Every key is optional. Each key
reads a fact the compiler already proves; adding a key, or a type, is a compiler change (it needs a
`Fact` in `src/types.rs` first), never a data change.

| Key | Value | Holds when |
|---|---|---|
| `receiver` | a type name (table below) | method rows only: the receiver is proven that type |
| `args` | array of type names | argument `i` is proven `args[i]`; arguments past the list are unconstrained; for `op:` rows, `[left, right]` (unary operators: `[operand]`) |
| `arity` | `[min, max]` (`max` may be `"inf"`) | the site passes between `min` and `max` arguments (selects between rows; the row's own `arity` says what it accepts) |
| `literal` | array of `{ arg = i, kind = K, value = V }`, `kind` one of `"string"`, `"number"`, `"boolean"`, `"null"`; `value` optional | argument `i` is written as a literal of that kind (after parentheses and TS casts are stripped) and, if `value` is given, equals it exactly (numbers as doubles: `-0` is not `0`; strings by code unit; a lone surrogate cannot be written in TOML, so cannot be a literal guard) |
| `position` | `"call"` \| `"statement"` \| `"value"` \| `"new"` | `call`: the phrase is called (`F(...)`, `x.m(...)`), including as a statement; `statement`: called and its answer discarded (the lowering's `as_statement`); `value`: read and not called (`const g = Math.abs`, a callback by name; a property read `x.k` for a `.k` row, 2.7 P); `new`: `new F(...)`. Default for `.name`, `Ns.name` and global rows: `call`. `op:` rows take no `position`. |
| `spread` | `false` | no argument is a spread (`f(...xs)`) |
| `left` | a type name | J105-LM0c (2.7, O): rows of a binary operator only: the left operand is proven that type (`args[0]`; not beside `args`) |
| `operand` | a type name | J105-LM0c: rows of a unary operator only: the operand is proven that type (`args[0]`; not beside `args`) |
| `right` | the name of a global | J105-LM0c: `op:instanceof` rows only: the right operand is that global, unshadowed (or a `const` alias of the builtin), and no host adapter's; two different names are disjoint; `args` beside it names the left operand only |

**Type names and the `types.rs` facts they read** (`src/types.rs`, `struct Fact`):

| Type | Fact | Implies |
|---|---|---|
| `string` | `str_` (`type(v) is str`) | |
| `number` | `num` (an `int`/`float` a double holds exactly) | |
| `float` | `f64` (`type(v) is float`) | `number` |
| `int` | `int_` (`type(v) is int`, within ±2^53) | `number` |
| `index` | `idx` (`int` in 0..2^52) | `int` |
| `finite-number` | `num` and `finite` | `number` |
| `boolean` | `bool_` | |
| `bigint` | `bigint` (`isinstance(v, _JsBigInt)`) | |
| `array` | `list` | |
| `map` | `map` (`type(v) is _JsMap`) | |
| `object` | `dict_` (a plain object) | |
| `match` | `match_` (`None` or a match array) | overlaps `null` |
| `null` | `is_null` | |
| `undefined` | `is_undef` | |
| `defined` | `no_null` and `no_undef` | |
| `any` | (nothing) | |

Any two types are disjoint except along these implications (and `match` overlaps `null`). Correction
(J105-DX2): read literally, that sentence makes `finite-number` disjoint from `float` and `int`, and
`defined` disjoint from `string`, although a finite float, an int and a string are values of both, so two
rows guarded so would both apply at one site with no load error. The loader therefore reads each type as
the set of values it holds: `implies` is set inclusion and `overlap` a common value. On top of the
implications above this adds: `int` and `index` imply `finite-number`; `finite-number` overlaps `float`;
every type except `null`, `undefined`, `match` and `any` implies `defined`, and `match` overlaps it.
`own`, `tuple`, `elem`, `nn`
and `top` are NOT guard facts: they are shape and ownership facts the fast paths use, and those paths
stay code. A value whose fact is still optimistic (`top`, a fixed-point round that has not proven it)
never satisfies a type guard, so the less specific row is taken, exactly as the lowering's `optimistic`
branch does today (`lower.rs` method dispatch: `receiver.top || args.iter().any(|a| a.top)`).

Guards are evaluated after the arguments' facts are known; a guard never changes the order in which the
receiver and the arguments are evaluated (left to right, as in JS).

**Not allowed, ever:**

- an expression of any kind (no `version("x") >= ...`, no `typeof`, no comparison, no `and`/`or`/`not`
  beyond the implicit conjunction, no code strings);
- a reference to another row (no "unless row X applies"): precedence is the loader's job (section 4.3);
- a version predicate in a core row (core rows are versioned with crabpot itself; community rows are keyed
  by an npm semver range on the FILE, never inside `when`);
- anything about the host: a file path, a variable's name, an environment variable, the platform, the
  Python or Node version.

**Why.** Research lesson 3: Nuitka's package configuration is keyed and versioned like this, and even
there an expression language crept into the "data" (`when:` is a Python expression, some rows embed code
strings). Lesson 2: almost no catalogue verifies behaviour; a fixed vocabulary is what makes proofs
possible: the generator (5.2) can enumerate hard values for each guard type, and two guards' overlap is
decidable, so an ambiguity is a load error (section 4.3) and never a surprise at a call site.

---

## 4. Layers and precedence

### 4.1 The three layers

| Layer | Where | Versioned by | Proof | In 0.2.0 |
|---|---|---|---|---|
| **core** | `dictionary/**/*.toml` in the crabpot repository, embedded in the binary with `include_str!` (a list in `src/dictionary.rs`; a test checks every file under `dictionary/` is listed) | crabpot's own version; the binary embeds the sha256 of the files | `dictionary/proofs/<id>.jsonl` + Node's recorded answers `<id>.node.jsonl` (not embedded) | yes |
| **community** | a separate repository (`crabpot-dictionary`), pinned by commit SHA, `npm/<package>/<semver-range>.toml` + proofs | the package's npm version: a file applies to an import of `<package>` whose resolved `package.json` version satisfies its range; two files matching one version are a load error | that repository's CI runs `crabpot dict verify` against the npm tarball at the lowest and the highest published version in the range | NO: contract only, built after 0.2.0 |
| **host** | the project's `--config` TOML: `[[meaning]]` rows (this schema; `proof` relative to the config file) and the existing `[[adapter]]` rows, which gain `proof` and `node` | the project | `crabpot dict verify --config FILE` (section 5.4) | yes (DX4) |

Rows are meanings; adapters are the seam for code crabpot does not compile (`docs/compiler/adapters.md`).
They meet at two points:

1. An `[[adapter]]` row for an import of a module crabpot does not compile (`node:fs`'s `existsSync`)
   keeps today's contract: a `why`, "the consumer owns adapter correctness". It may now carry
   `proof = "file.jsonl"` (and `node`); with one, `dict verify` runs it and a failing proof is a load
   error. Without one it loads as before; it is not a dictionary row.
2. An `[[adapter]]` row for a GLOBAL (no `module`) that a core or community row also means
   (`process.env`, `Date`, `Buffer.from`, ...) IS a dictionary row of the host layer: it needs
   `override = true` and a passing proof, like any host row replacing a core one. MEASURED consequence:
   bantamkit's host file at 7a760ea6 has 320 adapter rows, 12 of them globals (`TextDecoder`, `Date`,
   `process.env`, `Buffer.from`, `Buffer.concat`, `Buffer.alloc`, `process.env.all`, `process.pid`,
   `Buffer.byteLength`, `performance.now`, `process.cwd`, `Buffer.allocUnsafe`;
   `J105-DX1-scripts/bantamkit_globals.sh`). Each that a 0.2.0 core row comes to cover (VR's `process.env`,
   DT's `Date`, VR3's typed arrays) must either be dropped in favour of the core row or gain
   `override = true` + a proof when bantamkit switches (Phase 2 job S). No such overlap exists at
   c99a814 (none of the 12 is a core row then); J105-BY1 made `Buffer.from`, `Buffer.alloc` and
   `Buffer.allocUnsafe` core rows (see the dotted-function rule below). **A global adapter of `kind = "class"` is outside this
   rule** (owner ruling 2026-12-22, J105-DT1's `src/host.rs` change): the lowering selects a global class
   adapter at `new X(...)` before any `position = "new"` core row of `X` and never at a call, and a class
   carries no proof, so `override = true` and a proof apply only to function and constant adapters. A host
   `Date` class adapter keeps the meaning it had before the core layer gained `global.Date.new`.
   **A dotted global function adapter (`Obj.method`) without `override` keeps loading too** (owner ruling
   2026-12-22 Q-BY-1 (a); J105-BYX's `src/host.rs` change, on the DT1 precedent): that
   overlap exists since J105-BY1 (`buffer.from`, `buffer.alloc`, `buffer.allocUnsafe` against bantamkit's
   `Buffer.from`, `Buffer.alloc`, `Buffer.allocUnsafe` at 7a760ea6). The lowering selects such an adapter at
   a call before any core row of that name (`static_call` consults adapters first), so the core helper never
   runs where the host's adapter is meant and the host's output does not move (G6). Job S adds
   `override = true` + a proof when bantamkit's host file moves, or drops the adapter. `override = true`
   still needs its proof; a bare-name or constant global adapter that a core row means still stops at load
   (test `a_dotted_global_function_adapter_keeps_loading_and_wins_the_call`).

### 4.2 Community layer contract (after 0.2.0)

`js` uses `npm:<package>/<export>` or `npm:<package>/<export>.<member>`; the file's path carries the
semver range; rows follow this schema and the load rule; the default for a pure-JS package stays
"compile it" (whole-program closure), and a community row is meant for a package that cannot be compiled
(native code). Mapping an npm package to some Python library swaps one library's semantics for another's,
so it carries the same proof burden as any row. Nothing of this layer is built in 0.2.0.

### 4.3 Precedence and conflicts

Order: **host > community > core.** The loader builds the effective dictionary once per compile and
refuses (exit 2, nothing written) on any of these, naming both rows:

1. **Same `id` twice in one layer**: `crabpot: dictionary: <file>: row <id> is declared twice (<file a>, <file b>)`.
2. **Replacing a lower layer's row** (same `id` in a higher layer) without `override = true` and a `proof`:
   `crabpot: dictionary: <file>: row <id> replaces the <layer> row <id> without override = true and a proof`.
3. **Shadowing across layers**: a higher-layer row with another `id`, the same `js`, and a guard that
   overlaps a lower-layer row's, without `override = true`, or with a guard less specific than the row it
   shadows: `crabpot: dictionary: <file>: row <id> overlaps the <layer> row <id2> (both apply to <js> <guard>): set override = true with a more specific guard, or narrow it`.
   J105-LMF1: a row that replaces a core row by its id (rule 2) stands where that row stood, so a core row
   of the phrase more specific than both is no conflict: **the narrower core sibling keeps answering
   its own guard**. A host's `op.unary-minus` answers `-x` except of a proven BigInt, which stays
   `op.unary-minus.bigint`'s; a host's `global.Float64Array.new` leaves the refusal of two
   arguments (`global.Float64Array.new.many`); a host's `method.includes` leaves `x.includes(v, i)`. A host that means every
   site of the phrase replaces each row.
4. **Ambiguity within a layer**: two rows with the same `js` whose guards overlap and neither is more
   specific: `crabpot: dictionary: <file>: rows <id> and <id2> both apply to <js> <guard> (make one guard more specific)`.
5. Schema errors (unknown key, wrong type, a `py` that is not a helper or loanword name the runtime
   defines, `emit = "value"` without literal guards, `emit = "binop"` without proven operand types, an
   `override` in core, a `npm:`/`node:` row in 0.2.0): `crabpot: dictionary: <file>: row <id>: <what>`.
6. The load rule (section 6).

**Specificity.** Guard A is more specific than B when every constraint of B is implied by A's (section 3's
implications; a literal implies its kind's type; `statement` implies `call`; an `arity` range inside
another; a missing key is the weakest constraint) and A has at least one constraint B lacks. Two guards
overlap unless some key makes them disjoint (disjoint types, disjoint arity ranges, two different literal
values, different positions). Both questions are decidable on the fixed vocabulary.

**Selection at a site.** Among the rows for the site's `js` whose guard holds, the most specific is
taken (rules 3 and 4 guarantee there is exactly one); with none, the site is refused as today (section 7.3).

**Code that writes a row's meaning in its own words** (J105-LMF1; the phrases of 7.2, the inline forms of an
operator) does so only where the core's own verified row answers (`Meaning::is_cores_own`). An id does not say
that: a host row may have it. With a host row in a part's place, a `refuse` row refuses the site with its text,
a verified row's helper is written, and its `warn` is printed. Where the parts can be written apart, each asks
its own rows. Four phrases ask the host's row themselves: `Object.prototype.hasOwnProperty.call(o, k)` of
a proven string or number `k` gives `object.hasOwn`'s helper `(o, k)`; `BigInt(Math.trunc(y))` of a proven finite float
gives the row of `BigInt` of an integer `int(y)`; the sleep on a fresh buffer gives `atomics.wait.sleep`'s helper the
timeout alone; `new Date().toISOString()` reads the clock of `date.now`'s helper, or is refused by it.

**A builtin through its `const` alias** (`const M = Map`; J105-FM4, J105-LMF4). The rows of the builtin answer the
site, and their text does not mention the alias. A site that may run before a module-level alias is bound (its
dead zone) therefore reads the alias too, where JS reads it: `(M, <new M(x)>)[1]`, `(<x>, M)[0]` for the left side of
`instanceof`. "May run before" is read from the module's text (`src/lower/dead_zone.rs`): the code above the declaration,
and every function or class it names; in an ordered import cycle all of them. Any other site keeps the row's text.
The module's `_JS_TDZ_NAMES` makes the `NameError` Node's `ReferenceError`; J105-LMX1: so it does for every module-level
`const` and class a site may read early, not an alias's only.

### 4.4 K2's facade rows (Q6 = yes)

K2's uncommitted work adds `[[facade]]` host rows (61 compiler lines in `adapters.rs` / `host.rs` /
`lower.rs`, bantamkit `.shiftwork/briefs-job105/PLAN.md` section 3). Under Q6 a K2a unit commits K2's work
as it is and exports the compiler hunk to `.shiftwork/briefs-job105/`; this spec reads nothing from that
worktree. The facade rows join the **host layer** as a third host-row kind beside `[[meaning]]` and
`[[adapter]]`, under the same rules: unique `id`, a `why`, precedence host > community > core, and, where
a facade row means what a core or community row means, `override = true` with a proof. **The exact syntax
and semantics of `[[facade]]` are fixed by DX4 from K2a's patch**; DX4 adds them to this section.

**Fixed by J105-DX4** from K2a's patch (bantamkit `.shiftwork/briefs-job105/J105-K2a-facade.patch`,
ported in `src/host.rs` `FileFacade`, `src/adapters.rs` `AdapterTable::facade`, `src/lower.rs`
`import` and `class_keys`; `tests/host.rs`):

```toml
[[facade]]
module = "src/pathfacade.ts"   # a module of the host's own, not compiled: the end of its resolved path
of     = "node:path"           # the module whose [[adapter]] rows it stands for
why    = "every export of pathfacade.ts is the node:path function of the same name"
```

- Keys: exactly `module`, `of`, `why`, all required (an unknown key is a load error).
- Meaning: an import from a module whose resolved path ends with `module` (at a path component,
  `host::path_ends`), named or `import * as`, is an import from `of`: its names are `of`'s
  adapter rows, and a class imported through it is `of`'s class. A facade row writes no code of its
  own, so what a module importing the facade compiles to is exactly what it compiles to importing
  `of`.
- Load errors (label `facade <module> of <of>`): `<label>: no why; every row says why it is
  faithful`; `<label>: declared twice` (one `module` twice: a facade's identity is its `module`,
  it has no `id`); `<label>: no adapter row of <of>` (the same file has no `[[adapter]]` row whose
  `module` is `of`).
- Under the host-layer rules: a facade is not a `[[meaning]]` row and adds no behaviour (no Python
  of its own), so it needs no proof and no stamp; the rows it re-points to keep their own contract
  (an `[[adapter]]` row, with or without a proof, 4.1). It can never mean what a core row means: a
  core row has no module (`node:` / `npm:` rows are load errors in 0.2.0), so `of` names a module
  with adapter rows or the facade is refused; `override` is therefore not one of its keys. The
  "unique `id`" of the sentence above is, for a facade, its unique `module`.

---

## 5. Proof and `crabpot dict verify`

### 5.1 The proof file

`proofs/<id>.jsonl`: one JSON object per line, one case each. Hand-written cases come first; the generator
(5.2) adds the hard values at verify time (they are not written into the file).

| Key | Meaning |
|---|---|
| `id` | the case's name, unique in the file |
| `receiver` | method rows: the receiver value |
| `args` | the argument values (JSON, with the typed encoding below) |
| `program` | instead of `receiver`/`args`: a short TypeScript body that sets `result` (for context rows: a literal guard, a position, an operator in a test) |
| `expect` | optional: `"refused"` = the Python side must stop loudly (crabpot's `... is outside the subset` TypeError) where Node answers; any other outcome fails the case |
| `property` | for nondeterministic rows only, instead of comparing values (5.3) |
| `note` | free text (where the case comes from) |
| `at` | optional, with `program` (J105-LMF3): the site the case is about, by the text that starts there, written once in the program. Without it the case is about every site of the row's phrase in the program (5.4d) |
| `tz` | optional (J105-DT1): the time zone the case runs in, an IANA name such as `America/New_York`; Node and both Python runs get `TZ` set to it. Without it a case runs in `UTC`, as every case did before. Cases of one row that name different zones are run once per zone (one Node and two Python processes each) and each case keeps its own zone's answer; the recording holds that answer under the case's id |

Values that JSON cannot say are written in the **typed encoding** of the corpus harness
(`scripts/corpus/`, job CG2): `{"$": "-0"}`, `{"$": "NaN"}`, `{"$": "Infinity"}`, `{"$": "-Infinity"}`,
`{"$": "undefined"}`, `{"$": "bigint", "v": "123"}`, `{"$": "units", "v": [55296]}` (a string by UTF-16
code units, for lone surrogates), `{"$": "hole"}` (an array hole). If CG2's encoding lacks one of these,
DX3 adds it THERE, never a second encoding.

Node's answers are recorded beside the proof as `proofs/<id>.node.jsonl` (first line
`{"node": "26.13.0", "flags": [...]}`, then one canonical answer per case, hand-written and generated),
regenerated only by `crabpot dict verify --record-node` and reviewed as a diff.

Example (`proofs/math.round.jsonl`, abridged):

```json
{"id": "half-neg", "args": [-0.5], "note": "research V1: Node -0"}
{"id": "half-pos", "args": [2.5], "note": "research V1: Node 3, Python round() 2"}
{"id": "neg-zero", "args": [{"$": "-0"}]}
{"id": "string-arg", "args": ["2.5"], "note": "ToNumber"}
{"id": "huge", "args": [1e21]}
```

### 5.2 The generator's hard values

For every verified row the generator adds cases from the declared types (the `when.receiver` /
`when.args` types; for an unguarded argument, `any`; for a method row's receiver, each type in
`protos`, else `any`). One argument varies at a time over its hard values, the others held at an ordinary
value of their type (the first entry below); every required argument varies, an optional one up to the
third (J105-LM2b); the order is fixed (no randomness); at most 64 generated
cases per row (ESTIMATE: enough for every list below with one varying argument).
A row with `as_callback` gets its callback cases beside these (J105-LM1b, 2.7 K).

| Declared type | Hard values (always included) |
|---|---|
| `number` (and `float`, `finite-number` minus the non-finite ones, `int`/`index` minus the non-integers and out-of-range ones) | `1`, `0`, `-0`, `0.5`, `-0.5`, `2.5`, `-1`, `NaN`, `Infinity`, `-Infinity`, `2^53-1`, `2^53+1` (written `9007199254740993`, which JS reads as 2^53), `-(2^53-1)`, `1e21`, `5e-324` |
| `string` | `'abc'`, `''`, `'😄'` (astral: two units), `'\ud800'` (lone lead surrogate), `'\udc00'` (lone trail), `' \t\n\u00a0\ufeff'` (JS whitespace), `'ß'` |
| `boolean` | `true`, `false` |
| `array` | `[1, 2, 3]`, `[]`, `[undefined]`, `[1, <hole>, 3]` |
| `object` | `{a: 1}`, `{}` |
| `bigint` | `1n`, `0n`, `-1n`, `2n**64n` |
| `any` | one of each above (the first two of each), `undefined`, `null`, `[]`, `{}` |

### 5.3 How one row is verified

For each case (hand-written, then generated):

1. **Program.** One tiny TypeScript module per case (cases of one row are batched as functions of ONE
   module, each called in its own `try`, so a row costs one Node and two Python processes): the row's
   `js` applied to the case's receiver and arguments (or the case's `program`), at the position the guard
   names, the answer or the caught error printed through the canonicaliser.
2. **Node.** Node 26.13.0 runs the TypeScript directly (type stripping, `process.features.typescript` is
   `"strip"` on 26.13.0, MEASURED) with the row's `node_flags`. Another Node version is exit 2.
3. **Python.** `crabpot` compiles the same module; the interpreter of `CRABPOT_PYTHON` (the gate's 3.12.13;
   the corpus gate also runs 3.15.2) runs it twice, `PYTHONHASHSEED=0` and `PYTHONHASHSEED=4242`. The two
   outputs must be equal, or the case fails (`seed-dependent`).
4. **Canonical typed compare**, with the SAME canonicaliser as the corpus harness (`scripts/corpus/`,
   job CG2): `-0` vs `0`, `NaN`, `±Infinity`, `undefined` vs `null`, int vs float printing, lone
   surrogates, holes, and exceptions as class + message all count. DX3 embeds the canonicaliser's two
   driver files in the binary (`include_str!`) so an installed `crabpot` verifies host rows without a
   checkout; a test checks the embedded copies equal `scripts/corpus/`'s. J105-LM2b: the drivers write
   the answers to a file the plan names (`"answers"`), not to stdout, so a case may write to stdout
   itself. J105-LMF3: what a case writes to stdout and to stderr is part of its answer, compared byte for
   byte and recorded (`"stdout"`, `"stderr"`, where it wrote something); a property case's is not.
   Node's own warnings are off (`NODE_NO_WARNINGS`); Python's stay on, so compiled text that Python warns of
   (`1 is None`) is a mismatch.
5. **Verdict per case:** `match` (equal); `refused` (Python stopped with crabpot's `outside the subset`
   TypeError: loud, so allowed for generated cases and for cases marked `"expect": "refused"`);
   `mismatch` (anything else, including a Python answer where Node throws or the reverse).

**A row passes** when it has no `mismatch` and no `seed-dependent` case, every hand-written case without
`expect` is a `match`, and it has at least 5 hand-written cases with at least one per type in `protos`.
J105-LMF3: only a case that chose the row counts toward the 5 (not a `"guard": false` one, nor one refused
at compile time), and some case must be compiled to the row's own `py` (the lowering has code of its own for
some phrases, which would prove nothing of a wrong `py`; `_js_is_array`, written inline, is excepted).

**What an answer is made of, and what a predicate proves** (J105-LM8, `src/dictverify/facts.rs`). A canonical text shows
neither whose elements an array holds nor whether it is new, so a row that says so (2.7, R) gets cases that ask:
`gen.claim.<k>`, the call on receivers the claim is about (arrays of numbers, strings, a mix, none, a hole; Maps with
`null` and `undefined` among their values; strings), with `result` whether the claim holds (each element of the
answer was one of the receiver's before the call; with `fresh`, the answer is not the receiver, nor a part of it,
nor what the same call answers again). Node must answer `true` or throw (a throw claims nothing), Python the same
or refuse, and at least one must be `true` on both sides. A callback gets answers that are no element of a receiver, so
`.map` is told from `.sort`. J105-LMX2: `returns = "match"` is asked for the `index` a match has and the list of a `/g`
regex has not; an operator's row without a guard that says a number is asked of two BigInts nothing proves. A row with `narrows` gets `gen.narrow.<k>`: the predicate of every hard value of every
type, a function, a Uint8Array, a Set. Where Node answers `true` (of `op:typeof`, a word), the value's own class must be the
declared one; hand cases with `args` are held to it too, and some case must show it. A row with `own_symbol`
must have a program that ends in the phrase with an argument whose own symbol method answers another type. A row with `own_method` must have a
program that ends in the phrase on an object whose own method answers another type; without the key that case fails
the row's `returns`, and a test (`tests/lm_facts.rs`) asks each method row's helper whether it passes such an answer on.
A mismatch fails the row:
`returns = "same-as-receiver", fresh = true, but Node answers false where the claim holds with true`,
`narrows to "array", but Node's answer true is of an argument that is not an array`. A row that
  narrows to an array is also used on a Proxy of one (`gen.narrow.proxy`: its length, a spread, a `for`-of, `push`).

**Nondeterministic rows** (`Math.random`, `Date.now`, `crypto.getRandomValues`) compare properties, not
values: `"property"` is one of a fixed list, each checked on Node's and on Python's answers over
`repeat` runs (default 100): `{"type": "number"}` (the canonical type tag), `{"range": [0, 1]}`
(`lo <= v < hi`), `{"integer": true}`, `{"length": n}`, `{"units-in": "<alphabet>"}`,
`{"near-wall-clock-ms": 1000}` (within that many ms of the time the run took, its
start to its end), `{"distinct": true}`. Both sides
must satisfy every listed property; Node's values are not recorded.

### 5.4 The command

```
crabpot dict verify [--row ID]... [--config FILE] [--core] [--record-node]
                    [--node PATH] [--python PATH] [--jobs N] [--json FILE]
crabpot dict verify --mutate FILE|ROW|all [--mutate ...] [--jobs N]      (5.7)
```

- Default: every core row (from a crabpot checkout: `dictionary/` below the current directory or
  `--dictionary DIR`; the checkout's files must hash to what the binary embeds, else exit 2) and, with
  `--config`, every host row and every `[[adapter]]` row with a `proof`. `[[names]]` lists are verified
  too (5.6).
- `--node` / `CRABPOT_NODE` (default `node`), `--python` / `CRABPOT_PYTHON` (default `python3`).
- Output: one line per row, `ok <id> <n> cases (<m> match, <r> refused)` or
  `FAIL <id> <case>: <reason>` followed by `  node:   <canonical>` / `  python: <canonical>`; a last
  line `dict verify: <k> rows, <f> failed`. `--json` writes the same as data.
- **Exit codes:** `0` every selected row passes; `1` at least one row fails (a mismatch, a seed-dependent
  case, a hand case not matching, too few cases, a missing proof file); `2` usage, configuration, schema,
  I/O, a Node that is not 26.13.0, a Python that cannot run, or a checkout that does not match the binary.
- `--record-node` rewrites `<id>.node.jsonl` from a live Node run (never in CI; a diff to review).
- **Host stamps.** For each passing host row `dict verify --config` writes `<proof>.verified`: the sha256
  of the row's canonical TOML, of the proof file, of crabpot's version and runtime sha256, and the
  verdict. A compile loads a host row only if its stamp matches (section 6), so a compile never runs Node.

### 5.4a What J105-DX3a built, and where it chose (section 5.1 to 5.4)

`src/dictverify.rs`. Everything here follows 5.1 to 5.4; where the text left a choice, this is it.

- **Recording lines** (`<id>.node.jsonl`): `{"node": "26.13.0", "flags": [...]}`, then `{"id": <case id>, "canon": <canonical text>}`
  per case, hand-written first, then the generated ones (`gen.recv.<k>`, `gen.arg<p>.<k>`, `gen.min-arity`); a property case is
  `{"id": ..., "property": true}` (Node's values are not recorded). `cargo test` reads these; `dict verify` (live) also compares
  Node's answer now with the recording and fails a difference (`stale recording`), a missing recording and a header whose Node or
  flags differ from the row's.
- **Proof file keys** are `id`, `receiver`, `args`, `program`, `expect`, `property`, `repeat` (calls per property case, default 100),
  `note`, `guard` (5.4d), `at` (5.1), `host` (J105-OC12, below) and `tz` (J105-DT1, 5.1: a non-empty string; anything else fails the row); any other key fails the row. `args` may use the typed values of 5.1; a lone surrogate in a JSON string is refused
  (write `{"$": "units", ...}`).
- **`host`** (J105-OC12: `darwin-arm64`, `darwin-x64`, `linux-arm64`, `linux-x64`, `win32-arm64` or `win32-x64`; other text fails the row) names the machine whose Node
  answer the case's recording holds. There nothing changes. On another machine that recording is not compared: Python must equal live Node or refuse (a wrong answer still
  fails), and `dict verify` prints how many cases were on another host. `cargo test` there asks live Node, and without Node says that their values are not checked.
- **The generator** reads each argument's value classes from the guard (`any` when unguarded). `any` and `defined` get the first
  two of each family plus `undefined` and `null`; any narrower type gets its whole list (5.2). Varying argument `p` calls the
  helper with the ordinary values before it and none after (padded to the row's minimum arity), so `parseInt(x)` and
  `parseInt(1, x)` are both exercised; one more case calls it with the fewest arguments it accepts. A method row's receiver
  varies over its `protos` (String, Number, Boolean, BigInt, Array, Object, Map and Set are known), else its guard's classes.
- **A case the compiler refuses** (the whole module is compiled once; each offence names a line) is taken out and counted
  `refused`; Node still runs it. A generated case may be refused; a hand-written case needs `"expect": "refused"`.
- **Python's text**: `float:<repr>` for an integral float within 2^53 (crabpot answers an int there), `<unknown:Type>` for a
  shape the canonicaliser does not know. J105-DX3a taught `py_driver.py` the BigInt (`12n`), Map and Set (as `node_driver.mjs`
  prints them).
- **Selection**: with no `--row`, every verified core row and every `[[names]]` list; `--names` adds the lists to a run of
  chosen rows. A row without a proof file fails (exit 1). `--config` host rows are not verified by this command yet (DX4).
- **Not built**: guards other than types (`literal`, `position`, `arity`) are not generated; the hand-written `program` form
  is how callbacks, Map and Set receivers, Buffers and every other value JSON cannot say are written.

### 5.4b What J105-DX3b added and chose

- **All 92 rows have a proof file.** A hand case that the compiler or the helper refuses where Node answers carries
  `"expect": "refused"` (the row's honest boundary: a non-NFC `normalize`, an undefined `split`
  separator, a JSON.parse error message, ...); every row still has at least five hand cases that match.
- **Typed values** `{"$": "map", "v": [[k, v], ...]}` and `{"$": "set", "v": [...]}` write a Map or Set receiver (a
  method row's `protos` can list them and a hand case can then name one).
- **`protos`** says which receivers the generator varies: `["Number"]` for `.toFixed` and `.toExponential`, `["Map", "Set"]`
  for `.entries`, `.keys` and `.values` (an array receiver answers a fresh list, which a direct print shows differently from
  Node's Array Iterator; the array receiver is proven through spread, `for-of` and `Array.from`).
- **A nondeterministic row** (a hand case with `property`) has no generated cases and no two-seed comparison of the clock.
- **Buffer rows.** J105-BY1: a proof compile declares no adapter. `Buffer.from` is a dictionary row (`buffer.toml`), so the
  rows that need a Buffer receiver (`method.subarray`, `method.equals`, `method.toString`) are proven on the Buffers the
  row itself makes, against Node's own Buffer.
- **`[[names]]` lists** (5.6): each `builtin-methods` name must be an own function of its prototype in Node 26.13.0 (the
  functions Node has that no list holds are counted, not failed: a list holds the names the lowering refuses to read as
  values); `object-prototype` must equal `Object.prototype`'s own names plus `__proto__` and the runtime's
  `_JS_OBJECT_PROTO_NAMES`; `reserved-globals` names must be properties of `globalThis`.
- **The harness** (`scripts/corpus/py_driver.py`) prints a Map or Set iterator as `Iterator{}`, a prototype stand-in as
  Node prints that prototype, a dict in OrdinaryOwnPropertyKeys order, and an error whose message the subset refuses as a
  refusal.

### 5.4b2 What J105-VR1 added (the number, string and Math rows)

13 verified core rows, 105 in all: `global.parseFloat`, `global.isNaN`, `global.isFinite` (`global.toml`);
`method.substring`, `method.substr`, `method.charAt`, `method.trimStart`, `method.trimEnd` (`string.toml`); `math.ceil`, `math.pow`, `math.clz32`, `math.sign`, `math.random` (`math.toml`).

- **`global.parseFloat` declares `returns = "any"`, not the `number` of section 2.5.** The answer is always a number, but a `number` fact lets the lowering write `n * y` as a native `*` when `y` is
  a proven float (J89-3, `f64_arith`), and that product is an integral float (`1 * 31557600000.0`), which the corpus harness reads as a leak (4 of `ms`'s 33 cases). `any` keeps `_js_mul`. Back to
  `number` once the lowering spells an integral f64 result as an int at a return (job OP).
- **`math.random` is a nondeterministic row**: its proof has only `property` cases (`type`, `range [0, 1]`, `distinct`); both sides must satisfy them.
- **`math.pow`** follows JS where C differs, takes V8's `x * x` and `sqrt(x)` for the exponents 2 and 0.5 and the platform's `pow` for the rest; see `subset.md`, *Known limits*, for what was and was not measured.
- Helpers return an int where the answer is integral within 2^53 (`_js_double_out`); `Math.ceil('0')` and `Math.sign('00')` are the int 0, not a float `0.0`.
- The host-layer fixture (`tests/fixtures/host_dictionary`) used `Math.sign` as "a global no core row means"; it is `Math.expm1` now.

### 5.4b3 What J105-VR2 added (the eval class, the global object, the Error constructors, console, atob and btoa)

22 verified core rows and one refuse row (`global.toml` holds them all, 31 rows in the file now):

- **Eval class.** `global.Function.new`, `global.Function.call` (helper `_js_code_fn`), `global.eval.call` (helper `_js_code_generation_disallowed`) are proven with `node_flags = ["--disallow-code-generation-from-strings"]`;
  J105-EV: `global.eval.value` and `global.Function.value` are the two as values (`_JS_CODE_*`, not `_JS_V_*`, so a call through a `const` alias runs at run time and
  converts `Function`'s arguments first), `globalthis.eval` and `globalthis.Function` the calls through the global object. `EvalError` is a runtime class now (`_JsEvalError`).
- **The fixed phrase and the global object.** `global.Function.return-this` (proven WITHOUT the flag) and `global.globalThis.value`. Side by side, as the note after 2.5 asks: the phrase's recording
  (`proofs/global.Function.return-this.node.jsonl`, header `flags: []`) is plain Node's answer; every other eval-class recording has the flag in its header. The subset's global object is
  one opaque value (`_JS_GLOBAL_THIS`); the harness canonicalisers (`scripts/corpus/node_driver.mjs` and `py_driver.py`) both print it `<globalThis>`. A call of the phrase in one expression
  (`Function('return this')()`) is a call of its value (`_js_call_value`, J105-FM3; it was refused as a call of a computed callee), not a row of its own.
- **Error constructors.** `global.<Name>.call` for the seven, `global.<Name>.new` for `SyntaxError`, `EvalError`, `ReferenceError`, `URIError` (`new Error`, `new TypeError`, `new RangeError` are the
  lowering's own, so no row of the `new` position would ever be selected; their `new` form is proven inside the call rows' programs). J105-OC5: the rows name the classes (`_JsError`, ...).
- **console.** `console.log`, `.info`, `.error`, `.warn`. The proof harness compares answers, and these answer `undefined`; what they print is pinned by `tests/vr2_console.rs` against Node's
  recorded stdout and stderr (`tests/fixtures/vr2/`).
- **atob / btoa.** `global.atob`, `global.btoa`; the error is `_JsInvalidCharacterError` (`constructor.name` `DOMException`, `name` `InvalidCharacterError`, `code` 5).
- **A `"guard": false` case of a position row** is a program that uses the other form of the phrase (`new X(...)` for a call row) or a local binding of the name.

### 5.4b4 What J105-VR3 added (typed arrays, ArrayBuffer, DataView, crypto: C12a core)

14 verified core rows, all in `buffer.toml` (13 rows there now) and `array.toml` (`method.fill`), helpers in the lazily loaded `_binary` submodule
(`docs/compiler/architecture.md`, "`_binary`"):

- **Typed arrays.** `global.Uint8Array.new`, `global.Uint32Array.new` (position `new`), `uint8array.from`, `uint32array.from`, `uint8array.of`, `uint32array.of`, and `method.fill` (an
  array's too). `method.set` takes one argument as well (arity `[1, 2]`: `typed.set(source, offset)`); `method.slice` and `method.subarray` gained typed-array cases. Every answer is
  `"any"` to the compiler, so no list fast path is taken for a typed array.
- **ArrayBuffer and DataView.** `global.ArrayBuffer.new`, `global.DataView.new`, `arraybuffer.isView`. A DataView's `getInt8` and the other integer accessors are called where they are read
  (`_js_call_member` asks the value), so they need no rows; `ArrayBuffer.prototype.slice` is `method.slice`.
- **crypto.** `global.crypto.value` (`emit = "value"`, `_JS_BIN_CRYPTO`; `globalThis.crypto` is read in `_js_get`) and `crypto.getRandomValues`, proven by properties (the same view, its
  length, every value in range, not all zero) since the bytes are random; the errors (`QuotaExceededError`, `TypeMismatchError`) are exact.
- **The harness** prints a typed array `Uint8Array[1,2]`, an ArrayBuffer `ArrayBuffer{}`, a DataView `DataView[]` and crypto `Crypto{}` on both sides, as `node_driver.mjs` does.
- **Moved proofs.** `array.isArray`'s `typed-array` case answers now (it expected a refusal); `tests/radix_constructs.rs`' fill-with-a-range refusal is `method.fill`'s `array-holes-range` case;
  the refusal twins of `tests/dictionary_guards.rs` and `tests/j103_ux2.rs` are `Int8Array` now.

### 5.4b4a What J105-BY1 added (Buffer, TextEncoder, TextDecoder, `Uint8Array.fromBase64`: C12a binary data)

- **Rows** (`ecma/buffer.toml`, 13): `global.Buffer.value` and `global.Uint8Array.value` (the constructor read as a value:
  `typeof Buffer`, `Buffer === x`; both are the runtime's classes, `_JS_BIN_BUFFER`, `_JS_BIN_UINT8ARRAY`),
  `global.atob.value` and `global.btoa.value`, `uint8array.fromBase64.value` (a static member read as a value is named
  `<ns>.<name>.value`: `tests/dictionary.rs` allows that one id suffix and that one guard), `buffer.from`, `buffer.alloc`,
  `buffer.allocUnsafe`, `buffer.allocUnsafeSlow`, `buffer.isBuffer`, `uint8array.fromBase64`, `global.TextEncoder.new`,
  `global.TextDecoder.new`. `method.toString`'s arity is `[0, 3]` for a Buffer's `toString(encoding, start, end)`.
- **Buffer is a `Uint8Array`** (`_JsBinBuffer(_JsBinUint8Array)`, kind `Buffer`): a view over an `ArrayBuffer`. `Buffer.from`
  of a string copies; of an `ArrayBuffer` shares it (`byteOffset`, `length`, Node's RangeError words); of an array, array-like
  or typed array copies. `subarray` and `slice` are views.
- **The pool.** Node 26.13.0's `Buffer.poolSize` is 65536 and the pool's `ArrayBuffer` is 65600 bytes. `allocUnsafe`, an
  array, a typed array and a string below 32768 bytes (a string by the estimate `units` or its UTF-8 size) are cut from it at
  an offset aligned to 8; a new pool starts when the next does not fit. `alloc`, `allocUnsafeSlow` and a larger value own
  their `ArrayBuffer`. The first `byteOffset` of a run is unspecified in Node (it depends on what ran before), so only the
  shape (equal buffers, offsets 8 apart for 1..8 bytes) is proven; the contents of `allocUnsafe` are unspecified too, so its
  proof is `property` cases (a hand case with `property` has no generated cases).
- **Refused, loudly**: `Buffer.allocUnsafe(n, alignment)`, a fractional `allocUnsafe` size, any buffer over 2**28 bytes, a
  streaming `TextDecoder` (`{stream: true}`), a label other than `utf-8` and `utf-16le` (and their aliases), an `inspect`
  string that is not simple, and `new Uint8Array(x)` where `Uint8Array` is an imported binding (lodash: `root.Uint8Array`).
- **Errors** are Node's: `ERR_INVALID_ARG_TYPE` with its `Received ...` words, `ERR_OUT_OF_RANGE` (numeric separators above
  2**32), `ERR_UNKNOWN_ENCODING`, `ERR_BUFFER_OUT_OF_BOUNDS`. `String(e)` is `TypeError [CODE]: message` for Node's own errors
  and plain `TypeError: message` for `TextDecoder`'s `ERR_ENCODING_INVALID_ENCODED_DATA` (C++ made), as Node prints them.
- **`method.toString`** now reads its radix only for a number or a BigInt; a string, boolean, array or object ignores every
  argument, as JS does (Python raised the radix RangeError first).
- The proof-only `Buffer.from` adapter of `proof_host` is gone (5.4b).

### 5.4b5 What J105-DT1 added (the Date value, C12c `Date`)

5 verified core rows, all in `date.toml` (7 rows there now), helpers in the lazily loaded `_date` submodule (`docs/compiler/architecture.md`, "`_date`"):

- **`global.Date.new`** (position `new`, guard `arity = [1, 7]`) and **`global.Date.new.now`** (position `new`, arity `[0, 0]`): two rows of one helper,
  `_js_dt_new`, because `new Date()` reads the clock. The clock row is proven by properties (`{"type": "Date"}`: J105-DT1 lets a `type` property name
  a Date, whose canonical text is `Date(<ISO>)` or `Date(Invalid)`) and by deterministic programs, so it has no generated cases; the other is proven by
  values and generated cases. Each is the other's `"guard": false` case.
- **`global.Date.call`** (`Date()`): the clock as a string, proven by properties (type, length in UTC) and by programs that mask the digits.
- **`date.UTC`** and **`method.valueOf`** (a Date's time value; a primitive is itself).
- **Proof cases with a zone** (`"tz"`, 5.1): 21 of `global.Date.new`'s 64 hand cases, 6 of `date.parse`'s and one each of `global.Date.call`'s and `method.valueOf`'s run in `America/New_York`, the rest in UTC; the DST gap
  (2026-03-08 02:30) and overlap (2026-11-01 01:30), `getTimezoneOffset` across both changes, and refusals outside the proven range are among them.
- **The harness** prints a Date `Date(<ISO>)` / `Date(Invalid)` on the Python side as `node_driver.mjs` does, and reads the `date` and `local` argument
  tags (`scripts/corpus/py_driver.py`).
- `date.parse` gained its local date-time cases (they were refused before).

### 5.4b6 What J105-DT2 added (the Date getters, setters and formats)

38 verified method rows, all in `date.toml` (45 rows there now), `protos = ["Date"]`, helpers `_js_m_<method>` in the lazily loaded `_date` submodule
(routed by the prefixes `_js_m_getFull`, `_js_m_getUTC`, `_js_m_setFull`, `_js_m_toLocale`, ... in the core's `_JS_SUBMODULES`; no name of the core starts with one):

- **Getters** (17): `getFullYear getMonth getDate getDay getHours getMinutes getSeconds getMilliseconds`, the `getUTC*` set, `getTimezoneOffset`. `getTime` and `toISOString` stay
  on their own lowering (`_js_date_method`).
- **Setters** (15): `setMilliseconds setSeconds setMinutes setHours setDate setMonth setFullYear`, the `setUTC*` set, `setTime`. All take any number of arguments (`arity = [0, "inf"]`: JS
  ignores the extra ones, and they are evaluated).
- **Formats** (6): `toUTCString toDateString toTimeString toLocaleDateString toLocaleTimeString toLocaleString`, and Date cases in `method.toString`'s proof (that row's helper
  already answers a Date).
- **A receiver that is not a Date.** The helper refuses it loudly, except a plain object or class instance holding a function of that name, which is called (the answer must be a
  number, or a string for the formats, since the row says what it returns). Node's `o.getHours is not a function` is therefore a refusal, a `"expect": "refused"` case.
- **Locale.** `dict verify` runs both sides with `LANG=LC_ALL=C.UTF-8`, which makes Node's default locale en-US; the `toLocale*String` helpers read the same variables as Node does
  (`C`, `POSIX` and `en_US` with an optional plain codeset; none set; anything else, an empty value or lower-case `posix` is refused).
- **Proofs** run in `UTC` and `America/New_York` (`tz`): 1970..2037 in New York for the local ones, with refused cases outside; the UTC ones also run in New York past 2037.
- `method.getFullYear` etc. are not in a `builtin-methods` list; `tests/dictionary.rs` names them (`DATE_METHODS`).

### 5.4b7 What J105-NG2 added (URL and URLSearchParams, C12c `URL`)

10 verified core rows in `url.toml`, helpers in the lazily loaded `_url` submodule (`docs/compiler/architecture.md`, "`_url`"):

- **`global.URL.value`**, **`global.URLSearchParams.value`** (`emit = "value"`, `_JS_URL`, `_JS_URL_SEARCH_PARAMS`):
  `typeof URL`, `URL` held or passed.
- **`global.URL.new`** (arity `[0, 2]`), **`global.URLSearchParams.new`** (`[0, 1]`); **`global.URL.call`**,
  **`global.URLSearchParams.call`** (Node's `Class constructor X cannot be invoked without 'new'`).
- **`url.canParse`**, **`url.parse`** (`URL.canParse(input, base)`, `URL.parse(input, base)`), and
  **`url.canParse.value`**, **`url.parse.value`**: the first `Ns.name` rows of position `value` (`typeof URL.canParse`,
  `const f = URL.parse`), named `<ns>.<name>.value` as a global's value row is (`tests/dictionary.rs` names the shape).
- **`method.has`, `method.delete`** take a second argument (arity `[1, 2]`): a URLSearchParams' value to match; a
  Map or a Set ignores it, as JS does. `method.delete` keeps `returns = "boolean"`: a URLSearchParams' `delete`
  answers `undefined`, which every boolean use the probes tried reads as Node does (`typeof`, `!`, `?:`, `||`,
  `??`, `===`, `String`, template).
- **The harness** prints a URL `URL{}` and a URLSearchParams `URLSearchParams{}` on both sides, as `node_driver.mjs`
  does: the proofs read their answers through `href`, `toString()` and the getters.

### 5.4b8 What J105-NG2X changed (the J105-NG2R findings)

- **`method.set.one`** (`collection.toml`, helper `_js_m_set1`, arity `[1, 1]`, `when = { arity = [1, 1], spread =
  false }`): `x.set(key)` with one argument. A URLSearchParams throws `ERR_MISSING_ARGS`, a Map stores `undefined`, a
  typed array copies at offset 0. `method.set` then answers only two arguments, so `params.set(name, undefined)`
  writes `"undefined"`; its one-argument cases are `"guard": false`. The first method row split by its argument
  count: named `method.<name>.<count>` and guarded by `arity` and `spread = false` alone (`tests/dictionary.rs`,
  `arity_spread_guard`), so a spread argument is still a builtin call (C12).
- **`method.sort` / `method.delete`**: a site claims the row's answer only where the receiver is proven. `.sort` has
  `returns = "same-as-receiver"` (J105-LM8, 2.7 R; it was `"array"`), so its answer is a list where the receiver is
  one. `.delete` has `returns = "boolean"` and `own_method = true` (2.7 R), claimed on a Map or a Set (`src/lower/answers.rs` `receiver_ret`, the
  DTX precedent). A URLSearchParams answers `undefined` to both. This replaces 5.4b7's "every boolean use the probes tried reads as Node
  does", which held for the boolean uses but not for `(p.sort() as string[]).length` (J105-NG2R B1).
- **`method.sort`** ignores a comparator on a URLSearchParams (case `params-compare-ignored`); **`global.URL.new`**'s
  right-to-left host case answers (`rtl-host`), with cases for the joiners, Ada's normalization and the code points
  Node always fails (J105-NG2X M2, m4); **`global.URLSearchParams.new`**'s `set-undefined` answers.

### 5.4b9 What J105-NG1 added (the Node globals, C12c `process`, `console`, `navigator`)

15 verified core rows (`global.toml` 47 rows, `collection.toml` 7) and two lazily loaded submodules: `_inspect` (`util.inspect`, `util.format`,
prefixes `_js_insp_`, `_JsInsp`, `_JS_INSP_`) and `_node` (the host objects, `getColorDepth`, `escape` / `unescape`, `crypto.randomUUID`, prefixes
`_js_node_`, `_JsNode`, `_JS_NODE_`). A program that reads none of them imports neither; the core keeps the console's calls and `_JsHostObject`,
the base `_js_in` and `_js_delete` test for:

- **Values** (position `value`, `emit = "value"` or a call): `global.process.value` (`_JS_NODE_PROCESS`), `global.navigator.value`, `global.console.value`,
  `global.global.value` (`_JS_GLOBAL_THIS`), `global.self.value` (`_js_node_not_defined_self()`: Node's ReferenceError), `global.escape.value`,
  `global.unescape.value` and `crypto.randomUUID.value` (a position-guarded static row, named `<ns>.<name>.value` as a guarded global row is). The
  host objects are `_JsHostObject`s (`_JsViewBase`): `_js_get`, `_js_put`, `in`, `delete`, `String`, `Object.keys` and `JSON.stringify` reach them;
  what they do not model is a loud refusal. Owner ruling Q-P6-4: values that name Node (`process.version`, `navigator.userAgent`) are the pinned
  v26.13.0's; host values (the environment, the platform, a terminal, the process id) are the running process's.
- **Calls**: `global.escape`, `global.unescape` (`spread = false`), `crypto.randomUUID` (`spread = false`; proven by properties: no generated
  cases), `process.emitWarning` (`spread = false`; every call is refused at run time after its arguments ran: Node prints the warning on a later
  tick), `console.debug`, `console.dir`, `global.WeakSet.new` (position `new`, one argument).
- **`console.log`, `.info`, `.error`, `.warn` are unguarded now**: VR2's `spread = false` is gone, a spread argument is iterated as JS iterates it
  (`static_call` takes a spread for a row of any number of arguments), and objects print through `_inspect` (the `-refused` proof cases became
  answers). Printed bytes are pinned by `tests/vr2_console.rs` and `tests/ng1_globals.rs` (fixtures `tests/fixtures/ng1/`, recorded from Node
  v26.13.0, plain and under `FORCE_COLOR=1`).
- **Without a host row**, `process.env.K`, `process.env` and `process.pid` read the core (`_JS_NODE_ENV`, `_js_node_pid()`); a declared host
  adapter still wins. A member of `process` the core does not model is refused at compile time with the existing sentence `global process`
  (class C12c), so no refusal sentence is new.
- **The harness** prints a WeakSet / WeakMap `WeakSet{}` / `WeakMap{}` on the Python side as `node_driver.mjs` does (`scripts/corpus/py_driver.py`).

### 5.4c What J105-DX4 built (the host layer, sections 4.1, 4.3, 5.4 stamps, 6)

- **Host `[[meaning]]` rows** are read from the `--config` file (`src/host.rs` `meaning`,
  `src/dictionary.rs` `host_layer`): the schema of section 2 with `override` allowed and `proof`
  relative to the file. The loader builds the effective dictionary once per host file (host rows
  over the core rows; a replaced core row is dropped) and the lowering reads it while that compile
  runs (`dictionary::active`); without host rows it reads the core layer, as before. Rules 1 to 5 of
  4.3 hold with the texts of 4.3; two more texts: `row <id>: override = true needs its own proof`
  (an override of no core id, without a proof) and, for 4.1 point 2,
  `adapter <name> (a global) means the core row <id> without override = true and a proof`. J105-DXX
  (DXR M1): such an adapter of a bare global (`parseInt`, no dot) is refused even with both, because
  a bare global's call runs its core helper and never a global adapter (an `Obj.method` adapter does
  win over the core row): `adapter <name> (a global) overrides the core row <id>, but this crabpot
  calls a bare global's core helper, not its adapter: not selected by this crabpot yet`.
  J105-DT1: a global *class* adapter (`kind = "class"`) is outside 4.1 point 2: the lowering selects it at
  `new X(...)` before any `position = "new"` core row of `X` and never at a call, and a class carries no proof, so
  a host `Date` class keeps the meaning it had before the core layer gained `global.Date.new` (owner accepted, 2026-12-22).
- **Shadowing (rule 3)** is allowed only with `override = true` AND a guard strictly more specific
  than the core row's; an equal guard under another id is refused (replace the row under its own
  id instead). J105-DXX (DXR M2) refused guarded, `status = "refuse"` and `op:` host rows at load
  while the lowering answered only unguarded verified rows. J105-GE1 lifted that for guarded and
  refuse rows: they are selected at their sites (section 5.4d) and load (a verified one with its
  stamp, section 6). An `op:` host row is still refused at load, after rules 1 to 4, with the same
  text (`row <id>: an op: row of the host layer is not selected by this crabpot yet; ...`), until
  job OP consults operator rows. A refuse host row needs no proof; one that narrows a core row
  needs `override = true`, and so a `proof` (rule 2's text).
- **Stamps** (`<proof>.verified`, one JSON line): `{"row", "row_sha256", "proof_sha256", "crabpot",
  "core_sha256", "runtime_sha256", "verdict": "pass"}` (`core_sha256`, the embedded core
  dictionary's, J105-DXX, DXR m2; `runtime_sha256` is `crabpot::runtime_sha256()`, the core and
  every submodule such as `_regex.py`, DXR M4, so a submodule edit makes a stamp stale too). A
  row's `py` may name a helper of the core or of a submodule; a proof runs with all of them. The row's "canonical TOML" is `canonical_toml`: the row's
  TOML table with sorted keys on one line (strings JSON-quoted, a float by its bits); the crate's
  `toml` has no serializer, so this is the canonical form. A compile loads a verified host row, and
  an adapter row with a `proof`, only if the stamp file is exactly what `dict verify --config`
  writes now: an edit of the row or of the proof file, another crabpot version or another runtime
  makes it stale (exit 2, the text of section 6; an adapter is named by its label). An adapter
  row's hashed text is its canonical TOML followed by ` adapter_source_sha256=<sha256 of the
  adapter module's bytes>` (J105-DXX, DXR B2), so an edit of the adapter's Python makes it stale too.
- **`[[adapter]]` with `proof`/`node`** (4.1 point 1): both or neither, `node = "26.13.0"`; only a
  `kind = "function"` adapter without `promise`, of a global or a `node:` module (Node runs the
  proof module itself, so a relative module cannot be imported there). Its proof has hand-written
  cases only (at least five; no generated cases: an adapter declares no types), compiled with the
  host's adapters and adapter module, an import line first for a `node:` adapter. Without a proof
  an adapter row loads as before (DX1's reading of Q3: the no-unproven rule binds dictionary rows;
  the owner may overturn it). `override = true` on an adapter is accepted only for a global a core
  row means.
- **`dict verify --config FILE`**: host rows only (plus core rows with `--core`); a passing row's
  stamp is written, a failing row's removed. Recordings `<proof stem>.node.jsonl` sit beside the
  proofs as for core rows; `tests/host.rs` runs the Python half against them without Node.

### 5.4d What J105-GE1 built (the guard evaluator, sections 2.3, 3, 4.3, 5.4a)

- **Selection** (`src/dictionary.rs`): `Dictionary::select(js, &Site)` answers, among the rows of the
  phrase whose guard holds at the site (`Guard::holds`), the one more specific than every other
  (4.3); none holds: `None`. A `Site` carries the position, the receiver's and each argument's
  value classes (`V_*`, the sets of section 3) and each argument's literal (kind, value), and
  whether an argument is a spread. A type key holds only when the site's value classes lie inside
  the guard's: an optimistic fact (`top`) or an unproven value is every class, so it never
  satisfies one, and the less specific row is taken (section 3, last paragraph). An argument the
  site does not pass is `undefined`; after a spread nothing is known, and a spread site satisfies
  neither `spread = false` nor an `arity` key. A literal is one after parentheses and TS casts
  (`('x' as string)` is the literal `'x'`); `-0` is the unary minus of a numeric literal, and its
  bits are not `0`'s; a string literal holding a lone surrogate has kind `string` and no value.
- **The sites** (`src/lower/rows.rs`, `Lowerer::pick`; `src/lower.rs` only at the dictionary call
  sites): a method call, an `Ns.name(...)` call and a global's call, each at `call` or, as a whole
  expression statement, `statement`; `new <name>(...)` of an unshadowed global where the lowering
  built nothing (it refused `new <name>` before); an unshadowed global the lowering would refuse
  (`global <name>`) or an `Ns.name`, `Ns` an unshadowed global, read as a value. A binding, a
  parameter, an import, a class or a namespace import of the name never reaches a global row
  (`is_host_global`, and the global call's `is_local`, as before).
- **Two ways to choose.** When no row of the phrase has a `receiver` or `args` key (every core row
  today), the row is chosen from the source alone before anything is lowered; the unguarded
  verified row hands the site back to the lowering's own code for it, fast paths included, so a
  program compiles to the same bytes as before (MEASURED: DX2's `proof.sh`, 0 program-text
  differences). When some row has one, the receiver and the arguments are lowered once, left to
  right, the row is chosen on their facts and written by `rows.rs` (the unguarded row too: its
  helper in the general form, `_js_dispatch` when a class also declares the method name, without
  the lowering's fast paths); if no row holds there the site is refused as `<phrase> (no
  dictionary row's guard holds here)`, worded as the phrase's own refusal (`builtin method .m`,
  `builtin call Ns.m`, `global g`, `new G`). The rows of such a phrase must agree on `callback`,
  else the site is refused. A spread argument is refused there (`spread argument`), as the
  lowering's own global and builtin calls refuse it, unless every row of the phrase takes any number of
  arguments (`arity = [n, "inf"]`, J105-GY2): then it is iterated as JS iterates it, for a static, a global or
  a method (`Object.assign`, `String.fromCharCode`, `Math.hypot`, `Uint8Array.of`, `.concat`, `.unshift`).
- **J105-GEX (J105-GER i1): a method row's own helper runs.** The lowering's own method code
  writes `_js_m_<name>` whatever the row says, so an unguarded method row whose `py` is another
  helper (a host override of a core row, a host-only method) is not handed back (`Pick::Base`):
  `rows.rs` writes it with its `py`. Every core method row's `py` is `_js_m_<name>`, so core sites
  keep their bytes.
- **Writing a row.** `emit = "call"`: `py(receiver, args...)`, with the row's `arity` checked
  (`argument count for .m` / `Ns.m` / `g()` / `new G`, the texts of 7.3). `emit = "value"`: the
  loanword itself (a pure read; a method's receiver is still evaluated first,
  `(receiver, py)[1]`). An optimistic operand makes the answer optimistic (`with_fact(None)`), as
  the method dispatch's `optimistic` branch does. Where no row holds, today's refusal text stays.
  J105-GEX (J105-GER M1): where a compiled class also declares the method name, a row whose
  `receiver` guard admits a class instance (no `receiver` key, `defined`, `any`, `object`) is
  written through `_js_dispatch`, guarded or not, so the class's own method wins; a row whose
  receiver guard lies within the primitive, array, map, match, null and undefined classes calls its
  helper directly.
  J105-GEX (J105-GER m1): a dispatched site's argument count is not checked against the row's
  `arity` (the class's own method may take others), as the lowering's own dispatch does.
- **`status = "refuse"`** prints `unsupported <why>` at the site through `Lowerer::refuse`. Its
  class in the corpus table is its text's (`tests/corpus_classify.rs`,
  `dictionary_refusals_classify_by_their_text`): a text such as "eval read as a value ..."
  classifies C14, which the gate does not allow, so a core refuse row
  needs a `why` a named class matches.
- **`returns = "function"`**: the answer is a defined value (never `null` or `undefined`) and
  nothing more. A later call of a binding holding it is that binding's call (`g(...)`, JS's
  arguments positionally); a call where it stands (`Function('return this')()`) is a call of
  the value (`_js_call_value`, J105-FM3; it was refused as `call of a computed callee`).
- **`warn`**: `Compiled::warnings` holds `<path>:<line>:<col>: warning: <warn>` per translated site,
  from the round that settled, each site once (a typed body lowered twice, several fixed-point
  rounds); the CLI prints them on stderr and the exit status does not change. A compile that is
  refused prints its refusals only. J105-GEX (J105-GER M2): an unguarded verified row the lowering's
  own code writes (`Pick::Base`) warns at its sites too.
- **`dict verify`** (5.4a): a case is built at the row's position (`new G(...)`, the phrase read
  as a value, a statement whose answer is discarded); a literal-guarded argument is held at its
  literal (no generated cases for `literal` or `position`), the typed arguments still vary. A
  proof key `"guard": false` marks a hand case where the row's guard does not hold (the less
  specific row or the old refusal answers it): a guarded row without one fails (`a guarded row
  needs a hand-written case where its guard does not hold ("guard": false)`).
- **J105-GEX (J105-GER B1): each case proves it selected the row.** The lowering records each site
  where it chose a row (`Compiled::selected_rows`: line, column, row id). A case of a core or host
  `[[meaning]]` row that compiled fails unless the row under test was chosen at one of its sites
  (`the row's guard does not hold here: the compiler did not select it (<row> answered) ...`), and
  a `"guard": false` case fails if it was (`the case says "guard": false, but the compiler selected
  the row here ...`). J105-LM2b: one exception, for generated cases only: the rows of the tested
  row's phrase that were chosen at the case, at least one, are all strictly more specific than it
  (4.3); such a case still compares with Node. A row of another phrase, chosen for an operand or the
  receiver (`m.set(undefined)`, `new Map(...).set(1)`), neither passes nor fails a case. J105-LMF3: the row
  must be chosen at the site the case is about, not anywhere in its lines: of a case of `args`, the
  phrase itself; of a `program`, every site of the row's phrase, or the one site `at` names (`BigInt(1); result
  = f("1")` with `f` calling `BigInt(n)` is no case of `BigInt` of an int). "More specific" is read in the dictionary the
  case is compiled with, so a host's general row may stand beside its own narrower one. An `[[adapter]]` row's cases are not checked (it is not a dictionary row). The
  generator writes a value a type key reads in a form the compiler proves (`0 - 0.5`, `0.5 * -0`,
  `0.5 * NaN`, for a literal `-0.5` or `NaN` is not a proven float), and varies a kind-only
  `literal` guard over the kind's hard values written as literals (strings add `" 12 "`, `"12px"`,
  `"0x1F"`, `"Infinity"`, `"-0"`); a literal with a value is still held. A row without a type key
  or a literal guard (every core row) keeps its generated cases. Fixture:
  `tests/fixtures/host_guards_wrong/` (two rows wrong where their guard holds; both fail).
- **Fixtures.** `tests/fixtures/dictionary/guards.toml` (the 2.5 eval-class rows and test rows,
  loaded over the core layer, `tests/dictionary_guards.rs`, compiled text and diagnostics) and
  `tests/fixtures/host_guards/` (host rows with Node v26.13.0 recordings, `tests/host.rs`).
  J105-GEX (J105-GER m3): `tests/fixtures/host_forms/` runs the `new`, `statement` and method
  `emit = "value"` (`(receiver, py)[1]`) forms against Node v26.13.0's recordings.

- **`const t = new Float64Array(n)`** (J105-LM2c): the row `global.Float64Array.new.length` is taken by id where the
  phrase is a `const`'s initializer, which no guard key says; anywhere else `new Float64Array(...)` is refused in the
  words of `global.Float64Array.new`. A generated case, or a hand case with `args`, of the row is
  `const t = new Float64Array(<n>); result = [t.length, t[0], t[t.length - 1]];`. Two refusals stay in the lowering:
  a lone spread argument (no guard key says one is there) and a binding that is no `const`.

### 5.4e What J105-OP1 built (operator rows, sections 2.2, 2.3, 3)

- **The operators** (`src/dictionary.rs` `OPERATORS`): `==`, `!=` and `**` (two operands), `unary+`,
  `void` and `truthy` (one). J105-BIX added `**`: `exponent()` in `src/lower.rs` now consults the
  `op.pow` row (`_js_pow`, proven against V8's `Math.pow` in `docs/compiler/bigint.md` section 4)
  before its own folding, so a host `op:**` row can take that site like any other operator row.
  An `op:` row of another operator, or with more `when.args` than its operator
  has operands, is a load error (`js "op:in": the lowering consults only the operators == != unary+
  void truthy ** ...`). An `op:` row's `min_max` is its operand count, so the generator varies each operand.
  The host layer loads `op:` rows like any other (J105-DXX's load refusal is lifted).
- **The sites** (`src/lower/rows.rs` `pick_op` / `write_op`): the operands are lowered first, left to
  right; their proven facts and literals make the `Site`, and the most specific row holding there
  is chosen and recorded for the selection check. `emit = "binop"` writes `left <py> right` (two
  proven numbers through `js_num`; a comparison's left operand parenthesized, Python chains
  comparisons), `"call"` writes `py(operands...)`, `"value"` writes `(operand, py)[1]` or the
  loanword alone when the operand is pure. With no row holding, the site is refused with today's
  text (`loose equality other than == null`, `operator +`, `operator void`).
- **The lowering's own code for an unguarded row** (as `Pick::Base`, 5.4d): `x == null` /
  `x != null` kept `_js_is_nullish` (the `op:==` row's meaning on a null literal) until J105-LM5b made it a
  row, and `op:truthy` is the lowering's `truthy`: a proven boolean as it is, a proven string `s != ""`, a proven number
  named once `n != 0 and n == n`, else `_js_truthy`. Section 2.3 has no emit form for these (a
  comparison with a constant), so they stay code; a more specific (host) row is written
  by the dictionary. Every site of the lowering that tests a value
  asks the row (J105-LM5d, `truth_row`): a condition, `?:`, `!`, the left operand of `&&` / `||`, the answer of an
  inlined `filter`, `some` or `every` callback. The core's `_js_and` / `_js_or` test with `_js_truthy` themselves, so with
  another row the operator is written inline (`(b if <row>(t := a) else t)`), and refused where Python allows no walrus or the host also has a row of the operator that does not hold there.
  J105-LMX1: so does the target of `||=` and `&&=`. A runtime helper that tests what a callback answers (`filter`,
  `find`, `findIndex`, `some`, `every` of a callback not inlined) tests by the core's row: where a host's row holds for a
  value of any type, the call is refused. A Proxy trap's answer and an iterator's `done` stay the runtime's own.
- **Core rows** (`dictionary/ecma/operator.toml`, 11): `op.loose-eq` / `op.loose-ne` (`_js_loose_eq`,
  `_js_loose_ne`) and their `same-string`, `same-number`, `same-boolean` binop rows; `op.unary-plus`
  (`_js_pos`); `op.void` (`emit = "value"`, `_JS_UNDEFINED`); `op.truthy` (`_js_truthy`).
- **`dict verify`**: an `op:` case is `(a) == (b)`, `(a) != (b)`, `+(a)`, `void (a)` or
  `((a) ? true : false)`. A generated case that a more specific row of the same
  phrase answers (two generated numbers at `op:==` select the binop row) still compares with Node
  and does not fail the selection check (5.4d); a hand case must select its row.
- **Equality and the logical operators** (J105-LM5b, M22):
  - `x === null` and `x === undefined` are the `is` rows `op.strict-eq.null` / `.undefined`, `!==` the `is not`
    rows `op.strict-ne.*`. The site is asked with the written `null` or `undefined` on the right, whichever side
    it stands on. A value only proven `undefined` is not told to the row: it is compared by the general one.
  - Two proven strings, numbers or booleans are the `same-string` / `same-number` / `same-boolean` rows (booleans since
    J105-LM5d: `a == b`, before it `_js_num(a) == _js_num(b)`); the rest is `op.strict-eq`
    (`_js_strict_eq`). `a !== b` is, as JS defines it, `not` of the `op:===` row (see "The negated operators").
  - One proven string beside anything is the row `op.strict-eq.string` / `op.strict-ne.string` (J105-LM5d), guarded
    `args = ["any", "string"]`. A second row `["string", "any"]` would be ambiguous (4.3), so a site whose LEFT operand
    alone is proven a string, and which no guarded row holds as written, is asked again with its operands exchanged
    (`===` is symmetric). The operands are written, and evaluated, in the source's order.
  - `typeof x === "string"` stays one test (`isinstance(x, str)`) while both `op.typeof` and the `same-string` row
    are the core's; otherwise the two are written apart.
  - `x == null` and `x == undefined`, on either side, are the row `op.loose-eq.null` (`_js_is_nullish`, given the
    tested value only; any other helper is given both); `!=` is its `not` (`op.loose-ne.null`), unless a more specific `op:!=` row holds.
  - **The negated operators** (J105-LM5d): `op.not` (`!x`), `op.strict-ne` (`a !== b`) and `op.loose-ne.null` (`x != null`)
    are `emit = "not"` rows of the helper their positive operator's core row names. While the row at the site is such a
    `not` of that helper (`_js_truthy`, `_js_strict_eq`, `_js_is_nullish`), the site is `not` of what the POSITIVE
    operator's row says there, both rows recorded: so `!x` of a proven string stays `not s != ""`, and a host's row of
    `op:truthy`, `op:===` or `op:==` (another helper, a `refuse`) decides the negated site too. A row of the negated
    operator that says anything else is written as itself.
  - `op.coalesce`, `op.and`, `op.or`: the helper is given the left operand and a function of no arguments for the
    right one. For the core's own helper the lowering also writes `<helper>_value(a, b)` (a right side with no
    effect), a conditional expression (one that assigns or awaits) and Python's `and` / `or` (two booleans). A
    host row's helper is always given the function; a right side that assigns or awaits is then refused.
  - `target ??= v`, `&&=` and `||=` (J105-LM5e; `Lowerer::logical_right`) are the site of `target ?? v`: the target is read once, and `v` is evaluated
    and the target written only where it is not kept (no setter runs, no frozen object throws). For the core's own helper the lowering writes the
    test and the write (`writes_when`, `kept_or`; `_js_logical_with` where no walrus can stand). Another helper is given the target's value and a function
    of no arguments that writes the target and answers `v` (a name takes the helper's answer instead); a right side that assigns or
    awaits is then refused.
- **Comparison, arithmetic, bitwise** (J105-LM10, M24). Every operator has an unguarded row (`op.lt` ...
  `op.shift-right-zero`); the guarded ones are `.same-number` (`< <= > >= + - * /`), `op.add.same-string` and `.bigint`
  (`+ ** & | ^ << >> >>>`, both operands).
  - The number model stays code (section 1), around the row's word. Two proven numbers: `a < b` as the row says; `a + b`
    and `a - b` in `_js_num(...)`, or bare beside a proven float or between two indices; `a * b` and `_js_fdiv(a, b)` where
    one is a proven float (`/` native beside a divisor that is not zero), else, int-when-exact, the operator's general row's
    helper (`_js_mul`, `_js_div`). A number not proven a double is one once `_js_num` wraps it.
  - `_js_cat` is `+` where no surrogate pair can meet. Python's `-` also stands for `_js_sub` where each operand is a number or
    a BigInt, one of them only known as an arithmetic helper's answer: no guard says that.
  - One proven BigInt beside another operand is the general row's site, written with the `.bigint` row's helper (that operator, or
    its TypeError): rows `[bigint, any]` and `[any, bigint]` would be ambiguous (section 4.3).
  - Two small integer literals are folded (`1 << 3`, `2 ** 3`) only while the row is the core's.
  - A row with a helper these forms do not know is written as `py(a, b)`.
- **Compound assignment** (J105-LM5e; `Lowerer::compound`). `target op= v` is the site of `target op v`: the same row, in the
  same spelling, on every kind of target (a name, a member, a computed member, a Float64Array element, `this.x`, a private or a static
  field; `super.x` is refused as an expression). The target is read once, before `v` is evaluated, and written after. A
  literal guard can hold of `v` only.
  - A counted loop writes its stride itself (`i = i + 1`) only while `+` of two numbers is the core's row (`rows::native_step`).
  - `n **= m`, `n <<= m` and `n >>= m` of BigInts do not prove `n` a BigInt, so where `n` is a binding the site is the
    general row's, whose helper is exact for BigInts.
- **`++` and `--` ask no row** (J105-LM5e), prefix or postfix, on any target, for a BigInt too. JS defines `x++` as ToNumeric(x), then
  Number::add with 1 or BigInt::add with 1n. ToNumeric has no operator of its own (`+x` is ToNumber, which throws for a BigInt), and `x + 1` is
  another operation (it concatenates a string), so neither the row of `+x` nor one of `x + 1` says what `x++` means: a host that refuses or
  replaces `+` does not change it. The lowering writes `_js_inc` / `_js_dec`, `_js_num(x + 1)` for a proven number, or the one call that reads,
  converts and writes a member (`_js_prop_update`, `_js_update_at`, `_js_ta_update`, `_js_private_update`).
- **Unary `-`** has the rows `op.unary-minus` and `op.unary-minus.bigint` (`op:unary-`; J105-LM5, M23): the row's helper
  (`_js_neg`) writes any operand but a non-zero number literal, and a proven BigInt's negation is a BigInt. `-5` is how a number is
  written and asks no row; `-(5)` is the operator on a value, so a host row writes it and the core's own is folded.

### 5.5 Where it runs

- **`cargo test`** (`tests/dictionary.rs`, DX2 + DX3): load the core dictionary (schema, ids, specificity,
  every `py` defined by the runtime, the names lists the runtime and the lowering share); for every verified
  core row, compile its cases and run the Python half under both seeds against the recorded
  `<id>.node.jsonl` (no Node needed, the repository's convention: `tests/fixtures/dr/*.node.jsonl`); a
  row whose recorded header is not `26.13.0` fails.
- **Corpus gate** (`scripts/corpus/gate.py`, run by `npm run check` / `scripts/local-ci.cjs full`, the
  driver's local-green merge gate, and the CI `corpus` job of QUESTIONS-P1 Q2): `crabpot dict verify`
  with live Node 26.13.0, both halves, so a stale recording fails; it adds a gate row "dictionary: k rows,
  0 failed".

### 5.6 `[[names]]` lists

`dict verify` checks each `builtin-methods` list against Node 26.13.0
(`Object.getOwnPropertyNames(<proto>.prototype)` filtered to functions, Buffer's against
`Buffer.prototype` own names) and the `object-prototype` list against `Object.prototype`'s own names plus
`__proto__`, and checks `object-prototype` equals the runtime's `_JS_OBJECT_PROTO_NAMES`. A difference is
reported (exit 1). Adding a name to `builtin-methods` only adds refusals of method reads; removing one
needs a reason in the row file.

J105-LM0c (N): the script runs as an ES module file, because `node -e` adds the builtin modules (`fs`,
`path`, ...) to `globalThis`. A `node-globals`, `this-arg-callbacks` or `legacy-html` list that has names
must be exactly Node's set, both ways (`missing: <name>` names what it leaves out): the identifier-named
properties of `globalThis`'s prototype chain; the `Array.prototype` functions that call a callback with
their second argument as `this`; the `String.prototype` functions that answer `<tag>x</tag>`, and no other
listed prototype has the name. Each `scoped-globals` name must be one a strict block may bind and the `js`
of a core global row (whose proof holds Node's answer: `self` is such a row, and no global of Node).
`scoped-globals` is a claim about the lowering, not about Node: that a block binding of the name is kept apart from
the global. `dict verify` cannot check it; `tests/lw_names.rs` holds the list. A
`pure-builtins` constant must be an own, non-writable, non-configurable primitive; a call must take an
argument and answer the same primitive twice for each of seven probe values, two of them Proxies none
of whose traps may run (a revoked Proxy is not probed: `Array.isArray` throws on one).

### 5.7 Would a wrong row be noticed: `--mutate` (J105-LMF3)

`crabpot dict verify --mutate <target>` (`src/dictverify/mutate.rs`) asks whether the proofs of the
verified core rows of a file (`math.toml`), of one row (its id) or of `all` notice a wrong row. It changes one row in one way at a
time and verifies the changed row with its own proof file. Node answers again, as for an author who
recorded the wrong row; no recording is read or written. A person runs it on the rows they wrote; it is
no part of `cargo test` or of the gate. A file takes about a minute with `--jobs 10`, `all` much longer.

| Class | The change |
|---|---|
| `helper` | `py` is that of another row of the file written the same way (`emit`, position, `right`): the 12 nearest |
| `returns` | every other kind |
| `fact` | `fresh`, `own_method` or `own_symbol` put on or taken off, `narrows` put on or changed (J105-LM8) |
| `arity` | one argument more or fewer at either end; `when.arity` follows |
| `guard` | one key of `when` left out, or one type one step wider |
| `bind` | another literal |

It prints `PASSES <row> <class>: <change>` for each mutant whose proof still passes, then per class how
many pass, are caught, and do not load (the loader refuses them). The exit code is 0: a mutant that
passes is a question to its author, not an error. Either the proof lacks a case that tells the two apart,
or the change means the same: a helper that answers alike here, a weaker `returns`, a count another row or
the runtime refuses. Python runs under one hash seed.

---

## 6. Load rule

A `[[meaning]]` row loads only if it is

- `status = "verified"` with a passing proof at the pinned Node (26.13.0): for core rows, guaranteed by
  `cargo test` and the corpus gate before a merge (the binary embeds only rows that passed); for host
  rows, a matching `.verified` stamp (5.4); or
- `status = "refuse"` with a `why` (J105-GE1: in the host layer too; it is selected at its sites and
  prints `unsupported <why>`, section 5.4d).

Nothing else loads: a host row without a matching stamp stops the compile (exit 2:
`crabpot: dictionary: <file>: row <id> has no passing proof for this crabpot (run crabpot dict verify --config <file>)`).

**`--allow-unproven`: there is no such flag in 0.2.0** (QUESTIONS-P1 Q3's recommendation, adopted by the
owner on 2026-12-20). This is the owner's decision; revisiting it for host rows after 0.2.0 is theirs too.

Transition: DX2 moves the tables into data before DX3 writes their proofs. DX2 and DX3 land as ONE pull
request (one branch); the load rule is a condition of that PR's merge, not of each intermediate commit.

---

## 7. Migration plan for DX2 and DX3

### 7.1 The inventory (MEASURED at c99a814)

`J105-DX1-scripts/inventory.py <crabpot checkout> c99a8147e17fee333caefd65fcc60e32331e9062` (reads
`git show <commit>:src/lower.rs`, writes nothing) recounts the tables:

| Table | Lines | Count |
|---|---|---|
| `METHODS` | 414-492 | 57 rows |
| `JS_METHOD_NAMES` | 502-527 | 112 names (112 distinct) |
| `OBJECT_PROTO_NAMES` | 558-571 | 12 names |
| `STATIC_CALLS` | 690-787 | 30 rows |
| `GLOBAL_CALLS` | 790-797 | 5 rows |

Total: **92 rows** and **112 + 12 names**, equal to J105-P2's count. Found while recounting: `subarray`
is the one `METHODS` name not in `JS_METHOD_NAMES` (the lowering checks both lists, so nothing is wrong
today; DX2 keeps the two lookups separate to stay byte-identical); `__proto__` is the one
`OBJECT_PROTO_NAMES` entry not in `JS_METHOD_NAMES`; `is_mapped_global` (`lower.rs` 802-830) holds a sixth
list, 28 literal global names (A.6); DX2 may move it as `[[names]] kind = "reserved-globals"` or leave it
in code.

Target files (rows per file, MEASURED by the script): `dictionary/ecma/string.toml` 25,
`array.toml` 23, `object.toml` 11, `math.toml` 7, `number.toml` 7, `collection.toml` 6 (Map/Set),
`global.toml` 5, `json.toml` 2, `regexp.toml` 2, `date.toml` 2, `buffer.toml` 2; total 92. A method row
goes to the file of the first prototype that lists its name in `JS_METHOD_NAMES` (String before Array:
`.slice`, `.includes`, `.indexOf`, `.at` are shared; one name-keyed row serves both). The `[[names]]`
lists go to the file of their prototype (`function.toml` for `apply`/`bind`/`call`). The full per-row
table is Appendix A.

### 7.2 What DX2 moves and what stays code

Moves: the five tables (rows and names) with their arity, return and callback facts; `Array.from`'s
callback index; optionally `JSON.stringify`'s 2-3 argument form (as `json.stringify.with`, 2.5) and the
`is_mapped_global` list. Every reader of the tables (`lower.rs` 579, 803-804, 2386-2387, 2524, 9330,
10862, 11159, 11200, 12184, 13779-13780, 15075) reads the loaded dictionary instead.

Stays code in DX2 (each is a guarded meaning in principle, but its guard is outside the fixed vocabulary
or it rewrites more than one call): `fast_method`; the sort comparator forms (`_js_sort_by_f64`,
`_js_sort_keyed`, `_js_sort_num`, `_js_sort_lex`, `_js_sort_unique`, `_js_sorted_keys`); `every_test`; the
inline comprehensions of `every/some/map/filter`; `Math.max/min` spreads; `BigInt` of a proven number;
`parseInt` of a hash chain (an adapter); `getTime`/`toISOString` of any receiver; `matchAll`'s
`Ret::Any` outside a for-of; a `Math` function named as a callback (`xs.map(Math.abs)`, which reads the
row's helper and arity); `globalThis.structuredClone`; the reads of 2.7 P's last paragraph
(J105-LM4). Where such code tests a JS name,
DX2 may key it by row id; it does not change what it emits.

Since job LM (owner question Q-LP-2 = A) the shape analysis is still code, and the phrase is fused only where
its core rows answer:

- J105-LM9: `Atomics.wait` is two rows: `atomics.wait.sleep` (the helper of a sleep on a fresh buffer; the
  buffer is tested in code) and the `refuse` row `atomics.wait`.
- J105-LM9b: the comparator forms ask `method.sort`, the inline comprehensions and `every_test` ask
  `method.every` / `.some` / `.map` / `.filter` (`every_test` also `number.isInteger`), the wrap of a float sum
  asks `method.reduce`. The site claims the row's `returns` (J105-LM8: a comparator form's too, of a receiver
  proven an array; `_js_sort_unique` and `_js_sorted_keys` always answer one). The forms' own helpers (`_js_sort_*`,
  `_js_sorted_keys`, `_js_every_*`, `_js_bounded*`) stay in code: no guard of section 3 says a callback's shape.
- J105-LMF2: a fused phrase reads each operand once, in JS's order, and drops no parameter form. A default makes
  `every_test` and the `Object.entries` alias not fuse; `new Array(n).fill(v)` is fused where `v` is quiet or `n` is
  written as a length (Node's RangeError comes before `v`); an element read under `Number.isInteger` is bound by
  `:=`; the sleep's buffer length is a literal. A sort key's getter is still assumed to have no effect (J90-P).

### 7.3 Refusal strings

MEASURED (debug build of c99a814, probes in `J105-DX1-scripts/probes/`), the diagnostics the tables
produce, which DX2 keeps byte for byte (21 lines of `tests/*.rs` quote them, `grep -rn` MEASURED):

| Template | Example (probe) |
|---|---|
| `builtin method .<name>` | `unsupported builtin method .substring: s.substring(1)` |
| `argument count for .<name>` | `unsupported argument count for .split: s.split(",", 2)` (J105-TF1: that form is a row now; `x.toExponential(2)` still prints the template) |
| `builtin call <Ns>.<name>` | `unsupported builtin call Math.ceil: Math.ceil(x)` |
| `argument count for <Ns>.<name>` | `unsupported argument count for Math.round: Math.round()` |
| `argument count for <name>()` | `unsupported argument count for parseInt(): parseInt()` |
| `global <name>` | `unsupported global parseFloat: parseFloat`, `unsupported global eval: eval` |

`new Function("...")` is refused as `new Function` and `Function("return this")()` as
`call of a computed callee` today (MEASURED); VR's rows replace both. A `refuse` row prints
`unsupported <why>`; the templates above remain the answer when NO row exists. Builtin-specific sentences
that live in code (`argument count for structuredClone()`, `Object.prototype.hasOwnProperty.call with a key not proven a string or a number`, gone since J105-TF1: any key is `_js_has_own`) stay code in
DX2; a later unit may turn one into a `refuse` row only with the same bytes (J105-LM9 did for `Atomics.wait
other than a sleep on a fresh buffer`, the `why` of `atomics.wait`).

### 7.4 The byte-identical proof (DX2)

DX2 changes where the data lives, not one byte of output. Run each item with the base binary (DX2's base
SHA) and the DX2 binary, same flags, fresh scratch, and compare (`diff -r` of the output trees and of the
diagnostics; sha256 manifests in the report):

1. every test: `cargo test --locked --all-features` green with no test file changed except new ones;
2. the B3 closure: `scripts/adlc-b3-closure.py` output equal to `docs/adlc/b3-closure-outputs.json`;
3. the DR suites: the `tests/dr_*.rs` tests (in 1) and the DR-R16 replay (`docs/adlc/dr-r16.md`, 72/72 and
   the three output hashes equal);
4. bantamkit's 69 outputs: `.shiftwork/briefs-job105/J105-P-scripts/gen.sh <binary> <outdir>` from a
   detached bantamkit worktree at 7a760ea6, both binaries, `diff -r`;
5. ex-workflow's closure: `.shiftwork/briefs-job105/J105-P2-scripts/exwf_closure.sh` at 96f2ac0, both
   binaries: the same outputs and the same 40 refusal lines;
6. the corpus: CG's `scripts/corpus/run.py` outputs and refusal table equal (3005 lines at c99a814).

Any difference stops DX2 on that row.

### 7.5 When a migrated row's proof fails (DX3)

The research's V1-V10 show how often the naive word differs; some migrated rows will meet a hard value
where the helper answers differently from Node (ESTIMATE: a handful). For each failing row DX3 either
**fixes the helper** (a change in `python/crabpot/runtime.py` toward Node's answer, listed in CHANGELOG,
with the case that proves it; the B3 closure, bantamkit and ex-workflow trial reruns then show which
outputs moved and each must be explained) or **narrows the row** (a guard, or a smaller `arity`, plus a
`refuse` row for the rest, so the input is refused loudly). It never keeps a failing row silently and
never edits a proof's expected answer by hand. Every failure and its fix are listed in DX3's report for
the owner.

---

## 8. Runtime size

Each row names a helper; the helpers are runtime code and count against the runtime limits, the rows do
not (the TOML is embedded in the Rust binary, a few tens of KB, ESTIMATE). Owner ruling Q1 (2026-12-20):
the runtime splits into a core module plus lazily imported submodules (HP3): core RUNTIME <= 455,000 B and
shipped <= 309,000 B (MEASURED today 452,216 / 306,984), each submodule <= 150,000 B, total <= 650,000 B,
import time +5 ms at most. Checked on every PR by `cargo test` (`tests/dr_budget.rs`: `runtime_size` /
`shipped_size` hold the core, `submodule_sizes` each submodule, `total_size` all files; since J105-HP3) and
so by the driver's local-green gate. In
addition `tests/dictionary.rs` checks that every `py` a row names is defined in the runtime (core or a
submodule), and every rows PR states its byte delta per module in its description. Rows never name a
module: which submodule holds a helper is the runtime's own index (HP3).

---

## 9. Unit cut (sizes are ESTIMATES; one unit = one subagent session)

| Unit | What | Files it touches | Size |
|---|---|---|---|
| **DX2** loader + migration | `src/dictionary.rs` (serde schema of section 2, guard vocabulary, specificity and ambiguity checks, core layer only, `include_str!` list); the 92 rows and the name lists in `dictionary/ecma/*.toml`; every table reader in `lower.rs` switched to the dictionary; the byte-identical proof (7.4) | new `src/dictionary.rs` (~600 lines), `src/lib.rs`, `src/lower.rs` (-420 table lines, ~+150), new `dictionary/ecma/*.toml` (11 files, ~1,100 lines), new `tests/dictionary.rs` (load half), `docs/compiler/{dictionary,architecture}.md` | 1 unit |
| **DX3** verify + generator + proofs | `crabpot dict verify` (section 5), the generator, the canonicaliser embedded from CG2, `proofs/<id>.jsonl` + `.node.jsonl` for the 92 migrated rows and the name lists, helper fixes or narrowed/`refuse` rows (7.5), the Python half in `cargo test`, the gate row in `scripts/corpus/gate.py` | new `src/dictverify.rs` (~700), `src/cli.rs` (+80), `tests/dictionary.rs` (+200), `dictionary/proofs/**` (~184 files), `python/crabpot/runtime.py` (fixes only), `scripts/corpus/gate.py`, `docs/compiler/{dictionary,cli}.md` | 1 unit (a second if more than ~10 helpers need fixes) |
| **DX4** host layer | `[[meaning]]` rows in `--config`; `proof` / `node` on `[[adapter]]`; stamps; precedence, `override` and the load errors of 4.3; `[[facade]]` rows from K2a's patch (Q6) | `src/host.rs` (+200), `src/adapters.rs` (+30), `src/dictionary.rs` (+150, layers), `src/lower.rs` (facade hunk), `tests/host.rs` (+200), `docs/compiler/adapters.md`, this file's section 4.4 | 1 unit |
| DXR | independent review (incl. adversarial rows: ambiguous guards, a host override without proof, a stale stamp, a `binop` without types) | none (report) | 1 unit |
| DXX | fixes from DXR | as DXR finds | 1 unit |

DX2 and DX3 share one branch and one pull request (section 6); DX4 is its own pull request after it. Every
DX unit runs job105 COMMON 5's crabpot gates (fmt, clippy `-D warnings`, `cargo test --locked
--all-features` with CRABPOT_PYTHON 3.12.13) and, once CG's gate has merged, `scripts/corpus/gate.py`.

---

## Appendix A. The 92 rows and the name lists (MEASURED at c99a814)

Generated by `J105-DX1-scripts/inventory.py`; DX2 regenerates it at its base and diffs.

### A.1 `METHODS` -> `[[meaning]]` rows, `js = ".<name>"`

| # | id | JS name | helper | arity | returns (Ret) | callback | target file |
|---|---|---|---|---|---|---|---|
| 1 | `method.has` | `.has` | `_js_m_has` | [1, 1] | boolean (Bool) | - | `ecma/collection.toml` |
| 2 | `method.get` | `.get` | `_js_m_get` | [1, 1] | any (Any) | - | `ecma/collection.toml` |
| 3 | `method.set` | `.set` | `_js_m_set` | [2, 2] | any (Any) | - | `ecma/collection.toml` |
| 4 | `method.add` | `.add` | `_js_m_add` | [1, 1] | any (Any) | - | `ecma/collection.toml` |
| 5 | `method.includes` | `.includes` | `_js_m_includes` | [1, 1] | boolean (Bool) | - | `ecma/string.toml` |
| 6 | `method.startsWith` | `.startsWith` | `_js_m_startsWith` | [1, 2] | boolean (Bool) | - | `ecma/string.toml` |
| 7 | `method.split` | `.split` | `_js_m_split` | [1, 1] | array (List) | - | `ecma/string.toml` |
| 8 | `method.test` | `.test` | `_js_m_test` | [1, 1] | boolean (Bool) | - | `ecma/regexp.toml` |
| 9 | `method.every` | `.every` | `_js_m_every` | [1, 1] | boolean (Bool) | 0 | `ecma/array.toml` |
| 10 | `method.some` | `.some` | `_js_m_some` | [1, 1] | boolean (Bool) | 0 | `ecma/array.toml` |
| 11 | `method.find` | `.find` | `_js_m_find` | [1, 1] | any (Any) | 0 | `ecma/array.toml` |
| 12 | `method.map` | `.map` | `_js_m_map` | [1, 1] | array (List) | 0 | `ecma/array.toml` |
| 13 | `method.push` | `.push` | `_js_m_push` | [1, inf] | any (Any) | - | `ecma/array.toml` |
| 14 | `method.slice` | `.slice` | `_js_m_slice` | [0, 2] | any (Any) | - | `ecma/string.toml` |
| 15 | `method.join` | `.join` | `_js_m_join` | [0, 1] | string (Str) | - | `ecma/array.toml` |
| 16 | `method.sort` | `.sort` | `_js_m_sort` | [0, 1] | array (List) | 0 | `ecma/array.toml` |
| 17 | `method.entries` | `.entries` | `_js_m_entries` | [0, 0] | array (List) | - | `ecma/array.toml` |
| 18 | `method.codePointAt` | `.codePointAt` | `_js_m_codePointAt` | [0, 1] | any (Any) | - | `ecma/string.toml` |
| 19 | `method.indexOf` | `.indexOf` | `_js_m_indexOf` | [1, 2] | number (Num) | - | `ecma/string.toml` |
| 20 | `method.lastIndexOf` | `.lastIndexOf` | `_js_m_lastIndexOf` | [1, 2] | number (Num) | - | `ecma/string.toml` |
| 21 | `method.padStart` | `.padStart` | `_js_m_padStart` | [1, 2] | string (Str) | - | `ecma/string.toml` |
| 22 | `method.padEnd` | `.padEnd` | `_js_m_padEnd` | [1, 2] | string (Str) | - | `ecma/string.toml` |
| 23 | `method.repeat` | `.repeat` | `_js_m_repeat` | [1, 1] | string (Str) | - | `ecma/string.toml` |
| 24 | `method.toLowerCase` | `.toLowerCase` | `_js_m_toLowerCase` | [0, 0] | string (Str) | - | `ecma/string.toml` |
| 25 | `method.toUpperCase` | `.toUpperCase` | `_js_m_toUpperCase` | [0, 0] | string (Str) | - | `ecma/string.toml` |
| 26 | `method.replace` | `.replace` | `_js_m_replace` | [2, 2] | string (Str) | - | `ecma/string.toml` |
| 27 | `method.exec` | `.exec` | `_js_m_exec` | [1, 1] | match (Match) | - | `ecma/regexp.toml` |
| 28 | `method.reverse` | `.reverse` | `_js_m_reverse` | [0, 0] | array (List) | - | `ecma/array.toml` |
| 29 | `method.pop` | `.pop` | `_js_m_pop` | [0, 0] | any (Any) | - | `ecma/array.toml` |
| 30 | `method.filter` | `.filter` | `_js_m_filter` | [1, 1] | array (List) | 0 | `ecma/array.toml` |
| 31 | `method.toString` | `.toString` | `_js_m_toString` | [0, 1] | string (Str) | - | `ecma/object.toml` |
| 32 | `method.splice` | `.splice` | `_js_m_splice` | [1, inf] | array (List) | - | `ecma/array.toml` |
| 33 | `method.reduce` | `.reduce` | `_js_m_reduce` | [1, 2] | any (Any) | 0 | `ecma/array.toml` |
| 34 | `method.endsWith` | `.endsWith` | `_js_m_endsWith` | [1, 2] | boolean (Bool) | - | `ecma/string.toml` |
| 35 | `method.trim` | `.trim` | `_js_m_trim` | [0, 0] | string (Str) | - | `ecma/string.toml` |
| 36 | `method.values` | `.values` | `_js_m_values` | [0, 0] | array (List) | - | `ecma/array.toml` |
| 37 | `method.subarray` | `.subarray` | `_js_m_subarray` | [0, 2] | any (Any) | - | `ecma/buffer.toml` |
| 38 | `method.toFixed` | `.toFixed` | `_js_m_toFixed` | [0, 1] | string (Str) | - | `ecma/number.toml` |
| 39 | `method.match` | `.match` | `_js_m_match` | [1, 1] | any (Any) | - | `ecma/string.toml` |
| 40 | `method.charCodeAt` | `.charCodeAt` | `_js_m_charCodeAt` | [0, 1] | number (Num) | - | `ecma/string.toml` |
| 41 | `method.forEach` | `.forEach` | `_js_m_forEach` | [1, 1] | any (Any) | 0 | `ecma/array.toml` |
| 42 | `method.keys` | `.keys` | `_js_m_keys` | [0, 0] | array (List) | - | `ecma/array.toml` |
| 43 | `method.copyWithin` | `.copyWithin` | `_js_m_copyWithin` | [2, 3] | array (List) | - | `ecma/array.toml` |
| 44 | `method.delete` | `.delete` | `_js_m_delete` | [1, 1] | boolean (Bool) | - | `ecma/collection.toml` |
| 45 | `method.equals` | `.equals` | `_js_m_equals` | [1, 1] | boolean (Bool) | - | `ecma/buffer.toml` |
| 46 | `method.flatMap` | `.flatMap` | `_js_m_flatMap` | [1, 1] | array (List) | 0 | `ecma/array.toml` |
| 47 | `method.normalize` | `.normalize` | `_js_m_normalize` | [0, 1] | string (Str) | - | `ecma/string.toml` |
| 48 | `method.unshift` | `.unshift` | `_js_m_unshift` | [0, inf] | number (Num) | - | `ecma/array.toml` |
| 49 | `method.clear` | `.clear` | `_js_m_clear` | [0, 0] | any (Any) | - | `ecma/collection.toml` |
| 50 | `method.matchAll` | `.matchAll` | `_js_m_matchAll` | [1, 1] | array (List) | - | `ecma/string.toml` |
| 51 | `method.replaceAll` | `.replaceAll` | `_js_m_replaceAll` | [2, 2] | string (Str) | - | `ecma/string.toml` |
| 52 | `method.toExponential` | `.toExponential` | `_js_m_toExponential` | [0, 0] | string (Str) | - | `ecma/number.toml` |
| 53 | `method.at` | `.at` | `_js_m_at` | [0, 1] | any (Any) | - | `ecma/string.toml` |
| 54 | `method.findIndex` | `.findIndex` | `_js_m_findIndex` | [1, 1] | number (Num) | 0 | `ecma/array.toml` |
| 55 | `method.flat` | `.flat` | `_js_m_flat` | [0, 1] | array (List) | - | `ecma/array.toml` |
| 56 | `method.localeCompare` | `.localeCompare` | `_js_m_localeCompare` | [1, 1] | number (Num) | - | `ecma/string.toml` |
| 57 | `method.search` | `.search` | `_js_m_search` | [1, 1] | number (Num) | - | `ecma/string.toml` |

### A.2 `STATIC_CALLS` -> `[[meaning]]` rows

| # | id | JS name | helper | arity | returns (Ret) | callback | target file |
|---|---|---|---|---|---|---|---|
| 1 | `array.isArray` | `Array.isArray` | `_js_is_array` | [1, 1] | boolean (Bool) | - | `ecma/array.toml` |
| 2 | `number.isInteger` | `Number.isInteger` | `_js_number_is_integer` | [1, 1] | boolean (Bool) | - | `ecma/number.toml` |
| 3 | `json.stringify` | `JSON.stringify` | `_js_json_stringify` | [1, 1] | any (Any) | - | `ecma/json.toml` |
| 4 | `number.isNaN` | `Number.isNaN` | `_js_number_is_nan` | [1, 1] | boolean (Bool) | - | `ecma/number.toml` |
| 5 | `math.floor` | `Math.floor` | `_js_floor` | [1, 1] | number (Num) | - | `ecma/math.toml` |
| 6 | `math.abs` | `Math.abs` | `_js_abs` | [1, 1] | number (Num) | - | `ecma/math.toml` |
| 7 | `math.max` | `Math.max` | `_js_max` | [0, inf] | number (Num) | - | `ecma/math.toml` |
| 8 | `math.min` | `Math.min` | `_js_min` | [0, inf] | number (Num) | - | `ecma/math.toml` |
| 9 | `object.keys` | `Object.keys` | `_js_object_keys` | [1, 1] | any (Any) | - | `ecma/object.toml` |
| 10 | `object.entries` | `Object.entries` | `_js_object_entries` | [1, 1] | any (Any) | - | `ecma/object.toml` |
| 11 | `object.values` | `Object.values` | `_js_object_values` | [1, 1] | any (Any) | - | `ecma/object.toml` |
| 12 | `object.freeze` | `Object.freeze` | `_js_freeze` | [1, 1] | any (Any) | - | `ecma/object.toml` |
| 13 | `object.isFrozen` | `Object.isFrozen` | `_js_is_frozen` | [1, 1] | boolean (Bool) | - | `ecma/object.toml` |
| 14 | `object.getPrototypeOf` | `Object.getPrototypeOf` | `_js_get_prototype_of` | [1, 1] | any (Any) | - | `ecma/object.toml` |
| 15 | `string.fromCodePoint` | `String.fromCodePoint` | `_js_from_code_point` | [0, inf] | string (Str) | - | `ecma/string.toml` |
| 16 | `json.parse` | `JSON.parse` | `_js_json_parse` | [1, 1] | any (Any) | - | `ecma/json.toml` |
| 17 | `number.isFinite` | `Number.isFinite` | `_js_number_is_finite` | [1, 1] | boolean (Bool) | - | `ecma/number.toml` |
| 18 | `math.trunc` | `Math.trunc` | `_js_trunc` | [1, 1] | number (Num) | - | `ecma/math.toml` |
| 19 | `math.round` | `Math.round` | `_js_round` | [1, 1] | number (Num) | - | `ecma/math.toml` |
| 20 | `date.parse` | `Date.parse` | `_js_date_parse` | [1, 1] | number (Num) | - | `ecma/date.toml` |
| 21 | `object.hasOwn` | `Object.hasOwn` | `_js_object_has_own` | [2, 2] | boolean (Bool) | - | `ecma/object.toml` |
| 22 | `object.fromEntries` | `Object.fromEntries` | `_js_object_from_entries` | [1, 1] | any (Any) | - | `ecma/object.toml` |
| 23 | `date.now` | `Date.now` | `_js_now` | [0, 0] | number (Num) | - | `ecma/date.toml` |
| 24 | `object.assign` | `Object.assign` | `_js_object_assign` | [1, inf] | any (Any) | - | `ecma/object.toml` |
| 25 | `string.fromCharCode` | `String.fromCharCode` | `_js_from_char_code` | [0, inf] | string (Str) | - | `ecma/string.toml` |
| 26 | `number.isSafeInteger` | `Number.isSafeInteger` | `_js_number_is_safe_integer` | [1, 1] | boolean (Bool) | - | `ecma/number.toml` |
| 27 | `object.is` | `Object.is` | `_js_object_is` | [2, 2] | boolean (Bool) | - | `ecma/object.toml` |
| 28 | `array.from` | `Array.from` | `_js_array_from` | [1, 2] | any (Any) | 1 (code today, `lower.rs` static_call) | `ecma/array.toml` |
| 29 | `number.parseInt` | `Number.parseInt` | `_js_parse_int` | [1, 2] | number (Num) | - | `ecma/number.toml` |
| 30 | `math.fround` | `Math.fround` | `_js_fround` | [1, 1] | number (Num) | - | `ecma/math.toml` |

`date.now` is nondeterministic: its DX3 proof is a property proof (`type`, `integer`,
`near-wall-clock-ms`), not values.

### A.3 `GLOBAL_CALLS` -> `[[meaning]]` rows

| # | id | JS name | helper | arity | returns (Ret) | callback | target file |
|---|---|---|---|---|---|---|---|
| 1 | `global.BigInt` | `BigInt` | `_js_bigint` | [1, 1] | any (Any) | - | `ecma/global.toml` |
| 2 | `global.Number` | `Number` | `_js_number` | [0, 1] | number (Num) | - | `ecma/global.toml` |
| 3 | `global.String` | `String` | `_js_str` | [1, 1] | string (Str) | - | `ecma/global.toml` |
| 4 | `global.parseInt` | `parseInt` | `_js_parse_int` | [1, 2] | number (Num) | - | `ecma/global.toml` |
| 5 | `global.structuredClone` | `structuredClone` | `_js_structured_clone` | [1, 1] | any (Any) | - | `ecma/global.toml` |

### A.4 `JS_METHOD_NAMES` -> `[[names]] kind = "builtin-methods"`, by prototype

| prototype (target file) | count | names |
|---|---|---|
| String (`ecma/string.toml`) | 48 | `anchor`, `at`, `big`, `blink`, `bold`, `charAt`, `charCodeAt`, `codePointAt`, `concat`, `endsWith`, `fixed`, `fontcolor`, `fontsize`, `includes`, `indexOf`, `isWellFormed`, `italics`, `lastIndexOf`, `link`, `localeCompare`, `match`, `matchAll`, `normalize`, `padEnd`, `padStart`, `repeat`, `replace`, `replaceAll`, `search`, `slice`, `small`, `split`, `startsWith`, `strike`, `sub`, `substr`, `substring`, `sup`, `toLocaleLowerCase`, `toLocaleUpperCase`, `toLowerCase`, `toUpperCase`, `toWellFormed`, `trim`, `trimEnd`, `trimLeft`, `trimRight`, `trimStart` |
| Array (`ecma/array.toml`) | 30 | `copyWithin`, `entries`, `every`, `fill`, `filter`, `find`, `findIndex`, `findLast`, `findLastIndex`, `flat`, `flatMap`, `forEach`, `join`, `keys`, `map`, `pop`, `push`, `reduce`, `reduceRight`, `reverse`, `shift`, `some`, `sort`, `splice`, `toReversed`, `toSorted`, `toSpliced`, `unshift`, `values`, `with` |
| Map/Set (`ecma/collection.toml`) | 13 | `add`, `clear`, `delete`, `difference`, `get`, `has`, `intersection`, `isDisjointFrom`, `isSubsetOf`, `isSupersetOf`, `set`, `symmetricDifference`, `union` |
| RegExp (`ecma/regexp.toml`) | 3 | `compile`, `exec`, `test` |
| Number (`ecma/number.toml`) | 3 | `toExponential`, `toFixed`, `toPrecision` |
| Function (`ecma/function.toml`) | 3 | `apply`, `bind`, `call` |
| Object (`ecma/object.toml`) | 11 | `__defineGetter__`, `__defineSetter__`, `__lookupGetter__`, `__lookupSetter__`, `constructor`, `hasOwnProperty`, `isPrototypeOf`, `propertyIsEnumerable`, `toLocaleString`, `toString`, `valueOf` |
| Buffer (`ecma/buffer.toml`) | 1 | `equals` |
| **total** | **112** | |

### A.5 `OBJECT_PROTO_NAMES` -> `[[names]] kind = "object-prototype"` (`ecma/object.toml`)

12 names: `__proto__`, `__defineGetter__`, `__defineSetter__`, `__lookupGetter__`, `__lookupSetter__`,
`constructor`, `hasOwnProperty`, `isPrototypeOf`, `propertyIsEnumerable`, `toLocaleString`, `toString`,
`valueOf`.

### A.6 `is_mapped_global`'s literal names (not one of the five tables)

28 names: `globalThis`, `undefined`, `NaN`, `Infinity`, `Map`, `Set`, `WeakMap`, `WeakSet`, `Date`,
`Error`, `TypeError`, `RangeError`, `SyntaxError`, `Promise`, `RegExp`, `Symbol`, `Boolean`, `isNaN`,
`isFinite`, `parseFloat`, `Atomics`, `Float64Array`, `Buffer`, `console`, `process`, `setTimeout`,
`clearTimeout`, `queueMicrotask`. (`is_mapped_global` also answers true for every `GLOBAL_CALLS` name and
every `STATIC_CALLS` namespace; after DX2 those come from the rows.)
