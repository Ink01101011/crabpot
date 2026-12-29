# Changelog

All notable changes to crabpot. `#N` is the pull request.

## 1.1.0

Compile again on upgrade, and install `crabpot-runtime` 1.1.0 where modules are compiled with `--runtime-module
crabpot_runtime`: a module stops at import with the runtime of another version.
Gate results on the release commit: Python 3.12 with mypyc 2.4.1: 2,559 passed, 0 failed, 2 ignored; runtime_cache, lazy_patterns and gy1_generators also pass on Python 3.11 with the split runtime; G6 0 refusals, imports 88 of 88, 0 changes unexplained; G7 0 refusal lines in 169 files; G7b B3 61 of 61, R16 72 of 72, 123 methodology scenarios.

### Fixes

- #106: threads that make the first call into a mypyc-compiled module at the same time no longer fail with "compiled with mypyc without its `.py` beside it". The runtime's table for a module, its helper-name lists, inspection widths, `process.argv`, `navigator.languages` and class prototypes are built first and stored whole; the inspection widths and helper names could go wrong in pure Python too. (runtime_cache)
- #107: compiled with mypyc, a getter answers on a class derived from a generated class in Python; it raised `TypeError`. (getter_subclasses)
- Classes with a setter, and with static fields or accessors, compile with mypyc; mypyc refused them before. A setter is now a function `_js_set_<name>` beside `_js_get_<name>`, joined to a `property` after the class; Python code reads and writes the attribute as before. (getter_subclasses, accessor_pairs)
- A generator compiled with mypyc answers after its end as in Node. A `for...of` that ran to the end, a spread, a second walk, `next()` after `done` and a generator that throws raised `AttributeError: attribute '__mypyc_env__'` instead, and a nested generator beside other nested functions could fail at its first step. (compiled_generators)

### Performance

- Regular expressions are compiled at their first use and not at import, both those of the source and those of the runtime. A literal that the runtime may refuse is still checked when the module loads. (lazy_patterns)

### Tooling and documentation

- `--emit-runtime` drops blank lines too, beside comments and docstrings. (shipped, dr_budget)
- ADLC #28, #29: a benchmark of two compiler tasks with a runner and its reference answers ([docs/adlc/benchmarks](docs/adlc/benchmarks/README.md)), and a guide to using crabpot in a build ([docs/adlc/build-integration.md](docs/adlc/build-integration.md)). (tests/adlc_benchmark)
- The asyncio test of `await` on a promise no longer depends on the speed of the machine. (as2_async_values)

## 1.0.0

This section covers the changes after 0.1.0 development reached #47 (`615f25d`). No stable 0.1.0 was published: npm holds the prerelease `crabpot` `0.1.0-alpha.0` (2026-12-15) and the placeholder `0.0.0-stage`.
Gate results on the release commit: G1 11 of 16; G2 134 as-is, 490 with the rename device; G3 0 as-is, 0 with the rename device; G4 0; G5 equal (15 of 15 eval cases); G6 0 refusals, imports 88 of 88, 0 changes unexplained; G7 0 refusal lines in 169 files; G7b B3 61 of 61, R16 72 of 72, methodology scenarios 23/26/23/26/25, Python pass; dictionary 606 rows, 0 failed; Python 3.11: 2,545 passed, 0 failed; Python 3.12 and 3.15: 2,540 passed, 0 failed. Each entry ends with the tests or script behind it (files
under `tests/` unless a path is given).

### Packaging and runtime

- HP (#56): the runtime is also the `crabpot-runtime` Python package, built offline and reproducibly; package mode checks it at import. The RegExp engine loads only when used. (runtime_package, runtime_split, runtime_watch)
- PY (#59): RegExp case folding and group names use Unicode 17.0 tables, so every supported Python answers as Node does. (dr_unidata, dr_idname)
- PY2 (#61): `toLowerCase` (final sigma included) and `normalize` answer as Node does on older Pythons; the tables are thread-safe. (dr_core_unicode, dr_core_race)
- PY3 (#71): the runtime package requires Python 3.11 or later. (runtime_package)
- Runtime limits (#83, #86): the size limits were raised while this release's jobs merged; RTS set the final ones. (dr_budget)
- RTS (#100): cold runtime code moved into lazily loaded submodules, so a program loads only what it uses. (runtime_split, dr_budget)
- CPU (#98): work on compile time; the emitted code is byte for byte the same (no speed figure is claimed). (cpu_prepass)
- RX (#62): the RegExp engine is thread-safe and still answers as Node does (speed work; no figure is claimed). (dr_regex_end_start, dr_engine)

### Modules and scopes

- MA (#60): `.js` and `.mjs` sources compile in package mode; more ES module forms and block-scoped twins. (modules_esm, scopes_ma2, c14_ma3)
- NK (#64): names are compared as Python reads them (NFKC), so two source names can no longer collide silently. (nk1_nfkc, nk1_py_key)
- NKX (#67): a source name `self` no longer replaces the instance; a class that would shadow a Python builtin is refused. (nkx_names)
- MS (#65): module-level state, `var`, static CommonJS, and imports that load in source order. (ms1_module_state, ms2_commonjs)
- MO (#81): `module` / `exports` / `require` in ES modules, namespace objects, import cycles, `node:` modules and package dependency closures. (mo1_module_forms)
- SC (#82): block scoping, shadowing, catch bindings and nested or defaulted destructuring as V8 does them. (sc1_scoping, scx_scoping)

### The meaning dictionary

- DX (#57): the meaning of each built-in is data (a row) with a proof run on Node; a project can add its own rows. (dictionary, dict_verify)
- GE (#63): a row can be guarded by proven facts, can refuse, and can warn. (dictionary_guards)
- OP (#68): `==`, `!=`, unary `+`, `void`, truthiness, and every compound and logical assignment. (operators, temporaries)
- VR (#70): more vocabulary rows and binary data; a call of `eval` or `new Function` compiles with a warning and throws the error Node throws when code generation is disallowed; `Function('return this')` is the global object. (vr2_console, vr3_binary, vrx_spread)
- TF (#80): more array and string rows; holes and Symbol conversion fixes. (tf1_type_facts)

### Language

- CM (#74): classes whose members are only assigned (`this.x = ...`), static getters, `Symbol(description)`. (cm1_class_members, cmx_review_fixes)
- DT (#76): `Date`: construction, getters, setters, formatting and parsing, in the process time zone. (dt1_dates, dt2_dates, dt3_dispatch, dt3_parse, dtx_review_fixes)
- CF (#77): labels, `switch` fall-through, `for-in` in V8's key order, `for-of` into an existing binding. (cf1_control_flow, cfx_control_flow, cfx2_control_flow)
- EX (#84): updates, assignments and destructuring used as values. (ex1_expr_forms)
- SY (#87): class syntax: static fields and blocks, computed keys, setters, `#private`, generator methods. (sy1_class_syntax, sy2_heritage)
- SY2X (#90): an object returned by a base constructor is never dropped silently; Error heritage text as V8 writes it. (sy2_heritage)
- SY3 (#99): object-literal accessors, members named like Python keywords, undeclared members read through the heritage chain. (sy3_classes)
- FM1 (#66): the specification of the function model. (docs/compiler/function-model.md, a specification; no test)
- FM (#91): functions as values: function expressions, nested declarations, `this`, arity, built-ins as callbacks. (fm2_functions, fm2b_functions, fm3_this, fm4_builtins, fmx_findings)
- PM (#97): the prototype model: `new F`, `F.prototype`, prototype chains, `instanceof`, `new.target`. (pm1_prototype, pm2_constructors, pmx_review)
- RF (#95): property descriptors, symbols, `Proxy` and `Reflect`. (rf2_reflection)

### Numbers, types and performance

- BI (#88): the BigInt value model and `**`. (bi1_bigint)
- TF2 (#94): an integral float stored by a typed function prints as Node prints it; fewer wraps where types are proven. (tf2_flow_facts)
- TF2X (#96): proven receivers call built-ins directly. (tf2_flow_facts)

### Node built-ins

- AS (#93): promises, the microtask order of `await`, and top-level `await`. (as1_promises, as2_async_values)
- NG (#92): `process`, `console` printing as `util.inspect` does, `crypto.randomUUID` and other Node globals. (ng1_globals, ngx_findings)
- NG2 (#85): WHATWG `URL` and `URLSearchParams`. (ng2_url, ng2_wpt)
- BY (#89): `Buffer`, base64, `TextEncoder` and `TextDecoder`. (by1_binary)

### Fixes

- FX1 (#69): eight lowering fixes (`toString` arguments, extra arguments to built-ins, float products and literals). (fx1_followups)
- OPX (#72): `-=` on members, BigInt comparisons and `++`/`--`, the catchable `TypeError` on a failed write. (operators_followups)
- FX2 (#73): built-in aliases, and float results that reach Python callers as integers where Node's value is one. (fx2_builtin_aliases, fx2_numbers)
- FX3 (#75), FX4 (#78): an integral float leaves every exit as an integer; binary `-` follows JS. (fx3_js_sub, fx3_maybe_float, fx4_maybe_float_exits)

### Measurement (not shipped to users)

- CH (#58): the bantamkit comparison checks every function body in order. (scripts/corpus/g6.py)
- CS (#79): differential cases for six corpus packages. (corpus_harness, tests/corpus/cases/)

### After #100

Packages, gate cases and the object model:

- G1A: named imports from CommonJS modules, a class declared inside a function, and calls of a function that has properties of its own (g1a_case_programs).
- G1B: `node:crypto` `createHash`, `AbortSignal.abort`, a function's own `arguments`, holes in array literals, built-in statics and `Array.prototype` methods read as values (g1b_package_rows).
- G1C, G1X: the loud stops a utility library and `events` reached once they compiled: global object reads, symbol keys, `console.<method> = fn`, anonymous function text, bound-function properties (g1c_loud_cases).
- G1CY: silent differences fixed: sloppy writes on frozen or sealed objects, symbol reads through `Symbol.prototype`, a saved console method (g1c_loud_cases).
- G1CX: only an object literal that can reach an untraced reflective write is promoted, so other literals stay plain dicts; classes that extend a constructor function; array holes and own properties (g1cxa_literals, g1cxb_events, g1cxc_lodash, g1cxd, g1cxe).
- G1F, G1RT: review findings in the compiler and runtime, among them a pattern's own `Symbol.split` family, `Object.assign` from a class and symbol object keys (g1f, g1rt_gaps, g1rt2_gaps, g1rt3_gaps, g1rt4_gaps).
- G1IN: writes past the end of `[]`, surrogate halves in `JSON.parse`, `concat`; a class made by another compile unit and called without `new` throws as in Node (g1in, g1in_units).
- G1SZ: repeated runtime code removed to fit the size limits (dr_budget).
- EV: `eval` and `Function` read as values are values; calling one throws the catchable `EvalError` (ev_values).

- EV2: `zod` core compiles; `Function(x)` converts its arguments before the `EvalError`; `File`, the statics of the Error constructors, generator function expressions, `export * as` and a program's own `globalThis` names (ev2_constructs, export_star).
- SZ2: more array methods of a proxied array, `s.match(string)`, and the runtime back under its size limits (dr_budget).
- GF1: a thrown class instance that is no Error no longer crashes, and modules of one `--out-dir` run that import each other share one runtime, so `undefined`, `instanceof` and `catch` agree between them (gf1).
- GF2: a pattern with its own `Symbol.split` family keeps no type claim; a class stored as `toString` throws as in Node (gf2).
- GF3: any thrown value is caught as in Node; a missing `--out-dir` is made when the run shares a runtime (gf3).
- OC1, OC3 (first part): functions in static and instance class fields, assignment in a concise callback, a class's own methods named like array methods, `globalThis.String` as a callback (oc1).
- G1K: a class read out of an `any` value is not called without `new`; refusals that read as "other" have a class (g1in_units, corpus_classify).
- GF4: a closure made inside a callback in a loop keeps its own iteration's binding (gf4).
- OC2: the `Math` constants and more `Math` functions, `toSorted` and the other newer array methods, `toPrecision`, `Object.groupBy`, `Map.groupBy`, the `Set` operations, a `JSON.parse` reviver and `process.nextTick` (oc2).
- OC4: the remaining `Math` functions to the last bit, every one of them as a value, `const { sqrt } = Math`, and the holder as `this` in a `JSON.stringify` replacer (oc2, dictionary_guards).
- OC3, OC5, OC6, OC7: an object's own method keeps the callbacks it is given; static and instance methods of one name; `super.m()` in a static method hands on its `this`; an Error keeps its `cause`; a method read as a value or called on an object of another kind; `this.m` and a function field as callbacks (oc3, oc5, oc6, oc7).
- OC8 to OC10: a member is read before the arguments of its call run; `this.cause` in the methods of an `Error` subclass; `super.m()` in a static method finds a static field or getter (oc3, oc6, oc7).
- EV3: symbols of functions, prototype accessors, generator functions as values (ev3).
- GY3, GY4: `\p{...}` in a regex literal and in its copies (`new RegExp(literal)`, `s.split(literal)`); a key, a member or a function's own binding is no early read of a later one of that name; a module named as a Python keyword; object methods in a concise callback (gy3_regex_properties, gy3_hoisted_reads, gy3_object_methods, package_layout).
- GF5 to GF8: per-iteration bindings after a write in the same statement, a `JSON.parse` reviver that needs its context stops loudly, `JSON.stringify` cycles throw `TypeError`, a nested function keeps its own name, `flat` and the copy methods of a proxied array (gf5, dr_callbacks, scx_scoping, gf8).
- GY1: `yield*` over any iterable; a generator held, passed on or returned as a value; a `yield` inside `try`/`finally`, whose `finally` runs when a loop is left early; `return v` in a generator; a nested `function*` (gy1_generators).
- Licences: the notices of the code adapted from V8 and fdlibm, Node's `inspect.js` and simdutf are in every form the runtime is shipped in (shipped); the linked crates are listed in `docs/release/dependency-licences.md`.

The dictionary move (job LM) and the lowering split:

- LS: `src/lower.rs` split into grouped modules under `src/lower/`, with no logic change (when it was made: 0 of 35,260 output files differed).
- LM0a, LM0b, LM0c: new row forms (return kinds, runtime classes, bound arguments, dotted paths, property reads, operator and name-list rows) (lw_schema, lw_names, lw_reads, lw_operators).
- LM1 to LM10: constants, constructors, static and global calls, property reads, operators, name lists, fast methods, type facts, callbacks and fused phrases are rows (lm_static_rows, lm_ctor_rows, lm_callback_rows, lm_fused_rows, lm_operator_rows, lm_assign_rows, lm_facts, lm7b_facts, lm7c_gaps, lm8b_facts, lm8c_proofs, lw_fast, lw_shadow, lw_values).
- LMF, LMX: review fixes: order of evaluation, temporal dead zones, host rows, an object's own method of a built-in's name, and `dict verify` failing a wrong row (lm_order, lm_dead_zone, lm_receiver_first, lm_host_rows, lm_object_methods, lm_verify_cases, dict_verify_strict).
- P1M: the dictionary rows and the object model are one tree (on the joined tree `dict verify` reported 521 rows, 0 failed; the release figure is 606 rows, 0 failed).

The release branch (the last work before 1.0.0):

- Classes: a constructor parameter property is a field of the class, inherited ones too; a base class sets its fields before its parameters are bound; a setter is written directly behind its getter, so mypy reads the pair.
- Async: an async arrow, a returned async call, `Promise.resolve`, and an async value a member or a `const` is filled with compile to plain `async` Python.
- Loops: `for (const end = f(); test; update)`, a constant in the head, compiles (const_loop_head).
- Calls: `(a ?? b)(...)`, a spread into a host function, and a call of a name that holds no function throws V8's error in V8's words.
- Host rows: a host's exceptions reach a compiled `catch`; `import.meta.url`; a row's plain members are read as Python. A host name the program never imported by name is bound as `_jsh_<name>` in the generated module, so that no name of the program's takes its place. Python code that replaced such a name in a generated module (a test, for example) uses the new one.
- Numbers and keys thousands of digits long, or in digits that are not ASCII, answer as in Node. `repeat`, `padStart`, `padEnd`, `join`, `replaceAll`, `Array(n).fill` and `Array.from` throw Node's RangeError for a length no engine can hold, before memory is taken (data_limits).
- Keys such as `args` or `__cause__` on errors and instances are ordinary properties. Writing `__proto__` on a class, a Proxy or a frozen object stops with a reason (data_limits).
- The command line: a run replaces its files whole, follows no link below the output folder, and keeps a `.crabpot-src.json` it did not write. Two inputs whose outputs differ only in case are refused. `--runtime-module`, `--adapter-module` and a host file's names are checked. Messages, headers and docstrings write control and unusual characters as escapes.
- Compile time grows with the length of a program, no longer with its square. A program that nests deeper than the compiler or CPython reads is refused with its line.
- A conditional on the right of `&&`, an array written behind brackets or a cast, and a value shared by two rows of a loop could give a wrong answer (operand_positions, private_facts, int_loop_writes).
- Speed of the generated code: `matchAll` and sticky patterns, counted loops over text and bytes, whole-number arithmetic and match arrays are written as plain Python where the facts allow it.
- Packages: the compiler is on npm for macOS and Linux, arm64 and x64 (`crabpot` with `@crabpot/cli-<system>-<cpu>`). The launcher starts only the platform package of its own installation. Every binary carries the licence texts of the crates linked into it.

Tooling (not shipped to users):

- TST: no test limits wall-clock time; `scripts/probeall.py` runs probes against Node.
- ORD: whole programs written without regard to the subset are a counted list with Node's answers, red on a silent difference or a lost match (ordinary; scripts/corpus/ordinary.py).
