# The function model (0.2.0 specification)

Status: specification for crabpot 0.2.0 (job105 unit J105-FM1, 2026-12-21). Nothing here is
implemented yet. Units FM2, FM3 and FM4 build it; section 12 says which part each one builds.
Base: crabpot `main` at `722b5ed` (job MS merged); the first measurements were taken at `c7323ae`
and at MS's reviewed tip `dd41886`, and the three agree wherever MS did not move a line. Line
numbers below are of `src/lower.rs` and `python/crabpot/runtime.py` at `722b5ed`. Scripts named
`J105-FM1-scripts/...` are the unit's evidence, kept outside this repository (bantamkit
`.shiftwork/briefs-job105/J105-FM1-scripts/`): the per-line ledgers (`ledger-<sha>.tsv`), the 82
probe programs with their recorded Node answers (`probes/<name>/main.node.txt`), the probe runs
(`run-<sha>-py<v>.tsv`) and the micro-benchmarks (`bench-calls.txt`).

In this document **MEASURED** means a command was run (the script is named); **ESTIMATE** means it
was not. Every JavaScript answer quoted is the recorded output of Node v26.13.0 for the probe
named beside it; none is written from memory, and a recorded answer is never edited.

Owner rulings that bind here (2026-12-20/21): sloppy-mode `this`, `arguments` and function expandos
are exact where Node's answer can be reproduced and a loud stop otherwise, and expandos come after
0.2.0 (QUESTIONS-P1 Q7, the driver's note to J105-FM1); NKX reserves the source name `self`, so
nothing here relies on a source `self` being usable.

---

## 0. The model, in plain words

A JavaScript function is an object: it has a name and a length, it can be passed around and
compared, and when it is called it receives a hidden extra argument, `this`, chosen by the call
site (`o.m()` passes `o`, `f()` passes `undefined` in strict code). A Python function has none of
this: `this` does not exist, and a method read from an instance comes back already bound to it.

crabpot keeps every function that needs none of this a plain Python `def`, called directly, with
today's call text: the model costs nothing where it is not used. A function that reads `this`
gets `this` as an extra keyword argument, `_js_this`, which the call site fills in. Only values
that JavaScript has and Python does not (a bound function, an unbound method read off a class, a
builtin method read as a value) become **loanword** objects from the runtime. Whatever the
compiler cannot prove at compile time is decided at run time by a small number of helpers, and
whatever those cannot answer exactly stops loudly (an uncatchable `crabpot: ... outside the
subset` error), never with a different answer.

---

## 1. Scope

### 1.1 What 0.2.0 compiles

MEASURED at `722b5ed` (`ledger-722b5ed.tsv`, the gate's own classifier on `gate.py --members
require` output; C06 264, C06b 6, C08 193 lines, ex-workflow's 11 lines included; the C12 lines
counted are the builtins read as values):

| Unit | Lines | What (refusal as printed, lines) |
|---|---|---|
| FM2 | 227 | `function expression` without `this`/`arguments` 113; `call of a computed callee` 23; `callback that is not an inline arrow function` 21; `method .X read as a value` 43 (`.end` 17, `.get` 8, `.tagName` 4, `.test` 4, `.at` 3, `.createNode` 2, `.resolve` 2, `.toJSON` 2, `.split` 1); `nested function declaration` 14; `function defined inside a loop` 5; `a call whose callee V8 words differently in is not a function` 8 |
| FM3 | 97 | `builtin method .call` 36, `.bind` 29, `.apply` 8; `this outside a class` (not a constructor) 10; `function expression` reading `this` 9; `object method that uses this, super or arguments` 5 |
| FM4 | 85 | `instanceof` a modelled builtin 16; builtins and builtin statics read as values 67 (`Object` 15, `Array` 12, `Date` 5, `Error` 5, `Math` 5, `JSON` 3, `String` 3, `Map`, `Set`, `RegExp` 2 each, ...); `new (x.constructor)(...)` 2 |

That is 409 lines: C08 all but the six `argument count` lines (rows, not FM: VR3's typed-array
`.set` 4, `.includes` 1, `.test` 1), and the C06 core: `this` in functions and object-literal
methods, function expressions, `.call`/`.apply`/`.bind`, non-arrow callbacks, methods read as
values, builtin functions and constructors read as values, `x.constructor`,
`new (x.constructor)(...)` and `instanceof` where the constructor is proven.

### 1.2 What stays refused, with its sentence and class

| Form | Sentence (printed as `unsupported <sentence>: <source>`) | Class | Lines at 722b5ed |
|---|---|---|---|
| `this` in a function that is a constructor or a prototype method (a function named after `new` or in `F.prototype...` anywhere in the package) | `this in a function constructor or prototype method (prototype model)` (new) | C06b | 41 (lodash) |
| A function expression assigned to `F.prototype.m` / `F.prototype = {...}` | `assignment to a function's prototype (prototype model)` (new; FM2 must refuse it at compile time once the function expression itself compiles, or the events lines turn into run-time stops) | C06b | 8 (events) |
| `new f(...)` of anything but a compiled class or a builtin row (a plain or bound function: probe p27) | `new of a function that is not a class (prototype model)` (new; today `new B` classifies as C13, which is wrong) | C06b | 3 + 1 |
| `instanceof F`, F not a compiled class nor a modelled builtin (`Ctor instanceof Ctor`, `t.nodeClass`, `File`) | today's `instanceof anything but a compiled or Error class` | C06b | 10 |
| `instanceof Promise` | today's | C11 | 48 |
| `extends <expr>` | today's `extends anything but an Error class` | C04/C06b | 3 |
| `new (x.constructor)(...)` where `x`'s constructor is not proven | today's `new (x.constructor)` | C06b | — |
| an expando: `f.x = v` on a function (p65) | `property assignment on a function (expando)` (new, compile time where `f` is proven a function; the run-time stop `property assignment on a non-object` stays for the rest) | C06b | 0 refused today; 34 source lines in the corpus (`expandos-dd41886.txt`: picomatch 11, yaml 11, lodash 5, uuid 4, events 3), none in a G1 candidate |
| a sloppy-mode CommonJS module | MS's `global module (a CommonJS module without a 'use strict' directive runs in sloppy mode, which the subset does not compile)` | C01 | 0 (every CommonJS file of the corpus has the directive, MEASURED) |
| `Function`, `globalThis`, `Reflect`, `Proxy` read as values | today's `global <name>` | VR2 eval-class / C12b | 7 + 6 |
| an object-literal getter or setter | today's `object method or accessor` | C04 | (C04's) |
| a getter's or setter's own function (`Object.getOwnPropertyDescriptor(o, 'x').get`, p06) | today's builtin-call refusal | C12b | — |
| `arguments` read as anything but `arguments.length`, `arguments[i]`, `...arguments`, `Array.from(arguments)` or `Array.prototype.slice.call(arguments, ...)` | `arguments read as a value` (new) | C06 | 0 (`arguments-newtarget-dd41886.txt`: 5 source lines, all in events) |

Every new sentence gets a `NAMED` row in `scripts/corpus/classify.py`, a row in
`tests/corpus_classify.rs` where the pinned table needs it, and a line in `docs/compiler/subset.md`,
in the unit that first prints it. Two of today's sentences classify wrongly once FM unmasks them
(MEASURED with `classify.classify_line`): `global arguments` is C13 (it is C06) and
`expression: new.target` is C14 (FM2 compiles it, section 5.6). C14 stays 0.

### 1.3 Why this split

The 0.2.0 part is what the G1 candidates and ex-workflow need (minimist 2 lines, kleur 28, qs 85,
date-fns 6, dequal 10, semver 3, ex-workflow 11; ledger), and every form in it has an exact Python
meaning at a cost the call paths can pay (section 10). The prototype model (constructor functions,
`F.prototype`, `new F`, expandos, `instanceof F`) needs property descriptors and an object whose
`[[Prototype]]` is mutable: the research's L item, which no G1 candidate needs (cost: lodash's 41
constructor lines, events' prototype lines and zod's 10 `instanceof` lines stay refused).

---

## 2. The loanword

### 2.1 Three faces of a function value

| Face | What it is in Python | When |
|---|---|---|
| **plain** | a `def` (or a lowered arrow's `def`), exactly today's | the function reads neither `this` nor `arguments`; this is every function today |
| **this-taking** | a `def` with one more parameter, keyword-only: `def f(a, b, *, _js_this=_JS_UNDEFINED)` | the function's own body (not a nested non-arrow function's) reads `this`, or an arrow inside it does |
| **loanword object** | an instance of a runtime class: `_JsBound`, `_JsMethodValue` | a value JavaScript has and Python does not: a bound function (`f.bind(t, ...)`), a compiled-class method read as a value, a builtin prototype method read as a value |

A this-taking function is still a `def`, not a wrapper: a plain call `f(1)` passes nothing and
gets `this = undefined`, which is strict-mode JavaScript's answer, at a cost of 1-6 ns over a
plain call (MEASURED, section 10) and with the function's identity untouched. Rejected
alternative: a `_JsFunction` wrapper object around every this-taking function costs 65-80 ns per
plain call (it pays `__call__` and an argument tuple), and a builtin calling a callback pays it per
element.

Why the keyword `_js_this`: the `_js` prefix is the compiler's (`py_name` spells a source name that
starts `_js` as `_jsv...`, `src/lower.rs` 2738), so no source parameter, local, import or runtime
name can be `_js_this`; a source `self`, `this_` or `self_` stays an ordinary parameter (probe p66:
`S/U/T,Y:X`). It is keyword-only, so `_js_loosen`'s parameter count (`co_argcount`, which excludes
keyword-only parameters) and the callback arity rule do not change.

The runtime knows which `def`s take `this` from one set, `_JS_THIS_FNS`, filled by one statement
after each such `def` (`_js_this_fn(f)`). A set is used, not `__kwdefaults__` introspection,
because a mypyc-compiled function (bantamkit's build) may not carry Python function attributes.

### 2.2 How each kind of callable answers JavaScript's questions

| | plain `def`, lowered arrow | this-taking `def` | `lambda` callback wrapper (today) | runtime helper (a row's `py`) | compiled class | compiled-class method value | builtin method value | bound function |
|---|---|---|---|---|---|---|---|---|
| `typeof` | `function` (callable) | `function` | (never reaches JS code) | `function` | `function` | `function` | `function` | `function` |
| `.name` | proven: a literal; else the face table, else loud | same | — | the face table (rows give it) | `_js_name` | the method's name | the method's name (p47: `slice`, `isArray`) | `bound <name>` |
| `.length` | proven: a literal; else the face table, else loud | same | — | the face table | the constructor's length | the method's | Node's (p47: `[].map.length` 1, `Math.max.length` 2) | `max(0, length - partials)` |
| `.call` / `.apply` | `this` ignored (exact: the body never reads it) | `this` passed as `_js_this` | — | the row's `this` rule | refused (a class is not callable) | `this` checked (section 3.6) | the receiver | its own `this` wins (p75: `b`) |
| `.bind` | `_JsBound` | `_JsBound` | — | `_JsBound` | refused | `_JsBound` | `_JsBound` | `_JsBound` of the bound |
| `===` | identity | identity | — | identity | identity | identity (cached per class and name) | identity (one object per prototype and name) | identity (`f.bind() !== f.bind()`, as JS) |

`.name` and `.length` are compile-time constants wherever the compiler proves which function a
value is (a function declaration, a `const` bound to a function expression or arrow, an
object-literal method of a proven literal, a compiled-class method): the literal is written and
nothing is read at run time. Where it does not (a parameter, a property of an unknown object),
`_js_get(f, "name")` reads the **face table** `_JS_FN_FACE: dict[callable, (name, length)]`, filled
by `_js_fn_face(f, "name", length)` after the `def` of every function whose value escapes into
compiled code other than a builtin callback slot (stored, returned, passed to a compiled function,
compared). A callable the table does not name (a hand-written Python function, a helper without a
row, a mypyc nested function) keeps today's loud stop (`crabpot: reading 'name' of a function is
outside the subset`, runtime.py 734). FM2 measures what the registrations do to bantamkit's G6
bytes; a change is proposed as a narrow G6 class under the MSX2 ruling, never widened silently.

### 2.3 Identity

JavaScript answers `o.m === o.m`, `k.m === j.m` (two instances of one class), `[].at === [].at`,
`Array.isArray === Array.isArray` and `'a'.split === 'b'.split` with `true` (p08: seven `true`), and
a function read twice through a computed key is the same function (p09). A fresh wrapper per read
would answer `false`: a silent mismatch. So:

- a plain or this-taking `def` is its own value; reading it twice gives the same object; passing a
  module function to a compiled function passes the `def` itself, so `list.indexOf(h)` finds it
  (p76: `0,-1,1,true,true,true`; MATCH today, and FM2 must keep it);
- a compiled-class method read as a value is `_js_method_of(cls, name)`, created once per
  `(class that defines it, name)` and cached (`_JS_METHOD_VALUES`), so `k.m === j.m` and
  `K.prototype.m === k.m`; a subclass that does not override `m` gives the base's object;
- a builtin method read as a value is one `_JsMethodValue` per (prototype, name), made at first
  read and cached (`[].at === [1].at`);
- a builtin read as a value is the one object its value row names (section 7), so `S === String`
  (p41: `true`);
- the callback `lambda` the lowering writes today around a module function passed to a builtin
  (`rows.map(dumpsLine)`, subset.md) never reaches compiled code, so its identity is never
  observed; a function passed to a builtin that hands it back to compiled code is out of the
  subset's builtins (none does).

`Map`/`Set` keys and `WeakMap` keys use Python identity, which is JavaScript's for every face above.
Today's refusal of a bound Python method as a WeakMap key (`_js_weak_key`, runtime.py 1200) stays
true: a `_JS_BOUND_METHOD` (Python's `MethodType`) never reaches compiled code after FM2, because a
compiled-class method read as a value is `_js_method_of`, not `getattr`.

---

## 3. Calling convention for `this`

### 3.1 Where `this` comes from

`this` is the receiver of a member call, the first argument of `.call`/`.apply`, the bound `this`
of a bound function, a builtin's `thisArg`, or `undefined`. Inside a this-taking function it is
the parameter `_js_this`; inside a compiled class's method it stays Python's `self` (unchanged);
inside an arrow it is the enclosing function's (`_js_this` or `self` by closure, p22: `[5,10]`,
p74: a class-field arrow reads the instance, `2`).

### 3.2 Every call form (strict code: ESM, TypeScript, class bodies, `'use strict'` CommonJS)

| Form (probe) | Node v26.13.0 | Written as |
|---|---|---|
| `f(x)`, `f` proven this-taking | `this` undefined (p17: `true,undefined`) | `f(x)` (the default) |
| `f(x)`, `f` unknown | same | `f(x)`: a `def` takes the default, `_JsBound`/`_JsMethodValue` handle it in `__call__` |
| `o.m(x)`, `o` a proven object literal, `m` a proven this-taking method | `this` is `o` (p18) | `m_py(x, _js_this=o)` |
| `o.m(x)`, `m` unknown | `this` is `o` | `_js_call_method(o, "m", "o.m", x)`: reads `o.m` as `_js_call_member` does today (V8's read error for a nullish `o`, then `<text> is not a function`), then passes `_js_this=o` iff the value is in `_JS_THIS_FNS`, calls a loanword object with `o` as its `this`, and calls anything else as it is |
| `o[k](x)` | `this` is `o` (p18, p55: `2,4,8`) | `_js_call_method(o, k, "o[k]", x)` |
| `(o.m)(x)` | `this` is `o` (parentheses keep the reference; p18) | as `o.m(x)` |
| `(0, o.m)(x)` | `this` undefined (p18: `false`) | `_js_call_value(<o.m read>, "(0 , o.m)", x)` |
| `o?.m(x)`, `o.m?.(x)`, `o?.[k]?.(x)` | `this` is `o`; short-circuit to `undefined` (p18) | the optional form of `_js_call_method` |
| `fn.call(t, x)` | `this` is `t`, unboxed in strict code (p24: `object:null,number:5,undefined:undefined,string:s,boolean:true`) | `_js_fn_call(fn, t, x)` |
| `fn.apply(t, a)` | CreateListFromArrayLike: holes are `undefined`, `null`/`undefined`/missing are no arguments, an array-like `{length: 2, 0: 'x'}` reads its indices (p25) | `_js_fn_apply(fn, t, a)`; a primitive `a` is V8's `TypeError: CreateListFromArrayLike called on non-object` |
| `fn.bind(t, ...p)(x)` | first `this` wins over a later `bind` and `.call` (p26: `first:1:2`, p75: `b`) | `_JsBound(fn, t, p)` |
| `arr.map(fn, t)` and every callback method with a `thisArg` | `this` is `t` (p16: `true,true,[2,3],true`); without it `undefined`; an arrow ignores it | the runtime's callback slot passes `_js_this=t` iff `fn` is in `_JS_THIS_FNS` |
| a class getter/setter `o.x` | `this` is `o` (p30) | today's (Python properties): unchanged |
| an object-literal method `o.m()` | `this` is `o` (p23: `3,20,8,70`; its getter and setter are C04's) | as `o.m(x)` above |
| a detached class method `const m = inst.m; m()` | `TypeError: Cannot read properties of undefined (reading 'x')` (p19) | section 3.6 |
| a destructured method `const {m} = inst; m()` | the same TypeError (p20) | section 3.6 |
| a method passed as a callback `[1].map(o.add)` | `TypeError: Cannot read properties of undefined (reading 'v')` (p21) | the callback gets the method value; its `this` is `undefined` |
| `inner?.call(t, x)` (ex-workflow) | `10,undefined` (p71) | the optional `_js_fn_call` |

The text argument of `_js_call_method` / `_js_call_value` is V8's rendering of the callee
(section 9.3), so a value that is not a function raises Node's `TypeError: <text> is not a
function`.

### 3.3 Inside a this-taking function

`this.x` is `_js_get(_js_this, "x")`, a write `this.x = v` is `_js_put(_js_this, "x", v)`, a
member call `this.m()` is `_js_call_method(_js_this, "m", "this.m")`: the general paths. `_js_get`
already raises V8's `Cannot read properties of undefined (reading 'x')` for a nullish receiver
(runtime.py 687); FM3 makes `_js_put` raise V8's `Cannot set properties of undefined (setting 'x')`
/ `... of null ...` (Node v26.13.0's text, run by FM1) where it does not yet. So a plain call of a
function that reads `this` answers exactly as Node does, with no check of its own.

### 3.4 Builtin callbacks

`arr.map(parseInt)` gives `1,NaN,NaN` (p11): a function value passed to a builtin receives
`(value, index, array)` (`reduce`'s four; `replace`'s match, captures, offset, string, p69). FM2
passes a function value through the existing slot (`_js_loosen`), which already cuts and pads
arguments to a declared function's parameters (p14 `17,15`, MATCH today). A builtin function value
(`parseInt`, `Number`, `Boolean`, `String`) is the helper of its `position = "value"` row, which
takes JavaScript's arguments positionally and ignores the rest (section 7).

### 3.5 Arrow functions

An arrow never takes `_js_this` and is never in `_JS_THIS_FNS`, so `.call`, `.apply`, `.bind` and
`thisArg` cannot change its `this` (p75: `lex`; p16: an arrow given `thisArg` still sees its
enclosing function's `this`, here `undefined`).

### 3.6 A compiled-class method read as a value and called later

`_js_method_of(K, "m")` is a `_JsMethodValue` holding `K.m` (the Python function, `self` first).
Called with a `this` (by `.call`, a member call on another object, a bound `this`):

1. `this` is an instance of `K` (or of a subclass): `K.m(this, *args)`. Exact (p70: `10,14`).
2. `this` is `undefined` or `null`, and the compiler recorded that the method's first evaluated
   step is a read or write of a property of `this` (`this.x`, `this.m()`, `this.x = v`, nothing
   before it with an effect): V8's `TypeError: Cannot read properties of undefined (reading 'x')`
   (or `set ... (setting 'x')`) is raised before the body runs. Exact, because nothing observable
   precedes the error in Node either (p19, p20, p21). The compiler stores that fact on the method
   (`_js_this_first = ("read", "x")`), an attribute of the class, not of the method.
3. Anything else (a body that does something first; a `this` of another class; a primitive): a
   loud stop, `crabpot: calling the method K.m with a this that is not a K instance is outside the
   subset`. The body is not run.

The receiver of a compiled method stays Python's `self`, read as `self.x`, so case 3 cannot be
made exact without giving up the attribute fast path in every method; it is the price of keeping
today's method bodies (and bantamkit's bytes) unchanged.

---

## 4. Strict and sloppy code

### 4.1 Which code is which

ESM modules, TypeScript files, class bodies and CommonJS modules with a `'use strict'` directive are
strict. Job MS decides which `.js` file is CommonJS (Node's rules, subset.md J105-MS2) and refuses
every CommonJS module without the directive, as a whole, at compile time. MEASURED: no corpus
package prints that refusal at `722b5ed`; every CommonJS file of the corpus (qs, minimist, events,
semver) has the directive. So in 0.2.0 **all compiled code is strict**, and FM implements strict
semantics only.

### 4.2 What sloppy mode would change (recorded, refused in 0.2.0)

| Form (probe, sloppy CommonJS) | Node v26.13.0 sloppy | strict | Reproducible? |
|---|---|---|---|
| a plain call's `this` (p31) | `globalThis` (`true,object`) | `undefined` | only with a global object, which the subset does not model (`global globalThis` is refused) |
| a primitive `this` (p32) | boxed: `object,object,object,true,true,object` | the primitive | only with wrapper objects (refused, `new String`) |
| a callback without `thisArg` (p36) | `globalThis`; `thisArg` 4 boxed (`true,object`) | `undefined`; `number` | as above |
| `arguments` after a parameter write (p72) | mapped: `9,9` | unmapped: `1,1` (p63) | yes, statically detectable |
| a function declared in a block (p51) | Annex B: visible after the block (`undefined,function`) | block-scoped (p50: `1,undefined,2,undefined`) | yes, statically |
| a write to a frozen object (p77) | ignored: `1,undefined` | TypeError | a run-time difference |
| assigning a named function expression's own name (p78) | ignored: `function` | `TypeError: Assignment to constant variable.` (p52) | statically detectable |

Decision: MS's whole-module refusal stays in 0.2.0, because no corpus line needs sloppy code and
four of the seven rows above would be run-time stops anyway. If the owner lifts it later, the
rule is the ruling's: the statically detectable rows are compiled exactly (Annex B hoisting,
mapped `arguments`, the ignored name assignment) and the run-time rows stop loudly when they
happen (a sloppy function called without a receiver or with a primitive `this` that it reads; a
write to a frozen object in sloppy code).

### 4.3 Module-level `this`

ESM: `undefined` (p33: `undefined,undefined`). A strict CommonJS module: `module.exports`, the same
object as `exports` (p81: `true,true,object`). FM3 compiles both: `_JS_UNDEFINED` in an ES module,
MS's exports binding in a CommonJS module (`this` at the top level is MS's
`this outside a class` refusal today). A function's `this` is never the module's.
