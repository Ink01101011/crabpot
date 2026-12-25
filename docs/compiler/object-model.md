# The object model (1.0.0 specification)

Status: specification for crabpot 1.0.0 (job105 unit J105-OM0, 2026-12-22). Nothing here is
implemented yet. Units RF1, RF2, PM1 and PM2 build it; section 10 says which part each one builds.
Base: crabpot `main` at `5d30506` (job CF merged). The function model (`function-model.md`, FM1)
is the companion: FM2 and FM2b are on the FM branch at `d4124e8`, not on main, and FM3 is running.
This spec extends FM's `_js_this` convention and face table; it replaces none of FM's rules.
Line numbers are of `src/lower.rs` and `python/crabpot/runtime.py` at `5d30506`.

**Amendments to `J105-P6-report.md` (the split moved rows; section 10.2 has the reasons):**
- Descriptors on a function receiver go to PM1 (events, p-limit: 3 lines) and PM2 (zod's `_`, `Definition`: 4 lines), not RF1.
- 7 lines the P6 owner rules gave to RF/PM are not object-model work: `instanceof File` and `global File` (NG, 4), `instanceof Uint8Array` (FM4, 1), `instanceof Buffer` (BY, 1), `new Queue` (MO, 1).
- Two existing SILENT mismatches found here become red proofs: PM1 row 0 (o71) and RF2 row 0 (o76).

Evidence lives outside this repository, in bantamkit `.shiftwork/briefs-job105/J105-OM0-scripts/`:
- `probes/<name>/main.mjs` and `main.node.txt`: 76 probe programs with their recorded Node v26.13.0 answers;
- `run-5d30506-py{3.11,3.12,3.15}.tsv`: each probe compiled by crabpot `5d30506` on the three Pythons;
- `pyfacts.txt`: the CPython facts of section 2;
- `bench-object.txt`, `bench-alloc.txt`: the micro-benchmarks of section 8;
- `ledger-5d30506.tsv`, `ledger-om0-5d30506.tsv`, `ledger-om0-d4124e8.tsv`: the ledgers of section 1;
- `receivers.tsv`, `descriptors.tsv`: the receiver and descriptor kinds of section 2.4;
- `tools/`: the scripts that made all of these.

**MEASURED** means a command was run (the script is named). **ESTIMATE** means it was not. Every
JavaScript answer quoted is the recorded output of Node v26.13.0 for the probe named beside it. None
is written from memory, and a recorded answer is never edited.

---

## 0. The model, in plain words

In JavaScript every object can do more than hold keys and values:
- a property can be hidden from `Object.keys` or locked against writes (a *descriptor*);
- a property can be computed by a function when it is read (an *accessor*);
- a property's key can be a symbol instead of a string;
- an object can borrow the properties it lacks from another object (its *prototype*).

A Python `dict` can do none of this. Today crabpot keeps every plain object a `dict` and refuses
these four features.

The model keeps that choice wherever it is safe. An object stays a `dict`, at today's speed and
with today's emitted text, unless the compiler sees that it can meet one of the four features.
Only then is it created as the **loanword** `_JsObj`. `_JsObj` is a `dict` subclass: the ordinary
properties stay in the dict, and the rest goes in a small side record that exists only once it is
needed. Compiled class instances already are objects of their own (`_JsObject`), so they get the
same side record lazily, per instance, when used. Functions get a property table for their
expandos and their `prototype` object.

The compiler decides at the place where an object is created (its *allocation site*). A Python
object cannot change its type afterwards:
- CPython refuses to turn a `dict` into a subclass;
- on the 3.11 floor it even refuses to switch between two dict subclasses (section 2.2).

A value the compiler could not follow meets a descriptor at run time. If it is a plain `dict`, the
runtime does what JavaScript does when the result is an ordinary property, which is exact. Otherwise
it stops loudly with a named sentence. It never gives a different answer.

Function constructors (`function F() { this.x = 1 }` with `F.prototype.m = ...` and `new F`) become
FM's this-taking `def` plus a `prototype` object, and `new F` builds a `_JsObj` whose prototype is
that object. `Proxy` is a second loanword, `_JsProxy`, which every reflective helper routes to its
traps.

Bantamkit and ex-workflow use none of the four features in compiled code (section 2.4). Their
output stays byte-identical, apart from the shipped runtime.

---

## 1. Scope and ledger

### 1.1 The lines

The ledgers are **MEASURED** at two points. Both use the gate's classifier at the same SHA as the
binary.
- **main `5d30506` (this unit's start):**
  - the driver's gate result `driver-cf/gate/corpus-as_is.json`;
  - classified with `scripts/corpus/classify.py` at `5d30506` (`tools`: `J105-P6-scripts/ledger.py`);
  - the result is `ledger-5d30506.tsv`, 1213 lines. It is byte-identical to P6's `ledger-asis.tsv` (`cmp`);
  - P6's `owner.py` gives RF 130 and PM 223 there.
- **FM2b `d4124e8`:**
  - P6's `ledger-owned.tsv`, 1088 lines, reproduced byte for byte by re-running `owner.py`;
  - P6's owner rules give RF 140 and PM 240 there.

RF1, RF2, PM1 and PM2 all start after FM3, so `d4124e8` is the base they work from.

`tools/split.py` assigns every RF and PM line to a unit, grouped by meaning. The result is
`ledger-om0-<sha>.tsv`, one row per line: package, file:line:col, class, P6 owner, OM0 unit,
meaning and refusal.

| Unit | at `d4124e8` | at `5d30506` | Packages (`d4124e8`) |
|---|---|---|---|
| RF1 | 80 | 77 | zod 61, yaml 13, events 3, qs 3 |
| RF2 | 48 | 41 | lodash 31, zod 7, yaml 6, events 2, qs 2 |
| PM1 | 108 | 89 | lodash 82, events 17, yaml 4, picomatch 2, p-limit 2, zod 1 |
| PM2 | 137 | 137 | zod 132, yaml 5 |
| **object model** | **373** | **344** | |
| moved out (section 10.2) | 7 | 9 | NG 4, FM4 1, BY 1, MO 1 (+ FM2 2 at `5d30506`) |

Grouped by meaning (`split-d4124e8.txt`, lines at `d4124e8`):

| Meaning (section) | Unit | Lines |
|---|---|---|
| `Object.defineProperty`/`defineProperties` on an object (3) | RF1 | 35 |
| `Object.getOwnPropertyDescriptor(s)` (3) | RF1 | 13 |
| `Reflect.ownKeys` (3) | RF1 | 18 |
| `Object.getOwnPropertyNames`/`getOwnPropertySymbols` (3) | RF1 | 4 |
| `Symbol` as a value, well-known symbols (4) | RF1 | 8 |
| `Reflect` as a value (3.6) | RF1 | 2 |
| `Object` as a value: `Object.prototype`, `Object(v)`, `Object.getPrototypeOf` (5.5) | RF2 | 32 |
| `Function` as a value, native detection (7.2) | RF2 | 7 |
| lodash's native-detected `new Map`/`Set`/`WeakMap` (7.2) | RF2 | 5 |
| `Object.create(null)` (5.4) | RF2 | 3 |
| `new Proxy` (7.1) | RF2 | 1 |
| `this` in a function constructor or prototype method (6.1) | PM1 | 44 |
| `this.m()` of a prototype method (C05) (6.1) | PM1 | 9 |
| `new Stack`/`Hash`/`ListCache`/`MapCache`/`SetCache` (6.1) | PM1 | 12 |
| `F.prototype.m = ...` (6.2) | PM1 | 12 |
| `new x.constructor(...)`, `new Ctor`, `new object` (6.5; FM4's `_js_new` at run time) | PM1 | 11 |
| `Object.create(proto)` (5.2) | PM1 | 5 |
| `instanceof` a function constructor (6.3) | PM1 | 4 |
| descriptors on a function (6.7) | PM1 | 3 |
| expandos, picomatch's function with expandos (6.7) | PM1 | 4 |
| `new (A \|\| B)` (lodash) (6.5) | PM1 | 2 |
| `arguments` as a value (6.8) | PM1 | 2 |
| `new` of a class value (`new Class`, `new checks.$ZodCheck*`, `new NodeClass`, `new this`, ...) (6.5) | PM2 | 123 |
| zod's nested constructor functions (`Internals`, `_`) (6.4) | PM2 | 5 |
| `defineProperty` on a constructor (`name`, `init`, `Symbol.hasInstance`) (6.4) | PM2 | 4 |
| `instanceof` a class value / `Symbol.hasInstance` (6.3) | PM2 | 2 |
| `new (Internals as any)`, `new (_params?.Err ?? _Err)` (6.5) | PM2 | 2 |
| `class extends params.Parent` (6.6) | PM2 | 1 |

These are the lines before unmasking. zod's C13 cascade hides more lines behind the 123 `new Class` lines (P6
section 2), and each unit counts what it unmasks.

### 1.2 Two silent mismatches at `5d30506` (found by this unit)

Both were found with probes that compile today. Each is the red proof of the row that fixes it.

| Probe | JS | Node | crabpot `5d30506` (3.11.15, 3.12.13, 3.15.2) | Fixed by |
|---|---|---|---|---|
| o71 | `class K {}`; `const p = Object.getPrototypeOf(new K())`; `typeof p`, `p === K`, `Object.getPrototypeOf(p) === Object.prototype` | `object\|false\|true\|true\|true\|object` | `function\|true\|true\|false\|true\|object` (SILENT) | PM1 row 0 (5.3): a class's prototype is its own object, not the class |
| o76 | `'toString' in /(?<a>x)/.exec('x').groups`, `'constructor' in groups` | `false\|true\|false\|a` | `true\|true\|true\|a` (SILENT) | RF2 row 0 (5.4): a null-prototype object has no inherited names |

### 1.3 What stays refused, with its sentence and class

| Form | Sentence (printed as `unsupported <sentence>: <source>` at compile time, `crabpot: <sentence> is outside the subset` at run time) | Class |
|---|---|---|
| A write, define or delete on a builtin prototype (`Object.prototype.x = 1`, `Array.prototype.last = ...`): it changes every object, even for-in over `{}` (o36) | `changing a builtin prototype (<Name>.prototype)` | C12b |
| A non-default descriptor, a symbol key or a prototype change reaching a plain `dict` the compiler did not promote (section 2.3) | `a descriptor, symbol key or prototype change on an object created as a plain dict (allocation site not promoted)` | C12b |
| The same on an array (`Object.defineProperty(arr, 0, {writable: false})`, o03, o09) | `a non-default descriptor on an array` | C12b |
| `Object.setPrototypeOf(x, p)` on a compiled class instance or a builtin value | `changing the prototype of a class instance or builtin value` | C06b |
| A user-defined well-known symbol whose protocol is not modelled (`Symbol.species`, `match`, `matchAll`, `replace`, `search`, `split`, `unscopables`, `dispose`, `asyncDispose`) | `the well-known symbol Symbol.<name> as a property key` | C12b |
| A primitive wrapper object used beyond what section 5.6 models | today's `new String` (C12b) | C12b |
| Sloppy-mode code | MS's whole-module refusal (FM 4.1, unchanged) | C01 |

Every new sentence follows the house rules:
- a `NAMED` row in `scripts/corpus/classify.py`;
- a row in `tests/corpus_classify.rs` where the pinned table needs it;
- a line in `docs/compiler/subset.md`.

The unit that first prints the sentence adds all three. C14 stays 0.

---

## 2. Value kinds

### 2.1 Today, and the four new kinds

| JS value | Today (`5d30506`) | 1.0.0 |
|---|---|---|
| plain object `{...}` | `dict` | `dict`, unless promoted (2.3), then `_JsObj` |
| null-prototype object (match `groups`, module namespace) | `_JsNullProto(dict)` (`runtime.py` 402) | the same class; `Object.create(null)` makes one (5.4) |
| object with a prototype other than `Object.prototype` | refused | `_JsObj` with `_js_proto` set |
| compiled class instance | `_JsObject` subclass (3669) | the same, plus the lazy `_js_side` (2.5) |
| a class's prototype (`K.prototype`, `Object.getPrototypeOf(k)`) | the class itself (SILENT, o71) | a per-class stand-in object `_JsClassProto` (5.3) |
| function | `def` (FM: plain, this-taking or loanword face) | the same `def`; its properties in a function-property table (6.7) |
| `Object.prototype` | `_JsPrototype("Object.prototype")` stand-in (4577) | the same name `_JS_OBJECT_PROTOTYPE`, now a real object with FM's method values (5.5) |
| symbol | `_JsSymbol` (3739), refused as a key | `_JsSymbol`, a key in side records; well-known symbols are runtime singletons (4) |
| proxy | refused | `_JsProxy` / `_JsProxyFn` (7.1) |

### 2.2 Why a `dict` subclass, chosen at the allocation site

CPython facts on 3.11.15, 3.12.13 and 3.15.2 (`tools/pyfacts.py`, `pyfacts.txt`). They decide the
representation.

| Fact | 3.11.15 | 3.12.13 | 3.15.2 | Consequence |
|---|---|---|---|---|
| py01: `d.__class__ = Sub` on a `dict` | `TypeError: __class__ assignment only supported for mutable types or ModuleType subclasses` | same | same | a `dict` can never be promoted in place |
| py02: switch between two dict subclasses with the same slots | `TypeError: __class__ assignment: 'Q' object layout differs from 'P'` | allowed | allowed | no class switching at all: one loanword class with mutable state, because the floor refuses it |
| py06: `id()` of three temporaries | equal | equal | equal | an `id`-keyed table is unsound unless it keeps the object alive |
| py07: `weakref.ref({})` | `TypeError: cannot create weak reference to 'dict' object` | same | same | a side table cannot hold a plain dict weakly |
| py08: a dict subclass is weakly referable | yes | yes | yes | `_JsObj` can be a weak key (WeakMap, the function-property table) |
| py09: `isinstance(sub, dict)`, `type(sub) is dict` | True, False | same | same | every `type(x) is dict` fast path skips `_JsObj`; every `isinstance(x, dict)` branch must be audited (2.6) |
| py05: an overriding dict subclass under `json.dumps`, `{**o}`, `dict(o)`, `o.copy()` | overrides honoured | same | same | not relied on: `_JsObj` overrides nothing (2.4) |

The rejected alternatives:

1. **An `id`-keyed side table for plain dicts.** Today's `Object.freeze` does this (`_JS_FROZEN`, 3971).
   It keeps each frozen value alive so the `id` cannot be reused. For descriptors that is unsound or a leak:
   - zod defines `_zod` on every schema and `error`/`issues` on every failed parse result (`parse.ts:103-105`), so every such object would leak;
   - a getter must run on reads. Every read path, including the compiled `d["k"]` fast paths of proven dicts, would then need a table check. That changes bantamkit's emitted bytes and makes every program pay.
2. **A wrapper object around a `dict`.** Every existing dict path, and every `type(x) is dict` fast path, would miss it, and identity (`===`) would have to unwrap.

`_JsObj` is a `dict` subclass with class-level defaults and no `__slots__`:
- `_js_side = None`;
- `_js_proto = _JS_OBJECT_PROTOTYPE`.

A per-instance `__dict__` is made only when one of them is set. MEASURED (`bench-alloc.txt`):
- `_JsObj({...})` costs 59-99 ns against a literal's 21-39;
- a slotted variant with a helper costs 84-113 ns, and one with `__init__` 118-158.

`_JsNullProto` has `__slots__ = ()`, so a null-prototype object that later needs a descriptor cannot become a `_JsObj`.
That case is decided at its allocation site too (5.4).

### 2.3 Which allocation sites are promoted (rule P) and what an unfollowed value does (rule R)

**Rule P.** An object-creating expression is emitted as `_JsObj` (fact `jsobj`, never `dict_`) if
any of these holds:
1. **Its own syntax needs it:**
   - a `__proto__: v` key (5.6);
   - an accessor in the literal (SY2's `get`/`set`);
   - a computed key not proven a string or number (it may be a symbol);
   - `Object.create(p)` with `p` neither `null` nor `Object.prototype` (5.2);
   - `new F` of a function constructor (6.1);
   - a function's `prototype` object (6.2).
2. **It is followed to a reflective write.** The module's fixpoint (`lib.rs` re-lowers until nothing changes) proves the value reaches the receiver of a reflective write with a non-default effect. It may get there through locals, a module function's returns or `this`. The reflective writes are:
   - `Object.defineProperty`/`defineProperties` whose descriptor is not compile-time default (below);
   - `Object.setPrototypeOf`, an `x.__proto__ = p` write;
   - a symbol-keyed write `o[sym] = v` (J105-G1F: also `o[sym]++` and a destructuring target `[o[sym]] = [v]`);
   - `Object.seal`/`preventExtensions`.
3. **Unit fallback, until TF2.** The compile unit (one crabpot invocation: a package) contains a reflective write with a non-default effect whose receiver the fixpoint does not follow to its allocation sites (a parameter, a property read, a call result). Then every allocation site in the unit that can reach such a write is promoted: an object literal, `Object.create(null)`, `new Object()` and `Object.fromEntries(...)` (the last two since J105-G1CXa, which also follows them in P.2). A `JSON.parse(...)` is a site of P.2 only (J105-EV3): followed by a name to a reflective write it is written `_js_xp_parsed(_js_json_parse(...))`, which makes the outermost plain object a `_JsObj`; what it holds, and one the name does not follow (a parameter, a property), stays a `dict` and keeps rule R's loud stop. The compiler reports the sites that caused it (`--explain`-style note in the build output), so TF2 can follow them.
   - **J105-G1C row 1:** the host `Object` or `Reflect` read as a value that goes somewhere (passed, bound, stored, returned; not an operand of `==`/`===`/`!=`/`!==` or `typeof`) is such a site: through it any call of the unit may be a reflective builtin (lodash-es `func = getNative(Object, 'defineProperty'); func({}, '', {})`, events `var R = typeof Reflect === 'object' ? Reflect : null`), a write the lowering never sees (`src/lower/reflect_values.rs`). bantamkit and ex-workflow read neither as a value.
   - **J105-G1CXa, per literal, not per unit** (`src/lower/reflect_flow.rs`). One walk of each module's syntax builds a value-flow graph (bindings, allocation sites, arguments to parameters of the module's own functions; no order, no paths). A site stays a `dict` only when every use of its value is one of these, and nothing else:
     - **D1:** a read or write of a property (a key that may be a symbol only in a unit that names no `Symbol`), `in`, `delete`, for-in, a spread source, an `Object.assign` source, a static that only reads (`Object.keys`, `values`, `entries`, `hasOwn`, `is`, `isFrozen`, `getOwnPropertyDescriptor`, ..., `Reflect.ownKeys`, `has`), `Object.freeze`, `JSON.stringify` without a replacer function, comparison, `typeof`, a conversion to a string or number (a conversion or `JSON.stringify` of an object that may have its own `toString`, `valueOf` or `toJSON` promotes: the function gets it as `this`);
     - **D2:** a descriptor: the third argument of `defineProperty`, a value in the second of `defineProperties` / `Object.create`;
     - **D3:** an argument of a function of the module that is never reassigned and never reads `arguments`, whose parameter is itself used only so;
     - **D4:** the prototype argument of `Object.create(o)`, in a unit whose text names neither `getPrototypeOf` nor `__proto__`.

     Every other use promotes: an argument of any other call (E1), a returned, thrown, yielded or exported value (E2), a value stored in a property, an element or a field (E3), `this` of a method call (E4), and any form the walk does not know. A module with a statement it does not know (`with`, `enum`, `namespace`, a decorator, `eval`), or that declares a host name the walk relied on (`Object`, `JSON`, ...), keeps no `dict`.
   - **J105-G1CXa, fewer sites.** `Object` / `Reflect` as a value is no site when every use of the value is a comparison, a test or a read of a member that writes nothing (events `R.apply`, `R.ownKeys`); `root.Object`, `globalThis.Reflect` and `const { Object: O } = root`, whatever `root` is, are sites when the value goes anywhere else. MEASURED on the corpus packages (causes per package): lodash-es 71 -> 10, events 1 -> 0, semver 6 -> 0, yaml 16 -> 12, zod 68 -> 59.
   - **J105-G1CXd, `Object.create(p)`** is an allocation site too: with `Object.prototype` it answers a plain object. So is `create(p)` where every binding of the name `create` in the module is `Object.create` (lodash-es `var objectCreate = Object.create`). A promoted one is written `Object.create(p, {})`: the same meaning in JS, and the runtime answers a `_JsObj` (or the class's instance), never a `dict`. A site not promoted keeps its text. Not a site: a `p` that is only ever a literal of the module (the answer is a `_JsObj` as it is). Not followed: a name that may hold another function, `create?.(p)`, `create(...a)`, an explicit second argument `undefined` (they keep rule R's loud stop).
   - **J105-TF2X row 4:** a receiver written as, or a local name bound only to, a function, an arrow, a class or a `new` result is never an object literal of the unit, so it puts the unit on no fallback (a name also bound to literals promotes those, P.2). A constructor that answers an object of its own leaves a `dict` rule R stops on loudly, never a wrong answer. Corpus: p-limit leaves the fallback (2 sites), yaml 3 -> 2 sites, zod 41 -> 39.

A **compile-time default descriptor** is an object literal with exactly these keys:
- `value`;
- `writable: true`, `enumerable: true` and `configurable: true`, each as the literal `true`;
- no `get`/`set` and no spread;
- the key's fact proves a string or a number.

It never promotes. It is emitted `_js_define_data(o, k, v)`, which on any receiver is exactly what
JS does for that descriptor:
- on a `dict`, an own data property, `__proto__` included as a key: `dict.__setitem__`, unless the
  dict is frozen (o10's texts);
- on a `_JsObj`, the same unless a non-configurable property is there (`Cannot redefine property: k`, o02);
- on an array, an index write or an append; a hole is refused, as today;
- on a class instance, its attribute.

Bantamkit's `runtime-ts/src/pyjson.ts:117,135` and lodash's `_baseAssignValue` use exactly this form.

**Rule R (run time, a receiver the compiler did not promote).** `Object.defineProperty(o, k, d)`
where `o` is a plain `dict` (a host value, `JSON.parse`, a runtime builtin's result, or a literal of
a unit that did not promote):
1. The runtime computes ValidateAndApplyPropertyDescriptor against the dict, where every existing key is a default data property.
2. If the result is a default data property, it writes the dict. This is exact: for example `{value: 2}` on an existing key keeps writable, enumerable and configurable as they were (o15).
3. If the result is a TypeError (a frozen dict), it raises V8's text (o10).
4. Anything else stops loudly with the section 1.3 sentence.

The same rule applies to `Object.setPrototypeOf(dict, p)`:
- `p === Object.prototype` is a no-op;
- anything else stops loudly.

**MEASURED, the corpus sites** (`receivers.tsv`, `descriptors.tsv`; a heuristic script over the
sources, checked by eye). Of the 41 `defineProperty`/`defineProperties` sites in the RF/PM ledger:

| Descriptor kind | Count | Notes |
|---|---|---|
| compile-time default | 6 | zod `errors.ts:314,393,462`, `util.ts:395`; yaml `addPairToJSMap.ts:30`, `merge.ts:85`. Never promote |
| a descriptor variable | 8 | `_zodDesc`, `errorDesc`, `_issuesDesc`, ... |
| an accessor | 9 | |
| data with `enumerable` false | 3 | |
| data with all three false (`{ value }`) | 12 | |
| spread descriptor | 2 | |

The receivers:
- a parameter (or outer binding): 16;
- a local: 12;
- `this` of a class: 6;
- a function or class value: 6;
- an object literal: 1.

Of the 16 parameter receivers, 4 are compile-time defaults. The other 12 are all in zod, so with
rule P.3 only zod's unit promotes everything (ESTIMATE until RF1's pre-pass prints the list).
Yaml's two parameter sites are default.

**TF2 (allocation-site facts, item 4)** replaces rule P.3 with interprocedural flow. It follows a
parameter's call sites within the unit to their allocation sites. TF2 measures two counts on the
corpus and reports both, aiming at 0:
- the run-time rule-R stops: RF1 adds a counter, `CRABPOT_COUNT_RULE_R=1`, which prints the site of each stop to stderr;
- the units still on the fallback.

### 2.4 The `_JsObj` invariant (what every helper may rely on)

- **The dict storage** holds exactly the own properties that are *plain*: a string key, data,
  writable, enumerable and configurable, in their JS order relative to each other.
- **`_js_side`** is `None`, or an `_JsSide` record:
  - `props`: a key mapped to a `_JsProp(value | get, set, flags)`, for every other own property (string or symbol key);
  - `order`: the full own-key insertion order, kept only once a non-plain key exists;
  - `extensible`, `sealed`, `frozen` flags.
- **`_js_proto`**:
  - `_JS_OBJECT_PROTOTYPE` (the default, a class attribute);
  - `None` (null);
  - another `_JsObj`, a function's prototype object or a `_JsClassProto`.

So a `_JsObj` with `_js_side is None` and the default prototype is, for every own-property
operation, exactly a dict. The helpers test that first and take the dict path. Every other case goes
to `_object.py`.

`_JsObj` overrides no dict method. C-level iteration (`json.dumps`, `{**o}`, `list(o)`) therefore
sees only the plain part. That part is the answer for `Object.keys`, spread and JSON only when
`_js_side is None`, so the helpers never hand a `_JsObj` with a side record to them. That is the
audit of 2.6.

### 2.5 Compiled class instances (`_JsObject`) and functions

A compiled class instance gets `_js_side` lazily: it is a class attribute `None` until the first
non-default define on that instance.
- A non-enumerable or non-writable **data** property keeps its value as the instance attribute. Reads in method bodies (`self.x`) stay fast. Its flags are in `_js_side`.
- `__setattr__` (3690, already a Python-level override for `Object.freeze`) checks `_js_side` for read-only and setter-backed keys.
- An **accessor** property is not an attribute. `_JsObject.__getattr__` (3683, called only when normal lookup fails) runs the getter from `_js_side` with `_js_this=self`.
- yaml's `Object.defineProperty(this, 'schema', { value, writable: true })` (`YAMLMap.ts:86`) is therefore a plain attribute plus one flag.

Functions keep their identity (FM 2.3). Their own properties live in `_JS_FN_PROPS`, a
`weakref.WeakKeyDictionary`:
- Python functions are weakly referable;
- a callable that is not (a mypyc native function) falls back to a strong dict, as FM's face table does.

Each entry is an `_JsSide`, plus the lazy `prototype` object (6.2). FM's `_JS_FN_FACE` keeps `name` and `length`.
`Object.defineProperty(f, "name", {value})` updates the face (o22: `renamed`; `f.toString()` stays the source text).

### 2.6 The audit RF1 owns

Every `isinstance(x, dict)` and `type(x) is dict` in the runtime is decided for `_JsObj`. At
`5d30506`:
- `runtime.py`, `isinstance(..., dict)`, 24 sites: lines 490, 798, 974, 1022, 1083, 1424, 2221, 3468,
  3981, 3997, 4606, 4629, 4727, 4815, 4970, 5088, 5147, 5192, 5621, 6192, 6488, 6531, 6740 and 9076;
- `runtime.py`, `type(x) is dict` / `kind is dict`, 17 sites: lines 108, 139, 446, 646, 666, 785,
  2106, 4752, 4768, 5051, 5107, 6503, 6519, 6876, 6926, 7930 and 7979;
- `_binary.py`: lines 95, 324 and 341.

For each site RF1 records one of three verdicts in its report:
- (a) correct as it is, by the invariant of 2.4;
- (b) routed: `type(x) is _JsObj` goes to `_object.py`;
- (c) the site refuses a `_JsObj`.

A site left out is a review blocker.

---

## 3. Descriptors

### 3.1 The meaning, as a dictionary entry

`Object.defineProperty(o, k, d)` means:
- ToPropertyDescriptor(d);
- ToPropertyKey(k);
- then ValidateAndApplyPropertyDescriptor (ECMA-262 10.1.6.3).

Its Python form is the row `object.defineProperty` → `_js_define_property(o, k, d)`, with the
loanword `_JsObj`/`_JsSide`. The proofs are o01-o17, o66, o67 and the row's `proof`/`.node.jsonl`.

**Defaults** (o01). A new property defined with `{ value: 2 }` is:
- `value=2,writable=false,enumerable=false,configurable=false`;
- absent from `Object.keys`, JSON and spread;
- present in `getOwnPropertyNames` (`["a","x"]`).

**Redefinition** (o02, o15):
- redefining a non-configurable property with a different value, enumerability or kind throws `TypeError: Cannot redefine property: x`;
- an identical redefinition succeeds (o02 answers `[object Object]`);
- a non-configurable writable property may change its value, and may go from `writable` true to false but not back (o15: `2`, then `Cannot redefine property: x`);
- the comparison is SameValue: `NaN` redefines to `NaN` (`ok`), `-0` does not redefine to `0` (`Cannot redefine property: z`).

**Key order** (o66):
- redefining a property's attributes keeps its position;
- delete and re-add moves it last (`["b","h","a"]`).

**`defineProperties`** (o13) collects every descriptor first, then defines in key order. A failure
part-way leaves the earlier ones defined (`["b","a"]` after `Cannot redefine property: b`).

**V8's texts** (all recorded):

| Case (probe) | Text |
|---|---|
| redefine a non-configurable property (o02) | `TypeError: Cannot redefine property: x` |
| write a read-only property in strict code (o03) | `TypeError: Cannot assign to read only property 'x' of object '#<Object>'` |
| ... of an array (o03), a class instance (o03), a function (o22) | `... of object '[object Array]'`; `... of object '#<K>'`; `... of function 'function f(a, b) { }'` (the function's source text) |
| write through an inherited read-only property (o14, o69) | `TypeError: Cannot assign to read only property 'r' of object '#<Object>'` (no own property is made) |
| write a getter-only accessor (o14) | `TypeError: Cannot set property x of #<Object> which has only a getter` |
| delete a non-configurable property (o03, o16) | `TypeError: Cannot delete property 'x' of #<Object>`; `... 'length' of [object Array]`; `... 'prototype' of function Object() { [native code] }` |
| `get: 1` / `set: 'a'` (o04) | `TypeError: Getter must be a function: 1` / `Setter must be a function: a` |
| value and get together (o04) | `TypeError: Invalid property descriptor. Cannot both specify accessors and a value or writable attribute, #<Object>` |
| descriptor not an object (o04) | `TypeError: Property description must be an object: 1` (`: undefined` when missing) |
| target not an object (o04) | `TypeError: Object.defineProperty called on non-object` |
| define on a non-extensible object (o10) | `TypeError: Cannot define property y, object is not extensible` |
| add by assignment to a non-extensible object (o10) | `TypeError: Cannot add property q, object is not extensible` |
| array `length` set below 0 (o09) | `RangeError: Invalid array length` |

The function text quotes the function's source. For a compiled function crabpot has DR20's sidecar
text (FM 5.4). Without an entry the write stops loudly instead of guessing.

### 3.2 Accessors

- A getter runs with `this` = the receiver of the read, which may be an object that inherits the accessor (o05: `der`). It is called as FM's this-taking `def` with `_js_this=receiver`.
- A setter runs the same way: o05's `der.who = 'set'` writes `der.v`, and no own `who` is made.
- `Object.assign` and spread read a source's getters and copy the *value* (o07, o68: the copy's descriptor is a plain data property).
- `Object.assign` *invokes* the target's setters (o07: `get,set:7,get`).
- A getter's own `name` is `get g` and a setter's `set g`; a symbol-keyed one is `get [sy]` (o70). Its `length` is 0 / 1, and it has no `prototype`.
- zod's `defineLazy` (o67) replaces its accessor with a data property from inside its own setter. The result is `value=set,writable=false,enumerable=false,configurable=true`, and a later write throws.

### 3.3 Enumerability in every reflective read

Each of these reads only enumerable own properties (o06, o18, o24, o68):
- `Object.keys`, `values`, `entries`;
- `for-in` (own, then the chain: 5.7);
- `JSON.stringify`, which also skips symbol keys and invokes enumerable getters (o18: `{"a":1,"g":{"n":2}}`);
- spread `{...o}`, which copies enumerable symbol keys too (o24: `a,Symbol(s)`);
- `Object.assign`, which copies symbols too.

`getOwnPropertyNames` includes the non-enumerable string keys. `Reflect.ownKeys` also includes the
symbols. `in` and `hasOwnProperty` see non-enumerable keys (o19). `propertyIsEnumerable` reports the
flag (o19: `false` for `ne`, `true` for `acc`, `false` for an inherited key).

A class instance's own keys are its fields in assignment order (o75: `_x,y`). Today
`JSON.stringify(k)` of a class instance is LOUD (o75: `crabpot: JSON.stringify of _K is outside the
subset`). RF1 answers it, by the same enumerable-own rule, from `_js_own_property_names` (4628) plus
`_js_side`.

### 3.4 Own-key order (`Reflect.ownKeys`, `OrdinaryOwnPropertyKeys`)

o08: `2,10,4294967294,b,-1,a,4294967295,01,Symbol(s2),Symbol(s1)`:
- array-index keys ascend first, up to 2^32 - 2: `4294967295` is not an index;
- then the other strings in insertion order (`-1`, `01` are strings);
- then the symbols in insertion order.

`_js_own_keys` (2176) already orders the strings. RF1 adds the symbol tail from `_js_side.order`.

### 3.5 Integrity levels

`Object.freeze` is modelled today for `dict`, `list` and `_JsObject` (3974). `seal`,
`preventExtensions`, `isSealed` and `isExtensible` are not. RF1 adds them:
- on a `_JsObj` or a class instance they are side-record flags;
- on a plain `dict`, `Object.freeze` keeps today's `_JS_FROZEN` table, which is unchanged for bantamkit;
- `seal` and `preventExtensions` on a plain dict follow rule R (they promote by rule P.2 where the fixpoint follows them).

`getOwnPropertyDescriptor` of a frozen plain dict's key answers
`value=1,writable=false,enumerable=true,configurable=false` (o10).

The texts (o10, o69):
- a sealed property can be written but not deleted: `Cannot delete property 'y' of #<Object>`;
- a non-extensible object refuses additions: `Cannot add property q, object is not extensible`;
- `Object.setPrototypeOf` on one throws `#<Object> is not extensible`.

### 3.6 `Reflect` (every method, o20)

`Reflect` is a namespace value (RF1's `global Reflect` row). Each method is a row with the
ECMA-262 algorithm. The methods that report failure answer `false` and do not throw:

| Method | Recorded |
|---|---|
| `get(o, k, receiver)` | the getter runs with `this` = receiver (`recv`) |
| `set` | `false` on a read-only property; `true` and written otherwise (`false\|true`, then `o.a` is `2`); through an inherited read-only property `false` (o14) |
| `defineProperty` | `false` instead of `Cannot redefine` |
| `has` | sees the chain (`Reflect.has(o, 'toString')` `true`) |
| `deleteProperty` | `false` on a non-configurable property (o16) |
| `getPrototypeOf`, `setPrototypeOf` | `setPrototypeOf` answers `false` on a non-extensible object |
| `apply(f, this, args)` | `3` |
| `construct(F, args, newTarget)` | `.a` is `5`; with a third argument the instance's prototype is `newTarget.prototype` (`true`) |
| `isExtensible`, `preventExtensions` | `true`, `true`, `false` |
| `ownKeys`, `getOwnPropertyDescriptor` | as Object's, but a non-object throws |

The texts:
- `Reflect.getOwnPropertyDescriptor called on non-object`;
- `Reflect.ownKeys called on non-object`;
- `Reflect.get called on non-object`;
- `Reflect.apply(1)`: `Function.prototype.apply was called on 1, which is a number and not a function`;
- `Reflect.construct(() => 1, [])`: `() => 1 is not a constructor`.

### 3.7 Arrays and descriptors

An array's `length` is `value=2,writable=true,enumerable=false,configurable=false` (o09).
- `defineProperty(a, 5, ...)` past the end grows `length` to 6 and leaves holes (`["0","1","5"]`).
- A read-only `length` makes `push` and `length =` throw `Cannot assign to read only property 'length' of object '[object Array]'`.

crabpot's arrays are `list`s (holes only through `_JsHoleyArray`). So:
- a default define at an index within the array or at its end is the index write (rule P's `_js_define_data`);
- `getOwnPropertyDescriptor` of an index or `length` answers the recorded shapes;
- any other descriptor on an array stops loudly (1.3).

No corpus line needs more (ledger: 0 array receivers).

---

## 4. Symbol keys

### 4.1 Symbols as values (o23, o29)

- `typeof s` is `symbol`.
- `String(s)` and `s.toString()` are `Symbol(a)`. `s.description` is `a`, and `Symbol().description` is `undefined`.
- `Symbol.for('x') === Symbol.for('x')`, and `Symbol.keyFor` answers `x` (or `undefined` for a non-registered symbol).
- `typeof Object(s)` is `object` (a wrapper: 5.6).
- `new Symbol()` throws `TypeError: Symbol is not a constructor`.
- An implicit conversion throws V8's catchable TypeError:
  - `s + ''` and a template give `Cannot convert a Symbol value to a string`;
  - `+s` gives `Cannot convert a Symbol value to a number`.
  - Today these are LOUD (o72: `crabpot: converting a Symbol to a string is outside the subset`). RF1 makes them V8's.

`Symbol` read as a value is a callable object with the rows `Symbol(...)`, `Symbol.for`,
`Symbol.keyFor` and the well-known members. The well-known symbols are runtime singletons,
`_JsSymbol("Symbol.iterator")` and so on (o23: `String(Symbol.iterator)` is
`Symbol(Symbol.iterator)`, and its description is `Symbol.iterator`). Node v26.13.0 has 15 (o29):
`asyncDispose, asyncIterator, dispose, hasInstance, isConcatSpreadable, iterator, match, matchAll,
replace, search, species, split, toPrimitive, toStringTag, unscopables`.

J105-G1C row 2: `Symbol.prototype` is one promoted plain object (`_JsObj`), made at its first read, which
`Object.getPrototypeOf(symbol)` also answers. Its own properties are V8's, in V8's key order, each
non-enumerable and configurable: `constructor` (the `Symbol` value), `toString`, `valueOf`, the getter
`description`, `[Symbol.toStringTag]` (`"Symbol"`) and `[Symbol.toPrimitive]`. Each method takes its `this`
(lodash's `symbolProto.toString.call(sym)`, `symbolValueOf.call(sym)`), has V8's text, `name` and `length`, and
throws V8's TypeError (`Symbol.prototype.valueOf requires that 'this' be a Symbol`) for any other `this`. Every
other answer about it (keys, descriptors, JSON, `in`) is the one any `_JsObj` gives. It lives in `_class.py`
beside the accessor literal it is built like: `_object.py` is at its 150,000 B limit, and a submodule of its own
needs a line of the core's index (`runtime.py`, not this unit's to edit). A module that names `Symbol` passes
`o.toString()` its callee text (`_js_text`, as a module that can make a null-prototype object does), so an object
whose own `[Symbol.toPrimitive]` is not its `toString` answers `o.toString()` by [[Get]] of `toString` (at
39b82ad8 `({toString() {return 'a'}, [Symbol.toPrimitive]() {return 'b'}}).toString()` answered `b`). Still
loud: a symbol's method read as a value (`s.toString === Symbol.prototype.toString`), `s.valueOf()` called on
the symbol, and `Object(symbol)`.

### 4.2 Symbols as keys

A symbol-keyed property lives in `_js_side.props`, never in the dict storage. A function's (J105-EV3) lives in its property table (6.7), so `f[sym]`, `in`, `Object.hasOwn`, `Object.getOwnPropertySymbols`, `Object.assign`, a spread, a rest pattern and `delete` see it (a literal that stays a `dict` stops on it, rule R). A well-known symbol other than `toStringTag` and a defined `hasInstance` stops loudly when stored on a function: its reader (ToPrimitive, iteration, `concat`, `match`) does not look there. A class's stays a loud stop. A symbol-keyed write
promotes its receiver's allocation site (rule P.2).

J105-G1C row 5: in a compile unit one of whose modules names `Symbol` (an identifier read, not a word in a
string or comment), a computed-key write `o[k] = v` whose key is not proven a string or a number (a literal,
a template without expressions, or a name whose fact says so) may be a symbol-keyed write, and is a site of
rule P like `o[sym] = v`: P.2 when the receiver is followed, else P.3 (events' `events[type] = listener`
on the `Object.create(null)` it keeps in `this._events`, `type` a symbol its caller made). A unit that names
no `Symbol` makes no symbol, so such writes note nothing there (bantamkit and ex-workflow name none); a
symbol made in another unit and written into this one's `dict` stays rule R's loud stop.
J105-G1CXa: such a write is no site when its key is only ever a string, number, boolean, `null` or `undefined` (a name
bound only to literals or to arithmetic, a for-in variable, `i++`) or its receiver only ever an array or typed array
(a symbol write there is loud as it is); when its receiver is only ever literals (`const t = exports.t = {}`), it is a
P.2 site of those. J105-G1F: `o[k]++` and a destructuring target `[o[k]] = [v]` with such a key are sites only where
the receiver is followed; elsewhere a symbol key there stays rule R's loud stop. In a unit that names no `Symbol`, a write with a key not proven a string or a number still promotes
the unit's `Object.create(null)` sites that leave their function: such a table's keys may be given by a caller compiled
in another unit (events' `emitter.on(sym, listener)`). An object literal there stays rule R's loud stop.

| Read (o24, o32, o68) | Symbols |
|---|---|
| `JSON.stringify`, `Object.keys`, `entries`, `for-in` | skipped |
| spread, `Object.assign` | copied (enumerable ones) |
| `Reflect.ownKeys`, `getOwnPropertySymbols` | listed, in insertion order, after the strings |
| `s in o`, `o[s]` | own and chain |

`sym in base` on a plain dict stays `_js_in_symbol` (CM). A dict never holds a symbol key.

### 4.3 Well-known symbols and the Python protocols

| Symbol | Who consults it | Python form | Proof |
|---|---|---|---|
| `Symbol.iterator` | `for-of`, spread, `Array.from`, destructuring | a compiled class's `*[Symbol.iterator]` is SY1's `__iter__`. On a `_JsObj` or a side record, `_js_iter(x)` finds the method along the chain, calls it with `_js_this=x`, and drives `next()` | o27: `[0,1,2]`; generator method `["a","b"]`; `{} is not iterable`; `{(intermediate value)} is not iterable` (V8 prints a literal callee that way); `Result of the Symbol.iterator method is not an object`; the key is not in `Object.keys` (`["n"]`) |
| `Symbol.asyncIterator` | `for await` | AS1's loop, the same lookup | o29: `function` |
| `Symbol.hasInstance` | `instanceof` | `_js_instanceof_value` (6.3): own or inherited `@@hasInstance` first, result ToBoolean | o25 |
| `Symbol.toStringTag` | `Object.prototype.toString` | FM3's `_js_object_tag` reads it along the chain; a non-string tag is ignored | o28: `[object Custom]`, a class getter `[object KTag]` (also `String(k)`), `5` gives `[object Object]` |
| `Symbol.toPrimitive` | ToPrimitive | `_js_to_primitive` (636) calls it before `valueOf`/`toString` with the hint `number`, `string` or `default` | o26: `42\|str\|str\|84\|str\|true`, hints `number,string,default,number,string,default`; an object result gives `Cannot convert object to primitive value`; a non-callable gives `TypeError: number 1 is not a function`; `undefined` falls through to `toString` (`ts`) |
| `Symbol.isConcatSpreadable` | `Array.prototype.concat` | TF1's `_js_concat` reads it | o29: an array-like `{length: 2, ...}` with it spreads (`[0,"a","b"]`); an array with `false` does not (length `2`) |
| `Symbol.species` | species constructors | read-only builtin answer (`Array[Symbol.species] === Array` `true`); a user definition stops loudly (1.3) | o29 |
| the other 7 | not modelled | a definition stops loudly (1.3) | — |

---

## 5. Prototype chains

### 5.1 Lookup

`[[Get]](o, k)` with a receiver walks `o`, then `o.[[Prototype]]`, and so on. Each level answers
in this order:
1. its plain storage;
2. its `_js_side`;
3. for a `_JsClassProto`, the class's methods and accessors;
4. for `Object.prototype`, its builtin members.

A getter found anywhere runs with the original receiver (o05). The chain walk is a slow-path branch
of `_js_get`. Its fast paths for an exact `dict` and a `str`/`list` key (781-807) do not move.

`[[Set]](o, k, v)` (o38, o69, o14):
- an inherited setter runs with `this = o` and makes no own property (`set 1 this-is-o:true`, `false`);
- an inherited read-only data property refuses the write with the read-only text;
- otherwise an own data property is made on `o`, shadowing (`q.y` stays `1`, and `r.y` is `2` and own).

The lazy chain check is one walk over the protos' side records. It runs only when the receiver is a
`_JsObj` with a non-default proto. Sketch cost: section 8.

### 5.2 `Object.create(p, props)`

o31, o37, o44:
- `p` is `null` → a null-prototype object (5.4).
- `p` is `Object.prototype` and there are no props → a plain `dict` (exact: the same object `{}` is).
- `p` is a `_JsObj` or a function's prototype object → a `_JsObj` with `_js_proto = p`.
- `p` is a compiled class's prototype (`Document.prototype`, `Object.getPrototypeOf(this)` of an instance) → `K.__new__(K)`: an instance of the class with no constructor run, as JS does (yaml `Document.ts:138`, `Alias.ts:50`, `Scalar.ts:88`, `Schema.ts:52`, zod `util.ts:387`). Its fields are absent until assigned. `_JsObject.__getattr__` answers `undefined` for a declared field not yet set (3683), which is JS's answer for an absent property.
- `p` is a builtin prototype other than `Object.prototype` (`Array.prototype`, `Map.prototype`) → a loud stop: an exotic object.
- `p` is anything else: `TypeError: Object prototype may only be an Object or null: 1` (or `: undefined`), as in o37.
- `props` is `defineProperties`. `Object.create({}, null)` throws `Cannot convert undefined or null to object`, and a non-object descriptor throws `Property description must be an object: 1` (o37).

Read-through (o31):
- `o.x` reads `p`'s property, non-enumerable ones too;
- an own property shadows (`own`, while `p.shared` stays `p`);
- `hasOwn` is `false` and `in` is `true`;
- `Object.keys`, JSON and spread are own-only (`["y","shared"]`);
- for-in is own, then inherited (`["y","shared","x"]`);
- `isPrototypeOf` answers `true`.

### 5.3 A class's prototype (`_JsClassProto`, fixes o71)

`K.prototype` and `Object.getPrototypeOf(k)` must be one object per class (o71 `true`) that is not
`K`:
- `typeof` is `object`;
- `=== K` is `false`;
- its own prototype is the base class's prototype, or `Object.prototype` (o71).

`_js_class_proto(K)` makes the stand-in once and caches it in `K.__dict__`:
- its members are the class's methods as FM's method values (`_js_method_of`) and its accessors;
- it has a non-enumerable `constructor` = `K` (o11: `getOwnPropertyNames(K.prototype)` is `["constructor","m","g"]`, and `m` is `value=fn,writable=true,enumerable=false,configurable=true`);
- its own prototype is `_js_class_proto(base)`, else `_JS_OBJECT_PROTOTYPE`, or a PM parent's prototype for `extends F` (6.6).

`_js_get_prototype_of` (4601) answers it for an instance. The row `object.getPrototypeOf` gets
o71's cases as proofs (PM1 row 0, the red proof).

### 5.4 Null-prototype objects (fixes o76)

`Object.create(null)` is `_JsNullProto()`, today's class (402), unless rule P promotes the site. Then
it is a `_JsObj` with `_js_proto = None`.

For both (o32, o35):
- `'toString' in o` is `false`;
- `o.toString` and `o.__proto__` are `undefined`;
- `String(o)`, `o + ''` and a template throw `Cannot convert object to primitive value`;
- `o.hasOwnProperty(...)` throws `o.hasOwnProperty is not a function` (FM's callee text);
- JSON, keys and for-in are as a dict;
- `Object.prototype.toString.call(o)` is `[object Object]`;
- `n.__proto__ = p` makes an own key `__proto__` (o35: `["__proto__"]`), because no setter is inherited.

Today `_js_in` (5140) answers the `Object.prototype` names for every `dict`, `_JsNullProto`
included. That is o76's SILENT row. RF2 row 0 excludes them for `_JsNullProto` and its subclass
`_JsModuleNs`, and makes `_js_get` answer `undefined` there instead of today's inherited-name refusal.

### 5.5 `Object.prototype`, `Function.prototype` and `Object` as values

`Object.prototype` is `_JS_OBJECT_PROTOTYPE`. The name, and the object identity bantamkit's
emitted text compares against, are unchanged: `factfile.py` and `pyyaml.py` emit
`_js_strict_eq(_js_get_prototype_of(raw), _JS_OBJECT_PROTOTYPE)` (bantamkit `7a760ea`,
`_generated/factfile.py:146,177,899`). It becomes a real object with these members, all FM's
builtin method values (o40: `hasOwn.call({a:1},'a')` `true`, `toStr.call([])` `[object Array]`):
- `hasOwnProperty`, `isPrototypeOf`, `propertyIsEnumerable`, `toString`, `toLocaleString`, `valueOf`;
- `constructor` = the `Object` value (o40: `true`);
- the `__proto__` accessor (o35: its getter is a `function`);
- its own prototype is `null` (o33).

Reading an inherited name on a plain dict (`({}).hasOwnProperty`) answers that value. Today it is
the inherited-name refusal (`_js_inherited`). `'toString' in {}` is `true` (o73, MATCH today, unchanged).

Writing, defining or deleting on any builtin prototype stops loudly (1.3; o36 shows why: one
assignment adds `polluted` to every `for-in`). The texts JS gives for the protected parts are kept:
- `delete Object.prototype` throws `Cannot delete property 'prototype' of function Object() { [native code] }` (o16);
- `Object.setPrototypeOf(Object.prototype, {})` throws `Immutable prototype object 'Object.prototype' cannot have their prototype set` (o33).

`Function.prototype` is a callable value (o40):
- `typeof` is `function`, and calling it answers `undefined`;
- it is the prototype of every function (`true`), and its own prototype is `Object.prototype` (`true`);
- its `toString` is 7.2's;
- `Function.prototype[Symbol.hasInstance]` is OrdinaryHasInstance (o25: `function`, `true`).

`Object` as a value is FM4's builtin value row (FM 7.1). RF2 adds `Object(v)` (5.6) and the statics
this spec defines. lodash reads it in `_freeGlobal.js` (`global.Object === Object`) and
`_getPrototype.js` (`overArg(Object.getPrototypeOf, Object)`).

### 5.6 `__proto__` forms and `Object(value)`

`__proto__` (o34, o35):
- `{ __proto__: p }` and `{ '__proto__': p }` set the prototype (`1`, `true`, no own key);
- `{ ['__proto__']: p }` and the shorthand `{ __proto__ }` make an own key `__proto__`;
- `JSON.parse` makes an own key (today's behaviour, unchanged);
- `{ __proto__: 5 }` leaves `Object.prototype`;
- `{ __proto__: null }` gives a null prototype;
- two `__proto__:` keys are V8's `SyntaxError: Duplicate __proto__ fields are not allowed in object literals`, a compile error;
- `o.__proto__` reads the prototype;
- `o.__proto__ = p` is setPrototypeOf, ignored when `p` is a primitive (o35);
- a cycle throws `Cyclic __proto__ value` (o33).

On a plain dict, `o.__proto__ = p` follows rule R. Today `_js_put` refuses `__proto__` writes (1029).

`Object(value)` (o41) is ToObject:
- an object passes through (`Object(o) === o`);
- `null`, `undefined` and no argument give a new `{}` (a plain dict);
- a primitive gives a wrapper.

The wrapper is `_JsWrapper(prim)`. It answers what o41 records:
- `typeof` is `object`;
- identity is fresh (`Object(1) === Object(1)` is `false`), but `==` compares by ToPrimitive (`true`);
- `Object('s').length` reads through, and `Object.keys(Object('ab'))` is `["0","1"]`;
- `Object(true) instanceof Boolean` is `true`;
- the tag is `[object BigInt]`, and so on.

Any other use stops loudly (today's `new String` refusal, C12b). lodash uses `Object(x)` for objects
and for `in` on a primitive (`_baseHasIn`, `_isKey`).

### 5.7 `for-in` along the chain (o39)

The order is the own enumerable keys (in `OrdinaryOwnPropertyKeys` order), then each prototype's.
Two kinds of key are skipped:
- a key already seen at a nearer level, **including a non-enumerable own key that shadows an enumerable inherited one** (`z`);
- a key deleted before its turn (o39: `["own","early"]`).

The o39 answer is `["o","shadowed","1","2","p","g"]`.

`_js_for_in` (4688) gains the chain walk on its non-`dict` branch. Today's comment, "no compiled
value has an inherited enumerable key", stops being true only for a `_JsObj` with a `_js_proto`.

---

## 6. Function constructors and classes as values

### 6.1 The constructor object and `new F`

A function is a **constructor** in the compiler's sense when it is a function declaration or a
non-arrow, non-method function expression, and the unit does one of these with it:
- `new F`;
- reads or writes `F.prototype`;
- passes it to `Reflect.construct`;
- uses it as `extends F`.

It stays FM's `def`, with the same identity and the same call text. PM adds:
- `F` is registered constructable in FM's face table (a `ctor` flag beside name and length);
- if its body reads `new.target`, a keyword parameter `_js_new_target=_JS_UNDEFINED`, beside FM's `_js_this`.

`new F(a)` is `_js_construct(F, (a,))`:
1. `proto = _js_get(F, "prototype")`. If it is not an object, `Object.prototype` (o44: `F.prototype = 5`, then `new F` is a plain `object` whose prototype is `Object.prototype`).
2. `obj = _JsObj()` with `_js_proto = proto`.
3. `r = F(a, _js_this=obj, _js_new_target=F)`.
4. If `r` is an object (any non-primitive, a function included), the answer is `r`; else `obj` (o43: `return 5` gives `{"a":1}`, `{b:2}` is returned and is not `instanceof O`, `null`/`undefined` give the object, a returned function is a `function`).

Plain-calling a constructor that writes `this` throws FM's `Cannot set properties of undefined
(setting 'a')` (o43).

A **compiled class** keeps today's `K(...)`. `new` of a value the compiler cannot prove is
`_js_new(C, args, text)`, FM 7.2's helper, extended by PM2:
- a compiled class → `C(*args)`;
- a constructor def → `_js_construct`;
- a builtin value → its `new` row;
- a bound constructor → its target with the bound arguments (o46: `typeof new B()` is `object`);
- a proxy → the `construct` trap (7.1);
- anything else → V8's `TypeError: <text> is not a constructor` with FM 9.3's callee text (o46):
  - an arrow gives `arrow`, a method `obj.m`, a generator `gen`, an async function `af`;
  - builtin functions give `Math.max` and `parseInt`;
  - a literal gives `1`, and a missing member `obj.missing`;
  - a parameter gives `Cls` (o53).
- A def the face table does not classify stops loudly instead of guessing.

Calling a class without `new` (o46, o56):
- `K()`, `K.call`, `K.apply` and `Reflect.apply(K)` throw `TypeError: Class constructor K cannot be invoked without 'new'`;
- `new (K.bind(null, 5))()` works (`5`).

Today that call is LOUD (`crabpot: calling a class without new`, 3963). PM2 makes it V8's catchable TypeError.

`this` inside a constructor or prototype method is FM's `_js_this`. `this.__data__ = []` is
`_js_put(_js_this, "__data__", ...)`, and `this.set(k, v)` is FM3's `_js_call_method`. lodash's
`ListCache`/`Hash`/`MapCache`/`Stack`/`SetCache` (o50: `2\|2\|["__data__","size"]\|...`) and the 44
`this` lines and 9 C05 lines follow.

### 6.2 `F.prototype`, its replacement and `constructor`

`F.prototype` is created lazily at its first read or `new`. It is a `_JsObj` with one non-enumerable
data property `constructor = F` (o42: `value=fn,writable=true,enumerable=false,configurable=true`).
`F`'s own `prototype` is `value=[object Object],writable=true,enumerable=false,configurable=false`
(o22, o42).

What follows (o42, o44):
- `F.prototype.m = function () {...}` is a plain write on that object, and `o.m()` finds it along the chain with `this = o` (o42: `4\|6`).
- Prototype data is shared: `a.shared.push(1)` is seen by `b` (`1`).
- `F.prototype = {...}` replaces it for later `new F` only. An earlier instance keeps the old prototype (o44: `a instanceof F` `false`, `b` `true`).
- The replacement has no own `constructor`, so `b.constructor` reads `Object.prototype.constructor` = `Object` (`true`).
- The replacement literal is promoted by rule P.1 because it becomes a prototype.
- Arrows and methods have no `prototype` (o22: `none` for the arrow).

### 6.3 `instanceof`

`v instanceof C` is `_js_instanceof_value(v, C)`, InstanceofOperator (o25, o45):
1. If `C` is not an object: `TypeError: Right-hand side of 'instanceof' is not an object`.
2. Look up `C[Symbol.hasInstance]` (own, then the chain: a function's property table, a class's static `[Symbol.hasInstance]`, `Function.prototype`'s).
   - If it is not `undefined`, call it with `this = C` and answer ToBoolean (o25: a class static answering `'yes'` gives `true`, `0` gives `false`).
   - A plain object with `@@hasInstance` works too (`true`).
   - A non-callable one throws `TypeError: number 1 is not a function`.
3. If `C` is not callable: `TypeError: Right-hand side of 'instanceof' is not callable`.
4. OrdinaryHasInstance:
   - a bound `C` uses its target (o45: `o instanceof B` `true`);
   - a primitive `v` answers `false` (`1 instanceof F`, `'x' instanceof Object`);
   - `C.prototype` not an object: `TypeError: Function has non-object prototype 'undefined' in instanceof check` (an arrow; `'3'` after `G.prototype = 3`);
   - otherwise walk `v`'s chain (`Object.create(F.prototype) instanceof F` `true`, `Object.create(null) instanceof Object` `false`).

A compiled class with no `@@hasInstance` and a compiled instance keep today's `isinstance`
(`_js_instanceof`, 7874). That is exact, because a class's chain is its MRO, except for a
`setPrototypeOf`, which 1.3 refuses. FM4's builtin rule (FM 7.3) stays as it is.

lodash's `Ctor instanceof Ctor` (`isPlainObject`, o65: `Object instanceof Object` `true`,
`F instanceof F` `false`) works through step 4 on builtin values: `Object.prototype` is on
`Object`'s chain because `Object` is a function.

### 6.4 zod's `$constructor`, on generic fixtures

o54 mirrors `core.ts:51-150`:
- `$constructor(name, initializer)` returns a constructor `_`;
- `_` defines a non-enumerable `_z` on `this`, adds the trait name and runs the initializer;
- `_` has own `init` and `name` (non-writable, non-enumerable) and a `Symbol.hasInstance` that tests trait membership.

Recorded:
- `new B({a:1,b:2})` is `instanceof A` and `instanceof B` (`true\|true`);
- `new A(...)` is not `instanceof B` (`false`);
- JSON and `Object.keys` show only `a` and `b`;
- `A.name` is `A`, and `Object.getPrototypeOf(b) === B.prototype`;
- `Object.keys(A)` is `[]` (the own `init` is non-enumerable).

The compiled form is the sum of the parts:
- 6.1's constructor def (`_`, a nested function declaration: FM2's hoisting);
- RF1's descriptors on `this`;
- 6.7's descriptors on a function;
- 6.3's `@@hasInstance`.

Nothing is zod-specific. PM2 proves it on o54 and the corpus.

### 6.5 `new` of a computed or parameter constructor

These are `_js_new` (6.1) on the evaluated callee:
- `new (A || B)()`, `new (cond ? A : B)()` (lodash `new (Map || ListCache)`, o50: `true\|true`);
- `new Class(def)` with `Class` a parameter (zod's 84 `new Class` lines, o53: `factory(Map2, 3) instanceof Node` `true`);
- `new this(...)` in a static method, where `this` is the class the method was called on (o53: `Node`, `Map2`; yaml `YAMLMap.ts:66`);
- `new x.constructor(...)`. FM4 proves `x.constructor` for builtins and compiled classes (FM 7.2). An unproven one reads `x.constructor` along the chain (o55: `new (ctorOf(arr))(2)` is `[null,null]`, a regexp's is `/a/i`, a plain object's `{}`, a Map's size `0`; `Object.create(null).constructor` is `undefined`, so `TypeError: Object.create(...).constructor is not a constructor`).

J105-G1C row 3: a builtin constructor's value (`Map`, `Set`, `Array`, `Date`, `Object`, a `_JsBuiltin`) reached through a variable or a parameter (lodash `new Set(values)`, `new (Map || ListCache)`) is constructed by its own `new` row; a builtin function whose `new` row the subset does not model (`new parseInt`) stays a loud stop.

`new Array(2)` of a constructor read at run time makes holes. It is `_JsHoleyArray` through
`_js_new` → the `Array` row, which follows today's rule (a holey array where the row makes one).

### 6.6 `class extends <expr>` and `super` to a function constructor

`class C extends E {}` evaluates `E` once, when the class is defined (o52: `evals` is `1` after two
instances). Then, by `E`'s kind:
- a compiled class: today's `extends` rule;
- a constructor def: the Python class `C(_JsObject)` records `E`. Its prototype stand-in's own prototype is `E.prototype` (o52: `Object.getPrototypeOf(C) === P` is `true`).
  - `super(a)` is `E(a, _js_this=self, _js_new_target=C)`, so `E`'s `this.a = a` is the instance's attribute (`{"a":7,"c":1}`).
  - A method missing on `C` is found on `E.prototype` through `_JsObject.__getattr__`, with `this` = the instance (`pm7`; o57: `super.speak()` gives `rex speaks woof`, and a static `super.kind` reads `E`'s expando, `animal`).
  - J105-G1CXb builds it as one Python class per `E` and `E.prototype` (`_js_cls_fn_base`): the properties along `E.prototype`'s chain are its members, and the chain's objects take no change afterwards (a loud stop).
- `null`: `extends null`. `new N()` throws `TypeError: Super constructor null of N is not a constructor`, and `Object.getPrototypeOf(N.prototype)` is `null` (o52).
- a builtin: SY2's (`Array`, `Error`, `Map`).
- anything else: `TypeError: Class extends value 1 is not a constructor or null`. V8 renders the value as source, so an arrow gives `Class extends value () => 1 is not a constructor or null`. A constructor whose `prototype` is not an object gives `Class extends value does not have valid prototype property 1`.

`new.target` (o47):
- in a constructor called plainly it is `undefined`, and with `new` it is `F`;
- in a base-class constructor through a subclass it is the subclass (`new.target.name` is `Sub`);
- `Reflect.construct(G, [], F)` makes an `F` instance.

### 6.7 Function properties: expandos and descriptors on functions

`f.x = v` on a function adds a plain property to its `_JS_FN_PROPS` entry (o48):
- `Object.keys(f)` is `["x"]`, and `for-in` lists expandos in order;
- `Object.getOwnPropertyNames(f)` is `["length","name","prototype","x"]`: the builtins first, in V8's order (o21: `["length","name","prototype"]`);
- a bound function has none (`g.x` is `undefined`, `Object.keys(g)` is `[]`);
- an arrow takes expandos too;
- `delete f.y` works.

`f.name` and `f.length` are non-writable (o22):
- `f.name = 'x'` throws `Cannot assign to read only property 'name' of function 'function f(a, b) { }'`;
- `Object.defineProperty(f, 'name', {value})` redefines it (configurable).

picomatch's `picomatch.test(...)` (expandos on the exported function), events'
`EventEmitter.init`/`listenerCount`/`defaultMaxListeners` (an accessor on a function, `events.js:76`)
and p-limit's `defineProperty(limitedFunction, 'clearQueue', ...)` are this table plus RF1's descriptors.

o51 mirrors events end to end, and its answer is `true\|c1\|true\|true\|["_events","_eventsCount","name"]\|false\|\|10\|["defaultMaxListeners","init"]`. It covers:
- `EventEmitter.call(this)` inheritance;
- `Child.prototype = Object.create(EventEmitter.prototype)`;
- a listener's `this`;
- `Object.create(null)` events;
- the expandos.

### 6.8 The `arguments` object

FM2 compiles five forms with a tuple (FM 5.5). Every other use builds `_JsArguments(tuple)`, which
answers what o49 records:
- `Object.prototype.toString.call(arguments)` is `[object Arguments]`;
- `typeof` is `object`, and `Array.isArray` is `false`;
- `Object.keys` gives the indices (`["0","1"]`), and JSON is an object (`{"0":"p","1":"q"}`);
- `length` is a non-enumerable own property;
- it is iterable, so `[...arguments]` gives `1,2`;
- its prototype is `Object.prototype` (`true`);
- strict mode leaves it unmapped (`b(1)` after `x = 9` is `1`);
- `arguments.length` with defaults counts the passed arguments (`1`, `3`);
- `arguments.callee` throws FM 5.5's text.

events' `listener.apply(this.target, arguments)` is FM's `.apply` with an array-like (FM 9.4).

---

## 7. Proxy and native-function detection

### 7.1 `Proxy` (RF2)

`new Proxy(t, h)` is `_JsProxy(t, h)`. When `t` is callable it is `_JsProxyFn`, so that `typeof` is
`function` (o58).

Every internal method the subset performs on an object (`_js_get`, `_js_put`, `_js_in`,
`_js_delete`, `_js_own_keys`, `_js_define_property`, `getOwnPropertyDescriptor`, `getPrototypeOf`,
call, `new`) first tests `type(x) is _JsProxy`. That test sits after the exact-`dict` fast branch. It
then runs the trap or forwards to the target, ECMA-262 10.5. The trap order is observable, so it
follows the spec algorithms literally. o58 records the order for `JSON.stringify(p)`:
`get:toJSON,ownKeys,gopd:b,gopd:c,get:b`.

The invariant checks raise V8's texts (o59):
- `'get' on proxy: property 'x' is a read-only and non-configurable data property on the proxy target but the proxy did not return its actual value (expected '1' but got '2')`;
- `'ownKeys' on proxy: trap result did not include 'k'`;
- `'set' on proxy: trap returned falsish for property 'y'`;
- `'has' on proxy: trap returned falsish for property 'x' which exists in the proxy target as non-configurable`;
- an `ownKeys` result holding a number gives `1 is not a valid property name`;
- `'getPrototypeOf' on proxy: proxy target is non-extensible but the trap did not return its actual prototype`;
- `'deleteProperty' on proxy: trap returned falsish for property 'q'`;
- a non-object target or handler gives `Cannot create proxy with a non-object as target or handler`;
- `Proxy({}, {})` gives `Constructor Proxy requires 'new'`.

`apply`, `construct` and `Proxy.revocable` (o60):
- `apply` runs the trap (`ap:2`), and `construct` returns the trap's object (`{"made":5}`);
- a non-object from `construct` gives `'construct' on proxy: trap returned non-object ('1')`;
- `new` of a proxy of an arrow gives `(intermediate value) is not a constructor`;
- after `revoke()`, `proxy.a` throws `Cannot perform 'get' on a proxy that has been revoked`, but `typeof` still answers `object`;
- `Object.prototype.toString.call(proxy)` throws `Cannot perform 'Object.prototype.toString' on a proxy that has been revoked`.

`Object.prototype.toString.call(new Proxy([], {}))` is `[object Array]`, and `Array.isArray` of it
is `true` (o58): IsArray sees through the proxy.

zod's `createTransparentProxy` (o61) answers `0\|1\|1\|true\|true\|\|{}\|["b"]`, which shows two things:
- the target is made lazily;
- `Reflect.set(target, k, v, receiver)` with the proxy as receiver defines `b` on the proxy's own target. A later `p.b` reads the real target, so it is `undefined`, and `JSON.stringify(p)` is `{}`.

A port that forwards `set` to the real target would answer `2`, which is SILENT. o61 is RF2's guard.

### 7.2 Native detection and `Function` as a value

`Function.prototype.toString.call(f)` (o62, o40):
- builtins give `function Map() { [native code] }` (also `Set`, `WeakMap`, `Promise`, `DataView`, `Object`, `parseInt`, `Symbol`);
- builtin methods give `function map() { [native code] }` and `function max() { [native code] }`;
- a bound function and `Function.prototype` give `function () { [native code] }`;
- a compiled function gives its source text, DR20's sidecar (`function mine(a) { return a; }`);
- a class gives its source (`class K {...`);
- a method and a getter give their source (`m() { }`, `get g() { return 1; }`);
- a non-function throws `TypeError: Function.prototype.toString requires that 'this' be a Function`.

lodash's `reIsNative` (built from `hasOwnProperty`'s text) therefore accepts builtins and bound
functions and rejects compiled ones (o62: `true\|false\|true`).

`getNative(root, 'Map')` answers the builtin (o63: `Map`, `Set`, `WeakMap`, `Promise`, `DataView`,
`Object.create` all `true`; a missing name gives `undefined`), so `new M([[1,2]]).get(1)` is `2`
through `_js_new` → the `Map` row. This needs `root` to be the global object (lodash `_root.js`:
`freeGlobal || freeSelf || Function('return this')()`). `freeGlobal` needs NG1's `global` and
RF2's `global.Object === Object`. `Function('return this')` stays VR2/G5's eval class, which is
never reached when `freeGlobal` is truthy.

`Function` as a value is FM4's builtin value. Its `prototype` is 5.5's. `new Function(...)` stays
the eval class.

### 7.3 Weak collections

The WeakMap and WeakSet key rules (o30, o64):
- an object, an array, a frozen object, a function and a non-registered symbol are valid keys (`1\|2\|3\|4`; o30: `wm.set(s, 1)` gives `1`);
- a registered symbol (`Symbol.for`) and a primitive throw `TypeError: Invalid value used as weak map key` (WeakSet: `Invalid value used in weak set`);
- `wm.get(1)` answers `undefined` and `wm.has('a')` answers `false`. Neither throws;
- `new WeakRef(1)` throws `WeakRef: invalid target`.

Today's `_JsWeakMap` (1433) holds keys strongly by `id`. RF2 changes it in three ways:
- it keeps that for `dict`/`list` keys (py07: not weakly referable);
- it holds `_JsObj`, `_JsObject` and function keys weakly (py08);
- it adds symbol keys.

What GC timing changes is not observable through the subset (no size, no iteration). `subset.md`
records it.

---

## 8. Performance plan

### 8.1 MEASURED sketch costs

Source: `tools/bench_object.py` and `bench-object.txt`. The figures are ns per operation, best of 7
runs of 200,000, with the empty loop subtracted. Today's real `_js_get`/`_js_put` are imported from
`5d30506`. The other rows are sketches of the helpers, not the implementation. Two rounds were run
(round 1 / round 2). **The machine carried a load average of 29-41 during the run**, so differences
under about 20 ns are noise.

| Form | 3.11.15 | 3.12.13 | 3.15.2 |
|---|---|---|---|
| proven dict `d['a']` (today's fast path) | 4.0 / 5.6 | 2.7 / 4.4 | 10.4 / 8.6 |
| `_js_get(dict)` today | 74 / 71 | 62 / 89 | 65 / 57 |
| sketch `_js_get(dict)`, dict branch unchanged | 59 / 74 | 43 / 71 | 61 / 53 |
| sketch, `_JsObj` own plain key | 64 / 67 | 57 / 72 | 73 / 60 |
| sketch, `_JsObj` non-enumerable own (side record) | 132 / 119 | 92 / 117 | 134 / 111 |
| sketch, `_JsObj` own accessor (getter call) | 177 / 240 | 120 / 144 | 227 / 140 |
| sketch, chain depth 1 | 143 / 134 | 121 / 141 | 156 / 125 |
| sketch, chain depth 3 | 259 / 272 | 256 / 258 | 692 / 258 |
| sketch, chain miss at depth 1 | 163 / 174 | 153 / 161 | 200 / 157 |
| proven dict write `d['a'] = 1` | 6.6 / 6.7 | 5.3 / 8.1 | 9.5 / 8.5 |
| `_js_put(dict)` today | 139 / 154 | 144 / 160 | 156 / 128 |
| sketch `_js_put(_JsObj)` plain (chain checked) | 96 / 104 | 78 / 87 | 97 / 79 |
| literal `{'a': 1, 'b': 2}` | 27 / 27 | 28 / 30 | 47 / 37 |
| promoted literal (slotted sketch `mk`) | 114 / 120 | 114 / 117 | 147 / 115 |
| promoted literal, class-default `_JsObj(...)` (`bench-alloc.txt`) | 59 | 68 | 99 |
| `new` compiled class `K(1)` | 262 / 176 | 156 / 170 | 142 / 107 |
| sketch `new F(1)`: function constructor and one `this.x` write | 1005 / 398 | 459 / 373 | 817 / 302 |
| compiled method `k.m()` | 69 / 49 | 18 / 16 | 15 / 13 |
| sketch `o.m()` through the chain (`_js_call_method`) | 360 / 285 | 536 / 217 | 278 / 201 |

What the table shows:
- A `_JsObj` with no side record and the default prototype reads within noise of today's `_js_get(dict)`. Each later feature (a side record, an accessor, each chain level) adds about 40-130 ns, paid only by objects that have it.
- A promoted literal costs about 40-60 ns more to allocate than a `dict`, which is rule P.3's price for a unit on the fallback.
- `new F` costs about 2-3x a compiled class, and a chain method call 10-15x a compiled method. That is lodash's `Stack`/`Hash` and events' prototype methods.

PM1 measures the real helpers. A real helper more than 20% slower than its sketch row is a
finding, as FM 10.2 ruled.

### 8.2 The budget ("pay only where used")

- **A unit with no reflective site** (bantamkit, ex-workflow; 2.4 and the `git grep` in section 9 of
  the report) keeps byte-identical emitted Python. G6 changes only in the shipped runtime, and G7 is unchanged.
- **The runtime's fast paths do not move**: the exact-`dict` and `list` branches of `_js_get` (781-807),
  `_js_put`'s first test (974), `_js_own_keys`, `_js_json`, `_js_for_in`. A loanword test is added only after
  them, or inside an `isinstance(dict)` branch that exact dicts no longer reach.
- **B3 and R16**, interleaved best of 7, start SHA against each unit's final SHA, on 3.11.15, 3.12.13 and 3.15.2:
  within 5% (COMMON 7.8). More than 5% is a finding, and the row stops.
- **RF1 and PM1 re-run `bench_object.py`** against their real helpers and report the table. PM1 adds lodash's
  `Stack` with more than 200 entries (the `MapCache` switch) and events' emit loop as per-package micro-benchmarks
  against Node. These are not gated, and the numbers are reported.

---

## 9. Runtime placement and size

MEASURED at `5d30506`:

| Measure | Value | Limit |
|---|---|---|
| core `runtime.py` | 387,481 B | 455,000 |
| shipped core (`--emit-runtime`) | 245,763 B | 309,000 |
| largest submodule (`_regex.py`) | 131,985 B | 150,000 per submodule |
| total | 603,058 B | **800,000** since the Q-P6-3 ruling |

At FM2b (`d4124e8`) the core is 394,141 B.

Placement:
- **Core, small:** the class `_JsObj(dict)` with its two class defaults, the `_JsObj`/`_JsProxy` tests in the hot helpers' slow branches, `_js_define_data`, and the `_JsNullProto` fixes of 5.4. ESTIMATE 3-5 KB.
- **`_object.py`, new lazy submodule (RF1, PM1, PM2):** descriptors, `_JsSide`, `Reflect`, symbol keys, integrity levels, the chain walk, `Object.create`/`setPrototypeOf`, `_JsClassProto`, `_js_construct`, `_js_new`'s PM kinds, `_js_instanceof_value`, the function-property table, `_JsArguments`, `_JsWrapper`, builtin prototypes as values, native `toString`. The prefixes `("_js_ob_", "_JsOb", "_JS_OB_")`: every helper named above is spelled with one of them in the implementation (`_js_ob_define_property`, ...); this spec uses the readable names. ESTIMATE 55-80 KB.
- **`_proxy.py`, new lazy submodule (RF2):** `_JsProxy`, `_JsProxyFn`, the traps and their invariant checks. The prefixes `("_js_px_", "_JsPx", "_JS_PX_")`. ESTIMATE 20-30 KB. It is kept apart so that `_object.py` stays well under 150,000 and a program with no proxy never loads it.

A new submodule follows HP3's recipe (COMMON 5):
- its file;
- one `_JS_SUBMODULES` line (9148);
- one `RUNTIME_SUBMODULES` line (`src/lib.rs` 44);
- the core's `TYPE_CHECKING` import;
- the G6 `new_files` entry;
- `tests/runtime_split.rs`.

**Total ESTIMATE: +78-115 KB**, to about 700 KB with FM's ~18.5 KB (FM 11) and before AS and NG's
submodules. That fits 800,000 if AS and NG together stay under about 100 KB. Each unit reports its
measured byte delta per file. A row that would cross a limit stops on that row.

---

## 10. Unit split

### 10.1 What each unit builds

| Unit | Sections | Lines at `d4124e8` | Rows (one commit each, red proof first) |
|---|---|---|---|
| **RF1** | 2 (rules P and R, `_JsObj`, the audit 2.6, fact `jsobj`, the unit pre-pass), 3, 4 | 80 | 0 recount. 1 `_JsObj`, `_js_side` and its invariant, the core hooks, the audit. 2 rule P (pre-pass and fixpoint) and rule R, `_js_define_data`. 3 `defineProperty`/`defineProperties`, `getOwnPropertyDescriptor(s)` on `dict`/`_JsObj`/`_JsObject` (3.1-3.2). 4 enumerability in every reflective read (3.3), including JSON of a class instance (o75). 5 symbols as values and keys, the well-known protocol bridges (4). 6 `Reflect.*` (3.6), `getOwnPropertyNames`/`Symbols` (3.4). 7 integrity levels (3.5). 8 perf and the G6 byte check |
| **RF2** | 5.4, 5.5, 5.6 (`Object(v)`), 7 | 48 | 0 recount, plus the **o76 fix** (null-prototype `in`/reads). 1 `Object.prototype`/`Function.prototype` as values, writes to builtin prototypes refused. 2 `Object(v)` and `_JsWrapper`. 3 native `toString` and `getNative`. 4 `Object.create(null)`. 5 weak collections (7.3). 6 `Proxy` (7.1). 7 perf and G6; lodash's leftovers with owners |
| **PM1** | 5.1-5.3, 5.6 (`__proto__`), 5.7, 6.1-6.3, 6.5 (lodash), 6.7, 6.8 | 108 | 0 recount, plus the **o71 fix** (`_JsClassProto`). 1 constructor defs and `new F` (`_js_construct`). 2 `F.prototype`, the chain walk in `_js_get`/`_js_put`/`_js_in`/for-in (5.1, 5.7). 3 `instanceof` (6.3). 4 `Object.create(proto)`, `getPrototypeOf`/`setPrototypeOf`, `__proto__` (5.2, 5.6). 5 the function-property table, expandos, descriptors on functions (6.7); then compile picomatch alone and run `tests/corpus/cases/picomatch.jsonl`. 6 `_JsArguments` (6.8). 7 `new (A \|\| B)`, `new x.constructor` through `_js_new` (6.5). 8 perf and G6; events' and lodash's leftovers with owners |
| **PM2** | 6.1 (`_js_new`'s errors, class without `new`), 6.3 (`@@hasInstance`), 6.4, 6.5 (class values), 6.6, `new.target` | 137 | 0 recount. 1 `_js_new` for every constructor kind and its texts (o46, o53, o56). 2 `Symbol.hasInstance` (o25). 3 descriptors on constructors (`name`, `init`, `hasInstance`). 4 the `$constructor` pattern (o54), then zod through the corpus. 5 `new this` and yaml's class values. 6 `extends <expr>` and `super` to a PM parent (o52, o57). 7 perf, G6, zod's and yaml's leftover tables with owners (zod's unmasking reported per line) |

Each unit's **file ownership** (amending the RF1, RF2, PM1 and PM2 briefs):

- **RF1**
  - `_object.py` (new): descriptors, `_JsSide`, Reflect, symbols, integrity;
  - core: `_JsObj` and the hooks in `_js_get`, `_js_put`, `_js_delete`, `_js_own_keys`, `_js_json`, `_js_for_in`, `_js_in`, `_js_own_property_names`, spread and assign (slow branches only), `_JsObject.__getattr__`/`__setattr__` side checks;
  - `dictionary/ecma/object.toml` (reflection rows), a new `reflect.toml`, a new `symbol.toml`;
  - `src/types.rs`: the fact `jsobj`;
  - a new `src/reflect.rs`: the unit pre-pass of rule P.3 and the reflective-site scan;
  - `src/lower.rs`: the promotion wrapper in `object()` (10149), the `Object.*`/`Reflect.*` arms of `static_call` (13809), the `Symbol`/`Reflect` arms of `global_read` (5114).
- **RF2**
  - `_proxy.py` (new);
  - in `_object.py`: builtin prototypes, `_JsWrapper`, native `toString`, weak keys;
  - core: `_JsNullProto` reads and `_js_in` (402, 5140), `_JsWeakMap`/`_JsWeakSet` (1433, 1464);
  - `function.toml`, `collection.toml` rows;
  - `src/lower.rs`: the `Object`/`Function` arms of `global_read`, and the `Proxy`/`WeakRef` arms of `new_expr` (14034).
- **PM1**
  - in `_object.py`: the chain, `Object.create(proto)`, `_JsClassProto`, `_js_construct`, the function-property table, `_JsArguments`;
  - core: the chain walk in `_js_get`/`_js_put`/`_js_in`/`_js_for_in` (slow branches), and `_js_get_prototype_of` (4601);
  - `src/lower.rs`: the non-class arms of `new_expr`, the `instanceof` arm of `binary` (10494), the constructor marking in `module_function_inner` (4091) and `nested_def*` (16148-16193; call text untouched), `class_ref` (16045).
- **PM2**
  - PM1's files;
  - the `extends` arm of `class_decl_body`, which SY1 and SY2 own otherwise: merge after them and take main.

**Order** (unchanged from P6 section 4):
- RF1 starts after this spec merges, beside FM, and merges after FMX;
- RF2 continues from RF1;
- PM1 starts from FM3 final + RF1 final;
- PM2 continues from PM1;
- TF1's `_js_has_own` must see descriptors: whichever of TF1 and RF1 merges second extends it.

### 10.2 Rows moved, and why

| Lines | From | To | Why |
|---|---|---|---|
| 3: `defineProperty(EventEmitter, ...)`, `defineProperties(generator, ...)`, `defineProperty(limitedFunction, ...)` | RF1 (P6 brief) | PM1 | function receivers need the function-property table (6.7), which needs FM's face table (FM2 on `d4124e8`); RF1 starts beside FM, without it |
| 4: zod `defineProperty(_, ...)`, `(Definition, ...)` | RF1 | PM2 | as above; they are part of the `$constructor` pattern (6.4) |
| 5: `Object.create(proto)` (yaml 4, zod 1) | RF2 (RF1 brief table) | PM1 | as the PM1 brief already said; a prototype is PM's |
| 4: zod `instanceof File` ×3, `global File` | PM | NG | `File` is a Node global (NG1's `global` rows), not a prototype question |
| 1: yaml `instanceof Uint8Array` | PM | FM4 | `instanceof` of a modelled builtin (FM 7.3) |
| 1: yaml `instanceof Buffer` | PM | BY | `Buffer` is C12a's class |
| 1: p-limit `new Queue` | PM | MO | yocto-queue's class comes from p-limit's dependency (MO's closure) |

The 11 lodash `new x.constructor`/`new Ctor`/`new object` lines stay PM1's. FM4's `_js_new` may
lift some first (FM 7.2): PM1 row 0 recounts them.

### 10.3 RF2's edits in PM1's and FM's files (for PM1 and the merge after FM4)

RF2 (on `feat/reflection`, FM3 final `4a5da73` merged in) touched these places that PM1 or FM own. PM1, which
runs beside RF2 on FM3 + RF1, merges them in:

- **`Object.create(null)` is RF2's, a non-null prototype stays PM1's.** `lower.rs` `is_object_create_null`
  lowers it to `_JsNullProto()`, or `_js_ob_null_proto()` (a `_JsObj` with `_js_proto = None`) when rule P promotes
  the site; `note_bind` and `reflect_recv` treat the call as an allocation site, as a literal. `Object.create(proto)`
  with any other argument still falls to the dictionary's refusal for PM1 (5.2).
- **`_js_get_prototype_of` (PM1's, core).** RF2 added three arms at the top: a null-prototype object gives `null`,
  a proxy its `_px_proto()`, and any non-class function `Function.prototype` (`_JS_FUNCTION_PROTOTYPE`). PM1's
  chain walk replaces the `kind` fallback below them; keep the three arms first.
- **Reads of `Object.prototype` names.** The inherited-name refusal in `_js_get` (the dict paths, the generic
  path), `_js_object_get` and `_object.py`'s `_js_ob_get` now calls `_js_inherited_read(key)`: the method
  value of `Object.prototype` (5.5), or the inherited refusal for `constructor` (FM4's `Object` value) and
  `__proto__` and the legacy accessors (PM1's). PM1's chain walk goes before this fallback: a name found on a
  prototype object of PM1's answers first.
- **`_js_ob_call` (RF1's `Reflect.apply` / `Function.prototype.call` path in `_object.py`)** now calls through
  FM3's `_js_call_this(fn, this, args)`, so a `this`-reading function (`_js_this_fn`) gets its receiver. PM1's
  function constructors (6.1) pass `this` the same way.
- **`Reflect.set(target, key, value, receiver)`** with a proxy receiver goes through `_JsPxObject._px_ordinary_set`
  (ECMA 10.1.9.2). A receiver that is an ordinary object other than the target is still refused; PM1's chain
  walk (5.7) owns that case.
- **FM3's lines:** `runtime.py`'s partial-arguments tuple is `_js_b_tuple(partials)` (fx2 forbids the bare
  builtin), and the `.call` / `.apply` / `.bind` lowering excludes `Reflect.apply` (RF1's `static_call` arm
  answers it), which otherwise lowered silently wrong after the merge.
- **Waits for FM4 (the builtin constructors as values, FM 7.x):** `Object.prototype.constructor`,
  `({}).constructor`, `Function.prototype.toString.call(Map)`, lodash's `getNative(root, 'Map')`, `instanceof
  WeakMap` / `Boolean`, `global Proxy` / `Object` / `Function` as a value. RF2's probes for them are listed in
  its report; the driver re-runs them after FM4 merges.

---

## 11. Owner questions

1. **Q-OM-1. Rule P.3, the unit fallback, until TF2.**
   - **The choice.** A unit (package) has a reflective write on a receiver the compiler cannot follow. MEASURED: zod's 12 parameter sites, the only ones in the corpus. Then either:
     - (A) every object literal in that unit that can reach such a write is allocated as `_JsObj` (J105-G1CXa decides it per literal, 2.3 P.3; before, every literal of the unit was). Exact now; about +40-60 ns per allocation and about +0-20 ns per plain read in that package only (8.1); TF2 narrows it later;
     - (B) the literals stay `dict`, and rule R stops loudly at run time when one of them meets such a write, until TF2 follows the flow. zod would then fail at its first schema.
   - **Recommend (A).** Correctness first (the owner's 2026-12-22 rule). No unit of bantamkit or ex-workflow has such a site, so their output and speed do not move.

No other choice here is open:
- the representation is forced by the CPython facts of 2.2;
- refusing writes to builtin prototypes is in the RF2 brief;
- the strong-held weak keys follow the RF2 brief;
- the two SILENT mismatches (1.2) are fixes.

---

## Appendix A. Probe index

Every probe is `J105-OM0-scripts/probes/<name>/main.mjs`, with Node's answer in `main.node.txt`.
Each was also compiled by crabpot `5d30506` on the three Pythons (`run-5d30506-py*.tsv`):
- o01-o70 are REFUSED at compile time. Their shared helper calls `Object.getOwnPropertyDescriptor`, and their subject is refused anyway;
- o71 and o76 are SILENT;
- o72 and o75 are LOUD;
- o73 is MATCH;
- o74 is REFUSED.

| Section | Probes |
|---|---|
| 2.3, 3.1-3.7 | o01-o17, o19, o20, o21, o66, o67, o68, o69, o70, o74, o75 |
| 4 | o08, o21, o23-o30, o72 |
| 5 | o05, o19, o31-o41, o65, o69, o71, o73, o76 |
| 6 | o11, o22, o25, o42-o57 |
| 7 | o28, o30, o40, o58-o65 |
