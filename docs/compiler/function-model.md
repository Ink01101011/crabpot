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
| `Function` (a value since J105-EV), `globalThis`, `Reflect`, `Proxy` read as values; a well-known symbol (`Symbol.toStringTag`) | today's `global <name>` / `new Proxy` | VR2 eval-class / C12b | 7 + 6 |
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
`_js_get(f, "name")` reads the function's **sidecar entry** (`_js_function_face`, J105-FM2b): the
compiler writes each compiled function's NamedEvaluation name and syntactic length beside its
module, in the same table DR20's source text uses, and the runtime reads it on the first reflective
read of a function of that module. No code runs after a `def` and no registration table is built
(this spec first sketched one, `_JS_FN_FACE` filled by `_js_fn_face` after every escaping `def`; the
sidecar replaced it, J105-FMX m4). `_JsBound`, `_JsMethodValue`, `_JsBuiltin` and the resolving
functions `await` hands a thenable (`_JsAdoptFn`) answer their own faces. A callable the table does not name (a hand-written Python function, a helper without a
row, a mypyc nested function without its module's `.py`, J105-MYC1) keeps today's loud stop (`crabpot: reading 'name' of a function is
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
| `o.m(x)`, `m` unknown | `this` is `o` | `_js_call_member(o, "m", "o.m", n)(x)`, `n` the call's argument count (-1 with a spread): reads `o.m` (V8's read error for a nullish `o`, then `<text> is not a function`) and answers a callable for the arguments. A plain `def` whose `co_argcount` is `n` (or that takes `*args`) is answered as it is, the hot path; one with another count is wrapped to pad missing arguments with `undefined` and drop extra ones (`_js_loose_call_star`). A this-taking function is answered with `_js_this=o` bound (padded and cut the same way, `_js_this_call_star`); a loanword object is called with `o` as its `this` |
| `o[k](x)` | `this` is `o` (p18, p55: `2,4,8`) | `_js_call_key(o, k, "o[k]", n)(x)`, the same rule |
| `(o.m)(x)` | `this` is `o` (parentheses keep the reference; p18) | as `o.m(x)` |
| `(0, o.m)(x)` | `this` undefined (p18: `false`) | `_js_call_value(<o.m read>, "(0 , o.m)", x)` |
| `o?.m(x)`, `o.m?.(x)`, `o?.[k]?.(x)` | `this` is `o`; short-circuit to `undefined` (p18) | `_js_opt_ref(o, "m")`, then the call (a this-taking value bound to `o` as above) |
| `fn.call(t, x)` | `this` is `t`, unboxed in strict code (p24: `object:null,number:5,undefined:undefined,string:s,boolean:true`) | `_js_fn_call(fn, t, x)` |
| `fn.apply(t, a)` | CreateListFromArrayLike: holes are `undefined`, `null`/`undefined`/missing are no arguments, an array-like `{length: 2, 0: 'x'}` reads its indices (p25) | `_js_fn_apply(fn, t, a)`; a primitive `a` is V8's `TypeError: CreateListFromArrayLike called on non-object` (p84) |
| `fn.bind(t, ...p)(x)` | first `this` wins over a later `bind` and `.call` (p26: `first:1:2`, p75: `b`) | `_JsBound(fn, t, p)` |
| `arr.map(fn, t)` and every callback method with a `thisArg` | `this` is `t` (p16: `true,true,[2,3],true`); without it `undefined`; an arrow ignores it | the runtime's callback slot passes `_js_this=t` iff `fn` is in `_JS_THIS_FNS` |
| a class getter/setter `o.x` | `this` is `o` (p30) | today's (Python properties): unchanged |
| an object-literal method `o.m()` | `this` is `o` (p23: `3,20,8,70`; its getter and setter are C04's) | as `o.m(x)` above |
| a detached class method `const m = inst.m; m()` | `TypeError: Cannot read properties of undefined (reading 'x')` (p19) | section 3.6 |
| a destructured method `const {m} = inst; m()` | the same TypeError (p20) | section 3.6 |
| a method passed as a callback `[1].map(o.add)` | `TypeError: Cannot read properties of undefined (reading 'v')` (p21) | the callback gets the method value; its `this` is `undefined` |
| `inner?.call(t, x)` (ex-workflow) | `10,undefined` (p71) | the optional `_js_fn_call` |

The text argument of `_js_call_member` / `_js_call_key` / `_js_call_value` is V8's rendering of
the callee (section 9.3), so a value that is not a function raises Node's `TypeError: <text> is not
a function`.

**Why a callable is answered and then called (J105-FMX m4).** The sketch above (`_js_call_method(o,
"m", "o.m", x)`, one helper taking the arguments) was not built. JS reads `o.m` before it evaluates
the arguments (a getter or a nullish `o` throws before an argument's side effect runs), and
`_js_call_member(o, "m", text, n)(x)` keeps that order with no temporaries: Python evaluates the
callee expression, the read, before the argument list. A helper taking the arguments would evaluate
them first. The cost is that the read must know how many arguments follow, so `n` is passed: before
J105-FMX it was not, and a `def` answered as it was raised Python's `TypeError` on an extra argument
(J105-FMR B1).

### 3.3 Inside a this-taking function

`this.x` is `_js_get(_js_this, "x")`, a write `this.x = v` is `_js_put(_js_this, "x", v)`, a
member call `this.m()` is `_js_call_member(_js_this, "m", "this.m", n)()`: the general paths. `_js_get`
already raises V8's `Cannot read properties of undefined (reading 'x')` for a nullish receiver
(runtime.py 687); FM3 makes `_js_put` raise V8's `Cannot set properties of undefined (setting 'x')`
/ `... of null ...` (p85: `TypeError: Cannot set properties of undefined (setting 'x')|TypeError: Cannot set properties
of null (setting 'x')`) where it does not yet. So a plain call of a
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

Arity of a function value (J105-FM4 for arrows; J105-FMX, driver ruling `def-arity-head`, for
module function declarations). TypeScript checks a direct call's argument count, but a function
read as a value (passed, stored, aliased, cast) can be called with fewer or more arguments. So an
arrow's parameters are all `=_JS_UNDEFINED`. A module function declaration that is read as a value
anywhere in its module has the same parameters, and its `def` head also gets `*_js_extra`. Its
`__typed` twin has the same head. A missing argument then reads `undefined` and an extra one is
dropped, as in JavaScript (FMR a08 and r49, FM4 fm4_38). A function that is only ever called
directly keeps the head it was written with, so it costs nothing.

Arity of a constructor (J105-G1CXd). A JavaScript class's `__init__` gives every parameter
`=_JS_UNDEFINED`. A TypeScript one does so only where some code of the compile unit may construct the
class with fewer arguments than it requires (`lib.rs` `short_constructors`, from the names each
module's `reflect_flow.rs` walk saw): the class is read as a value (passed, stored, aliased, imported
under any name; not the callee of a `new`, the right side of `instanceof`, a heritage, an export or a
member read), a `new` of its name passes too few, a subclass with no constructor of its own is such a
class, or the unit constructs through a `.constructor` value or a static method's `this` (then every
class). A class declared in a function always does. `C.length` stays JS's (`_js_length`). Not covered:
a TypeScript class exported to code compiled in another unit that constructs it short is Python's
TypeError.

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

J105-FMX: MO lifted the whole-module refusal (owner ruling Q-MOR-1 (A)), so the run-time rows now
apply: `this` in a sloppy function is `_js_sloppy_this(_js_this)`, its receiver when the call
passes an object and a loud stop otherwise (`crabpot: \`this\` of a sloppy-mode function called
without an object receiver is outside the subset`; p31, p32, p36).

### 4.3 Module-level `this`

ESM: `undefined` (p33: `undefined,undefined`). A strict CommonJS module: `module.exports`, the same
object as `exports` (p81: `true,true,object`). FM3 compiles both: `_JS_UNDEFINED` in an ES module,
MS's exports binding in a CommonJS module (`this` at the top level is MS's
`this outside a class` refusal today). A function's `this` is never the module's.

---

## 5. Function properties

### 5.1 `name`

Node v26.13.0 (p01, p02, p04, p05, p07, p47, p73):

| Form | `name` |
|---|---|
| `const f = function () {}` | `f` |
| `const g = function inner() {}` | `inner` |
| `const h = () => 0`, `function decl() {}` | `h`, `decl` |
| `{ a: function () {}, b() {}, c: () => 0, ['d' + 1]: function () {} }` | `a`, `b`, `c`, `d1` |
| `let late; late = function () {}` | `late` |
| `const [q = function () {}] = []` | `q` |
| `export default function () {}` | `default` |
| `export default function named() {}`; `const arrow = () => 2; export default arrow` | `named`, `arrow` |
| an anonymous function in an array literal or passed as an argument | `''` |
| `foo.bind(null, 1)`; that bound again | `bound foo`; `bound bound foo`; `(() => 0).bind(null)` is `bound ` |
| a compiled-class method `k.m`; static `K.s`; the class `K` | `m`, `s`, `K` |
| builtins: `String`, `Array.isArray`, `'x'.slice`, `Object.keys`, `Set` | `String`, `isArray`, `slice`, `keys`, `Set` |
| a getter, a setter (via a descriptor, p06) | `get x`, `set x` (C12b: refused) |

The compiler computes the name with ECMAScript's NamedEvaluation rules from the syntax (the binding,
the property key, `default`, the assignment target), writes it as a literal where the function is
proven, and puts it in the face table otherwise (section 2.2). A computed key is named only when
the key is a compile-time constant (`'d' + 1`); any other computed key's function name is a
run-time loud stop when read (`crabpot: reading 'name' of a function is outside the subset`).
Today a read of `d.name` where `d` is an imported default function raises that stop (p73, LOUD at
`722b5ed`): FM2 answers it from the exporter's face entry.

### 5.2 `length`

The number of parameters before the first one with a default or the rest parameter; a destructured
parameter counts (p03: `function (x, y)` 2, `(x, y = 1, z)` 1, `(x, ...r)` 1, `({x}, [y])` 2,
`(x = 1, y)` 0, `(u, v, w) => 0` 3). TypeScript's `x?: T` is an ordinary parameter for `length`.
The compiler counts it from the syntax; it never reads `co_argcount` (an optional TypeScript
parameter is emitted with a default, so Python's count would differ). Bound: `max(0, target length
- partial arguments)` (p05: `2`, `1`).

**A defect found here (LOUD today):** `function b(x, y = 1, z)` compiles to Python that does not
parse (`SyntaxError: parameter without a default follows parameter with a default`, 3.12.13 and
3.15.2; `non-default argument follows default argument`, 3.10.20; probe p03 at `c7323ae` and
`722b5ed`). Node calls `z` `undefined` when it is not passed, so every parameter after the first
default gets `= _JS_UNDEFINED`. FM2 row 1 fixes it.

### 5.3 `prototype`

`typeof f.prototype` is `object` for a function declaration or expression, `undefined` for an arrow
and a method (p60: `object,undefined,undefined,true`). Reading it is the prototype model: it stays
the run-time stop `crabpot: reading 'prototype' of a function is outside the subset` (p60, LOUD
today), and a compile-time `F.prototype` read where `F` is proven a function is refused with the
C06b sentence of section 1.2.

### 5.4 `toString()` and `String(f)`

The source text (p61: `function add(a, b) { return a + b; }|() => 1`, MATCH today through DR20's
sidecar, `src/fnsrc.rs` and `_js_function_source`). FM keeps it: a function expression, a nested
function and an object-literal method that FM2 compiles get sidecar entries like declarations do;
a function without an entry (a bound function, a stale sidecar) keeps
DR20's uncatchable refusal. A bound function's `String()` is `function () { [native code] }` in
Node, a builtin's `function parseInt() { [native code] }` (p83): FM3/FM4 may write these fixed
texts for a `_JsBound` and a builtin value with a face; anything else without an entry is refused,
not guessed. This replaces the brief's "refuse": the exact answer exists
already.

### 5.5 `arguments`

Strict `arguments` is an array-like that is not mapped to the parameters (p63: `1,1`), has the
passed count as `length` (p15: a callback sees `3,3`; p62: `3,1:b:3,3,object,b`), and an arrow
reads its enclosing function's (p62). `arguments.callee` throws `TypeError: 'caller', 'callee', and
'arguments' properties may not be accessed on strict mode functions or the arguments objects for
calls to them` (p79). FM2 compiles exactly the forms Node's answer is reproducible for with a plain
tuple: a function that reads `arguments` gets `*_js_args` after its declared parameters (the
declared ones are rebound from it), and `arguments.length`, `arguments[i]`, `...arguments`,
`Array.from(arguments)` and `Array.prototype.slice.call(arguments, ...)` read the tuple;
`arguments.callee` raises the text above. Every other use (passed on, `typeof arguments`,
`JSON.stringify(arguments)`, a write) is refused, `arguments read as a value` (C06). MEASURED: no
G1 candidate reads `arguments`; events has 5 lines. The function's `length` is unchanged by
`*_js_args` (counted from the syntax, 5.2).

### 5.6 `new.target`

In a function called without `new` it is `undefined` (p64: `true`). A non-class function can never
be called with `new` in the subset (section 1.2), so FM2 writes `_JS_UNDEFINED` for it in a
function; in a class constructor today's `new.target.name` rule stays. Today the form prints
`expression: new.target` (C14 once unmasked): FM2 removes that refusal for functions.

### 5.7 Expandos

`visit.SKIP = 'skip'` on a function (p65: `skip,2,SKIP`) is a run-time stop today
(`crabpot: property assignment on a non-object is outside the subset`, LOUD at `722b5ed`). After
0.2.0 (ruling). Measured need: 34 source lines, in picomatch, yaml, lodash, uuid and events, none in
a G1 candidate (`expandos-dd41886.txt`). FM2 adds the compile-time C06b sentence where the target
is proven a function.

J105-G1A (row 2): a call of a function's expando whose name a builtin method row shares
(`picomatch.test(s, re)`, the `test` of a function value) with a number of arguments no row of the
name takes, on a receiver name nothing proves a string, number, boolean, array, `Map`, match or
BigInt (an imported function, a local bound to a call result, a plain object), is the property's
call with JS's arity rule (`_js_call_member`, 3.2): missing parameters `undefined` (a destructured
one with a default takes it; without one it is V8's TypeError), extras dropped, `this` the
receiver; a builtin's method reached so (a RegExp nothing proved) stops loudly at run time
(`reading the method 'test' as a value is outside the subset`). A count a row takes still goes
to the row; its fallback `_js_chain_method` calls a function's own expando of the name (`tool.has(k)`).
A proven builtin receiver keeps the refusal (`argument count for .split`). Fixtures `g1a/fn01`-`fn13`.

---

## 6. Methods read as values

### 6.1 Field or method: the rule

A member read `x.k` that is not a call is decided from the receiver's **proven type**, in this order:

1. The type has an own property `k` that is not a method (a TypeScript interface or object type
   field, a record/index signature, a compiled class's field, a key of a proven object literal):
   a property read, today's `_js_get` / attribute read. ex-workflow's `ev?.at`, `events[0]?.at`,
   `t?.at` (an event whose `at` is a string field) and `input["split"]` (a `Record`) are this case:
   today's `method .at read as a value` refusals are false (p38: `b,a,none,2`).
2. The type is a compiled class with a method `k`: the method value `_js_method_of(K, "k")`
   (section 2.3, 3.6).
3. The type is a builtin (array, string, Map, Set, RegExp, number) and `k` is a method of its
   prototype: the builtin method value (6.2).
4. Unknown (an untyped JavaScript value, `any`): `_js_get(x, "k")`, which answers an own property
   if there is one, else a builtin or class method value, else `undefined` (p37: `{at: '2025'}` gives
   `2025`, `[1]` gives a function, `undefined` short-circuits under `?.`, a string gives a function,
   `{at: 0}` gives `0`). Today `_js_get` raises `crabpot: reading the method 'at' as a value is
   outside the subset` for an array or string receiver (`_js_method_value`, runtime.py 3182); FM2
   makes it return the method value.

A plain object's inherited names (`toString`, `hasOwnProperty`, `constructor`, ...: the
`object-prototype` names list) keep today's `crabpot: reading the inherited 'k' is outside the
subset`, except `Object.prototype.toString` / `hasOwnProperty` / `propertyIsEnumerable` read as
values through `Object.prototype.<name>` (FM4, section 7.3).

### 6.2 A builtin method value

One `_JsMethodValue(proto, name, helper, length)` per prototype and name, cached. Called with a
`this` (a member call on another receiver, `.call`, a bound `this`): the method's row helper with
`this` as its receiver, when `this` is of the prototype's own class (an array for
`Array.prototype.at`); a receiver of another class (an array-like `{length, 0: ...}` handed to
`Array.prototype.slice`) runs ECMAScript's generic algorithm in Node, which crabpot does not
model: a loud stop, `crabpot: Array.prototype.slice called on a <kind> is outside the subset`,
except the `Object.prototype` methods, which are defined for every value (section 7.3).

Called plainly (`this` undefined), V8's text depends on the method (p39): `[1, 2].at` then `at(0)`
is `TypeError: Cannot convert undefined or null to object`; `'abc'.toUpperCase` then `up()` is
`TypeError: String.prototype.toUpperCase called on null or undefined`; with a receiver,
`at.call([5, 6], -1)` is `6` and `up.call('q')` is `Q`. So each builtin method value carries V8's
text for a nullish `this`, recorded from Node in the method row's proof (a hand case in
`position = "value"` form, `dictionary.md` 5.1); a method value whose row has no such recording
stops loudly instead of guessing the text.

### 6.3 Compiled-class methods

`k.m` as a value is `_js_method_of(type-of-the-definition, "m")` (identity: p08 `k.m === j.m`
`true`; name and length: p07 `function,m,2,s,K,0`). Static methods: `K.s` as a value is the
Python function stored on the class (a `staticmethod`'s function), the same object at every read.
Calling it later: section 3.6.

---

## 7. Builtins as values

### 7.1 What a builtin value is

`String`, `Number`, `Boolean`, `Array`, `Object`, `Date`, `RegExp`, `Map`, `Set`, the Error
constructors, `parseInt`/`parseFloat`/`isNaN`/`isFinite`, `Math`/`JSON` (namespace objects), and,
after VR3, `ArrayBuffer`, `DataView`, `Uint8Array`: each read as a value is the runtime object its
`position = "value"` row names (GE: `emit = "value"`, `returns = "function"`; a TOML row, a
helper and a proof, never a Rust table). The object is one per builtin, so identity holds
(p41: `S === String` `true`), it is callable with JavaScript's arguments (p41:
`String(5)` `5`, `Number('7') + 1` `8`, `Boolean('')` `false`), its `new` is the builtin's `new`
row (`new A(2)` an array of two holes, refused today as a holey array unless proven;
`new M([[1, 2]])`), its static members are the builtin's static rows read through it
(`A.isArray`, `O.keys`: today `O.keys(...)` is refused as `argument count for .keys` because the
lowering takes `O` for an unknown receiver and `.keys` for Map's method: FM4 makes a local bound
to a builtin value carry the builtin's fact), and its `name`/`length` are Node's (p47:
`String,isArray,0,2,1,slice,2,keys,7,Set`).

Static methods read as values (`const isArr = Array.isArray`, `const max = Math.max`, p40:
`true,false,ab,3,truefalse`) are the static rows' helpers with their faces, called with
JavaScript's arguments; `[[1], 2].map(isArr)` passes `(value, index, array)`.

A local or parameter named like a builtin is not the builtin (p67: `3,1,function`): the guard
`is_host_global` already decides that.

### 7.2 `x.constructor`, `new (x.constructor)(...)`

`x.constructor === Date` / `Array` / `Object` / `RegExp` / `Map` / `Set` / a compiled class
(p42: `true` seven times, `[].constructor === Object` `false`): `_js_constructor_of(x)` returns the
builtin's value object for a builtin value (a list is `Array`, a plain `dict` `Object`, a
`_JsMap` `Map`, ...) and the class for a compiled instance (today it refuses builtins, runtime.py
5395). `new (d.constructor)(0)` (p43: `0,true,2,true`; date-fns `constructFrom/index.ts:57`) is
the constructor value's `new`: `_js_new(ctor, *args)` dispatches to the builtin's `new` row or calls
the compiled class. A `constructor` the compiler cannot prove is one of these (an own
`constructor` property of a plain object) keeps C06b's refusal.

### 7.3 `instanceof` and `Object.prototype.toString.call`

`instanceof` a modelled builtin (p44, p46): `'s' instanceof String`, `1 instanceof Number`,
`true instanceof Boolean`, `'s' instanceof Object` are `false`; `{}`, `[]` and an arrow are
`instanceof Object` `true`; `null instanceof Object` `false`; a function is `instanceof Function`
`true`; `Set`, `Map`, `Array`, `Date`, `RegExp`, `Error` test the runtime class (an Error subclass
and a `TypeError` are `instanceof Error`). Written `_js_instanceof_builtin(x, "<Name>")`. Wrapper
objects (`new String('s')`, p45: `true,object,true,1`) stay refused (`new String`, C12b).

`Object.prototype.toString.call(v)` (p29) is `[object Undefined]`, `[object Null]`,
`[object Number]`, `[object String]`, `[object Boolean]`, `[object Array]`, `[object Object]`,
`[object Date]`, `[object RegExp]`, `[object Map]`, `[object Set]`, `[object Function]`,
`[object Object]` (a class instance), `[object Error]`, `[object BigInt]`, `[object Symbol]`. FM3
writes it as `_js_object_tag(v)` (also through the method value `Object.prototype.toString` and
`.call`). A compiled class that defines `Symbol.toStringTag` (CM's minimal Symbol has no
well-known symbols) and any value class not listed stop loudly. `hasOwnProperty.call(o, k)`
(p59: `true,false,true,[2,3]`) is today's own-key test.

---

## 8. Hoisting and creation

### 8.1 Nested function declarations

A declaration in a function body is hoisted to the top of that body, callable before its line
(p49: `16`). It reads the enclosing bindings live, so a `const` read before its initializer is
V8's TDZ `ReferenceError: Cannot access 'k' before initialization` (p48). FM2 emits the nested
`def` at the top of the enclosing body (before any statement) and keeps MS's TDZ guard for the
`const`/`let` it reads; Python's closure cells give the live read.

In strict code a declaration in a block is scoped to that block (p50: `1,undefined,2,undefined`):
the `def` is emitted at the top of the block's own lowering and the name is a block binding (C09's
per-block renaming), so reading it after the block is the unknown-global refusal it is today.
Sloppy Annex B (p51) does not arise (section 4).

### 8.2 Functions created in a loop

Per-iteration `let`/`const`, `for (let ...)`: each closure sees its iteration (p53: `1,2,3` and
`0,1,2`); `var`: one binding for the function, all closures see the last value (`3,3,3`, MS's
`var`). A declaration in a loop body is a new function per iteration (p54: `0,10,20,false`). FM2
uses the capture today's arrows get in loops (a default-argument or factory capture per iteration,
the existing `function defined inside a loop` analysis decides which bindings are per-iteration),
and removes the refusal where the analysis already proves the capture.

### 8.3 Named function expressions

The name is bound inside the function only, to the function itself (p52: `fact(5)` `120`,
`typeof f` outside `undefined`); assigning it throws `TypeError: Assignment to constant
variable.` in strict code (p52). FM2 binds the name as a local of the `def` that is the function
itself (the `def`'s own Python name, unexported) and refuses nothing: an assignment to it is
compiled as the TypeError (C09's const-assignment path).

---

## 9. Dynamic calls

### 9.1 Computed callees and IIFEs

`o[k](x)` with a string key is `_js_call_key(o, k, text, n)(x)` (section 3.2; p55: a field holding an arrow, a
compiled-class method and an array's `at`: `2,4,8`). J105-G1C: on a string, a method that reads no argument
(`toLowerCase`, `toUpperCase`, `trim`, `trimEnd`, `trimStart`; lodash's `createCaseFirst`: `chr[methodName]()`) is
its call row's helper, any argument ignored; any other string method by a key stays refused at run time. An IIFE `(function () { ... })()` and
`((x) => x * 2)(4)` are a `def` (or `lambda`) followed by its call (p56: `2,8,3`); its closure
keeps its locals. `(0, o.m)()` and any other callee expression: its value, then
`_js_call_value(value, text, *args)`.

### 9.2 Symbol keys

`sym in base ? base[sym](v) : ...` with `sym = Symbol.for(...)` (p57: `3,5,false,symbol`;
date-fns `constructFrom/index.ts:54`): needs CM's minimal `Symbol`/`Symbol.for` and a class method
whose key is a symbol (C04's `static or computed method` today). FM4 compiles `base[sym](v)` with
`_js_call_key` (a symbol key reads the class's symbol-keyed method), and only when CM's `in`
test is the minimal one; a symbol-keyed method of a class is C04's row (FM4 takes it only if CM or
C04 has not, and says so).

### 9.3 V8's `is not a function` text

The callee text in V8's message is its CallPrinter rendering (p58, p82, Node v26.13.0):

| Callee | Text |
|---|---|
| `o.a`, `o['a']`, `(o.a)` | `o.a` |
| `o[k]` | `o[k]` |
| `o[0]` | `o[0]` |
| `o.n.b` | `o.n.b` |
| `(0, o.a)` | `(0 , o.a)` |
| `o?.a`, `o.a?.b` | `o?.a`, `o.a?.b` |
| `o.f()` called again | `o.f(...)` |
| `o[k + '']` | `o[(k + "")]` |
| `o['x-y']` | `o.x-y` |
| `new o.a()` | `o.a is not a constructor` |
| `k()` | `k` |

FM2 writes the text from the syntax by these rules (a string-literal key prints as `.key` whatever
its characters; a binary expression in brackets is parenthesized and its string literals use
double quotes; a call in the chain prints `(...)`; the comma operator prints `(0 , x)`). A callee
form outside this table keeps today's refusal `a call whose callee V8 words differently in
\`is not a function\`` (zod's 8 lines) until a probe records its text.

### 9.4 `.apply` with an array-like

Section 3.2: `[1, , 3]` passes `undefined` for the hole, `{ length: 2, 0: 'x' }` passes `'x',
undefined`, `null` and a missing argument pass nothing (p25). A string or number as the second
argument is V8's `TypeError: CreateListFromArrayLike called on non-object` (p84).

---

## 10. Performance plan

### 10.1 What each call form costs

MEASURED (`J105-FM1-scripts/tools/bench_calls.py`, `bench-calls.txt`): ns per call, best of 7 runs
of 1,000,000 calls, the empty loop's time subtracted, the runtime's own `_js_get` /
`_js_call_member` / `_js_loosen` imported from `722b5ed`; two interleaved rounds per Python (round
2 below; round 1 within 10% except where noted). The machine carried a foreign load (load average
5-8 during the run), so differences under about 5 ns are noise.

| Form | 3.10.20 | 3.12.13 | 3.15.2 |
|---|---|---|---|
| plain `def` call `f(x)` (today) | 19.4 | 7.7 | 8.4 |
| this-taking `def`, plain call `m(x)` (default `_js_this`) | 21.9 | 12.8 | 13.8 |
| this-taking `def`, `m(x, _js_this=o)` | 22.5 | 12.7 | 13.8 |
| positional-`this` body called directly `m(U, x)` (rejected design) | 24.3 | 10.8 | 8.7 |
| `_JsFunction` wrapper, plain call `F(x)` (rejected design) | 79.9 | 74.7 | 82.4 |
| today's `_js_call_member(o, 'm', t)(x)` | 335.3 | 233.2 | 253.1 |
| `_js_call_method` (sketch), plain `def` value | 88.1 | 58.3 | 73.3 |
| `_js_call_method` (sketch), this-taking `def` | 111.7 | 80.1 | 102.1 |
| `_JsBound` call `b(x)` | 106.8 | 90.7 | 100.5 |
| `functools.partial` call (for comparison) | 18.3 | 18.8 | 22.3 |
| `.call`: `_js_fn_call(F, o, x)` | 93.1 | 65.2 | 74.2 |
| `.call` on a plain `def` | 132.9 (round 1: 70.8) | 43.5 | 51.2 |
| callback via `_js_loosen` (3 arguments to a 1-parameter `def`) | 283.6 | 232.3 | 217.7 |
| callback via today's per-site `lambda` | 47.9 | 32.7 | 43.5 |

Readings:
- The keyword `_js_this` costs 2-6 ns per call over a plain `def` and nothing for code that does
  not read `this`; the wrapper design costs 55-70 ns per plain call. Hence section 2.1.
- `_js_call_method` (the sketch, built as `_js_call_member(o, k, text, n)(x)`: section 3.2), the one new general path, is cheaper than today's `_js_call_member` (which
  builds the bound callable and calls it), so a member call of an unknown callee gets faster, not
  slower.
- `_js_loosen` costs about 220-280 ns per call (it re-reads `__code__` per call in
  `_js_call_loose`). A function value of unknown arity passed to a builtin pays it per element.
  FM2 must compute the cut once per slot in `_js_loosen` (a closure over the computed size; ESTIMATE
  under 60 ns per call) and keep the per-site `lambda` wherever the function is proven.
- `_JsBound` costs about 90-107 ns per call; kleur's 26 `bind`s are each called once per chained
  style, so this is not a hot path in any candidate.

### 10.2 The budget FM4 holds

- A function that reads neither `this` nor `arguments` and is only called directly: the same
  Python text as today (G6: bantamkit's 71 outputs change only by a class the driver rules on, as
  MSX2 did), and the same speed.
- B3 closure (`scripts/adlc-b3-closure.py`) and DR-R16 (`scripts/dr-r16/run.sh`): interleaved best
  of 7 at FM2's start SHA and at FM4's final SHA, on 3.10.20, 3.12.13 and 3.15.2: within noise. A
  difference above noise is a finding for FMR with the numbers, as MSR's 3.10 live-binding cost
  was.
- FM4 re-runs `bench_calls.py` against the real helpers (not the sketches above) and reports the
  table again; a real helper more than 20% slower than its sketch row is a finding.

---

## 11. Runtime placement and size

MEASURED at `722b5ed` (`gate.py`'s `sizes()`, `sizes-722b5ed.json`): core `runtime.py` 337,084 B,
shipped core 216,102, largest submodule 131,126 (`_regex.py`), total 490,751. Limits: core
455,000, shipped 309,000, each submodule 150,000, total 650,000.

ESTIMATE of FM's helpers (bytes of Python source, from the sketches in `bench_calls.py` and the
size of today's comparable helpers, e.g. `_js_call_member` + `_js_call_value` are about 1.6 KB):

| Helper | Where | ESTIMATE |
|---|---|---|
| `_JS_THIS_FNS`, `_js_this_fn`, `_JS_FN_FACE`, `_js_fn_face`, `name`/`length` in `_js_get`'s function branch | core (read on every reflective read) | 1.5 KB |
| `_js_call_method` (built as `_js_call_member` with an argument count, and `_js_opt_ref`), `_js_put`'s nullish text | core (every unknown member call) | 2 KB |
| `_js_loosen` cut computed once | core (replaces today's) | 0.3 KB |
| `_JsBound`, `_js_fn_call`, `_js_fn_apply`, `_js_fn_bind` | new lazy submodule `_function.py` | 3.5 KB |
| `_JsMethodValue`, `_js_method_of`, the method-value cache and its nullish-`this` texts | `_function.py` | 4 KB |
| `_js_object_tag`, `_js_instanceof_builtin`, `_js_constructor_of` for builtins, `_js_new` | `_function.py` | 3.5 KB |
| builtin value objects and their faces (value rows' helpers) | `_function.py`, rows in `dictionary/ecma/*.toml` | 3 KB |
| `arguments` (`*_js_args` reads, `callee` text) | core | 0.7 KB |
| **total** | core ~4.5 KB, `_function.py` ~14 KB | **~18.5 KB (range 13-28)** |

So after FM the core is about 341.6 KB of 455,000 and the total about 509 KB of 650,000 on top of
`722b5ed`; P5's whole-job estimate for FM was 20 KB and stands. `_function.py` follows HP3's
recipe (its file, one `_JS_SUBMODULES` line with prefixes the core never uses otherwise, e.g.
`("_js_fx_", "_JsFx", "_JS_FX_")`, so the helpers above are spelled with those prefixes; one
`RUNTIME_SUBMODULES` line in `src/lib.rs`; the core's `TYPE_CHECKING` import; the G6 `new_files`
entry; `tests/runtime_split.rs`). Each FM unit reports its measured byte delta per file; a row that
would cross a limit stops on that row.

---

## 12. Unit split

P5's default is confirmed, with these amendments (the driver amends the briefs):

| Unit | Takes (sections) | Lines at 722b5ed |
|---|---|---|
| FM2 | functions as values without `this`: function expressions (5.1, 8.3), non-arrow callbacks (3.4) and `_js_loosen`'s cut (10.1), nested and in-loop functions (8.1, 8.2), methods read as values and the field-vs-method rule (6), computed callees, IIFEs and V8's callee text (9.1, 9.3), the face table (2.2), **plus**: the defaulted-parameter defect (5.2, p03), strict `arguments` (5.5), `new.target` in functions (5.6), the C06b compile-time sentences for prototype assignments and expandos (1.2, so events does not turn into run-time stops), and the `NAMED` rows for `global arguments` and `expression: new.target` | 227 |
| FM3 | `this` (3), `.call`/`.apply`/`.bind` and `_JsBound` (3.2, 5.1), object-literal methods, detached methods (3.6), module-level `this` (4.3), `_js_put`'s nullish text (3.3), `Object.prototype.toString.call` (7.3), the `thisArg` arity lines (`.forEach(fn, t)`, counted under `argument count` today), the C06b sentence for constructor bodies, sloppy mode staying refused (4.2) | 97 |
| FM4 | builtins and builtin statics as values (7.1), the builtin-valued local's facts (`O.keys`, 7.1), `x.constructor` and `new (x.constructor)` (7.2), `instanceof` builtins (7.3), symbol-keyed calls (9.2), the measurements (10.2), G1 projection | 85 |
| after 0.2.0 | prototype model (C06b), expandos, sloppy mode, wrapper objects, `instanceof Promise` (C11) | 63 + 48 + 3 |
| not FM | `argument count` rows (VR3, DX), `Function` (VR2 eval-class), `Reflect`/`globalThis`/`Proxy` (C12b) | 6 + 7 + 6 |

Moved from P5's default, and why:
- `arguments` and `new.target` to FM2 (P5 left them unassigned): the ruling makes them exact where
  reproducible, and both are function-body features FM2 is already lowering.
- The prototype-assignment and expando refusals to FM2: FM2's function expressions are what
  unmask them (events' 8 lines), so FM2 must not leave them to fail at run time.
- `Object.prototype.toString.call` stays FM3 (as P5 had it), and FM3 owns `_js_object_tag`; FM4's
  `instanceof` uses the same class table, so FM4 reads FM3's helper.

---

## 13. Owner questions (each with a recommended default)

1. **Sloppy-mode CommonJS.** Keep MS's whole-module refusal in 0.2.0 (no corpus line needs it,
   MEASURED), with the per-form plan of 4.2 for later. *Default: yes.*
2. **`arguments`.** Compile the five reproducible strict forms of 5.5 in FM2 and refuse the rest.
   *Default: yes* (small, exact; only events uses it today).
3. **Expandos.** After 0.2.0 (the ruling), with a compile-time C06b refusal where the target is
   proven a function. *Default: as ruled.*
4. **A detached compiled-class method whose first step is not a `this` read** (3.6 case 3): a loud
   stop rather than V8's exact error, so that method bodies keep `self.x`. *Default: yes.*
5. **The face table changes bantamkit's G6 bytes** if a bantamkit function escapes as a value
   (FM2 measures). *Default:* a narrow G6 class under the MSX2 ruling, proposed by FM2 and added
   only on the driver's note.
6. **Builtin method values with a receiver of another class** (`Array.prototype.slice.call(arrayLike)`,
   6.2): a loud stop in 0.2.0 except the `Object.prototype` methods and `arguments`. *Default: yes.*
7. **Function `toString`**: keep DR20's exact sidecar texts and add entries for the functions FM
   compiles (5.4), instead of the brief's "refuse". *Default: yes.*
