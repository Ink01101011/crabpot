# Changelog

All notable changes to crabpot. `#N` is the pull request.

## 1.0.0 (not released)

This section covers the changes after 0.1.0 development reached #47 (`615f25d`). 0.1.0 itself was never published.
Gate numbers for 1.0.0 are not recorded here yet: <!-- GT1: measured -->

### Packaging and runtime

- HP (#56): the runtime is also the `crabpot-runtime` Python package, built offline and reproducibly; package mode checks it at import. The RegExp engine loads only when used.
- PY (#59): RegExp case folding and group names use Unicode 17.0 tables, so every supported Python answers as Node does.
- PY2 (#61): `toLowerCase` (final sigma included) and `normalize` answer as Node does on older Pythons; the tables are thread-safe.
- PY3 (#71): the runtime package requires Python 3.11 or later.
- Runtime limits (#83, #86): the size limits were raised while this release's jobs merged; RTS set the final ones.
- RTS (#100): cold runtime code moved into lazily loaded submodules, so a program loads only what it uses.
- CPU (#98): compile time brought back down; the emitted code is byte for byte the same.
- RX (#62): the RegExp engine is faster, thread-safe, and still answers as Node does.

### Modules and scopes

- MA (#60): `.js` and `.mjs` sources compile in package mode; more ES module forms and block-scoped twins.
- NK (#64): names are compared as Python reads them (NFKC), so two source names can no longer collide silently.
- NKX (#67): a source name `self` no longer replaces the instance; a class that would shadow a Python builtin is refused.
- MS (#65): module-level state, `var`, static CommonJS, and imports that load in source order.
- MO (#81): `module` / `exports` / `require` in ES modules, namespace objects, import cycles, `node:` modules and package dependency closures.
- SC (#82): block scoping, shadowing, catch bindings and nested or defaulted destructuring as V8 does them.

### The meaning dictionary

- DX (#57): the meaning of each built-in is data (a row) with a proof run on Node; a project can add its own rows.
- GE (#63): a row can be guarded by proven facts, can refuse, and can warn.
- OP (#68): `==`, `!=`, unary `+`, `void`, truthiness, and every compound and logical assignment.
- VR (#70): more vocabulary rows and binary data; `eval` and `new Function` throw the error Node throws when code generation is disallowed; `Function('return this')` is the global object.
- TF (#80): more array and string rows; holes and Symbol conversion fixes.

### Language

- CM (#74): classes whose members are only assigned (`this.x = ...`), static getters, `Symbol(description)`.
- DT (#76): `Date`: construction, getters, setters, formatting and parsing, in the process time zone.
- CF (#77): labels, `switch` fall-through, `for-in` in V8's key order, `for-of` into an existing binding.
- EX (#84): updates, assignments and destructuring used as values.
- SY (#87): class syntax: static fields and blocks, computed keys, setters, `#private`, generator methods.
- SY2X (#90): an object returned by a base constructor is never dropped silently; Error heritage text as V8 writes it.
- SY3 (#99): object-literal accessors, members named like Python keywords, undeclared members read through the heritage chain.
- FM1 (#66): the specification of the function model.
- FM (#91): functions as values: function expressions, nested declarations, `this`, arity, built-ins as callbacks.
- PM (#97): the prototype model: `new F`, `F.prototype`, prototype chains, `instanceof`, `new.target`.
- RF (#95): property descriptors, symbols, `Proxy` and `Reflect`.

### Numbers, types and performance

- BI (#88): the BigInt value model and `**`.
- TF2 (#94): an integral float stored by a typed function prints as Node prints it; fewer wraps where types are proven.
- TF2X (#96): proven receivers call built-ins directly.

### Node built-ins

- AS (#93): promises, the microtask order of `await`, and top-level `await`.
- NG (#92): `process`, `console` printing as `util.inspect` does, `crypto.randomUUID` and other Node globals.
- NG2 (#85): WHATWG `URL` and `URLSearchParams`.
- BY (#89): `Buffer`, base64, `TextEncoder` and `TextDecoder`.

### Fixes

- FX1 (#69): eight lowering fixes (`toString` arguments, extra arguments to built-ins, float products and literals).
- OPX (#72): `-=` on members, BigInt comparisons and `++`/`--`, the catchable `TypeError` on a failed write.
- FX2 (#73): built-in aliases, and float results that reach Python callers as integers where Node's value is one.
- FX3 (#75), FX4 (#78): an integral float leaves every exit as an integer; binary `-` follows JS.

### Measurement (not shipped to users)

- CH (#58): the bantamkit comparison checks every function body in order.
- CS (#79): differential cases for six corpus packages.

### Pending (GT1 fills in)

- G1A: named imports from CommonJS modules, a class declared inside a function, and expando calls, so dequal, picomatch and semver match their cases. <!-- GT1: PR #, confirm -->
- G1B: `node:crypto` `createHash`, `AbortSignal.abort`, a function's own `arguments`, array holes, built-ins read as values. <!-- GT1: PR #, confirm -->
- G1C: cases that lodash and events stopped on loudly once they compiled (global object reads, symbol keys, `console.warn = fn`, anonymous function text). <!-- GT1: PR #, confirm -->
- G1CY: silent differences fixed: writes on frozen or sealed objects in sloppy files, members of `Symbol.prototype`, a saved console method. <!-- GT1: PR #, confirm -->
- G1CX: the compiler findings of the G1C review, the remaining loud lodash and events cases, and cheaper object literals. <!-- GT1: PR #, confirm -->
- LS: `src/lower.rs` split into grouped submodules; no change in behaviour. <!-- GT1: PR #, confirm -->
- LM0a: new dictionary row forms (return kinds, class loanwords, bound arguments, getters as values). <!-- GT1: PR #, confirm -->
- LM0b: rows for dotted paths and property reads. <!-- GT1: PR #, confirm -->
- LM0c: name lists and operator rows in the row schema. <!-- GT1: PR #, confirm -->
- LM1: values and constants become rows. <!-- GT1: PR #, confirm -->
- LM2: constructors, and built-ins called without `new`, become rows. <!-- GT1: PR #, confirm -->
- LM3: static and global calls become rows. <!-- GT1: PR #, confirm -->
- LM4: property reads become rows. <!-- GT1: PR #, confirm -->
- LM5: `instanceof`, equality, nullish, logical and unary operators become rows. <!-- GT1: PR #, confirm -->
- LM6: name lists become data. <!-- GT1: PR #, confirm -->
- LM7: fast methods on proven receivers become rows. <!-- GT1: PR #, confirm -->
- LM8: rows feed the type facts. <!-- GT1: PR #, confirm -->
- LM9: callbacks and fused phrases pick their row by id. <!-- GT1: PR #, confirm -->
- LM10: arithmetic, comparison and bitwise operators become rows. <!-- GT1: PR #, confirm -->
- LMR and LMX: review of the dictionary move and its fixes. <!-- GT1: PR #, confirm -->
