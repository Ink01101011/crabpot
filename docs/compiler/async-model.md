# The async model (1.0.0 specification)

Status: the specification for crabpot 1.0.0 (job105 unit J105-AS0, 2026-12-22), written before the
build; units AS1 and AS2 have built it since. It is kept as written: what the compiler accepts and
refuses today is *Async functions* in [subset.md](subset.md) (`process.nextTick`, refused in
section 1.3, compiles now). Section 9 says which part each unit built. Base:
crabpot `main` at `5d30506`. Line numbers below are of `src/lower.rs` and
`python/crabpot/runtime.py` at `5d30506`. The scripts named `J105-AS0-scripts/...` are the
unit's evidence. They are kept outside this repository, in bantamkit
`.shiftwork/briefs-job105/J105-AS0-scripts/`:
- `probes/<name>/main.mjs`, with Node's recorded answer `main.node.txt`. There are 96 programs,
  and each one prints an order trace and its values.
- `proto/jsasync.py`, a spec-literal prototype of this model. It is evidence only, not crabpot
  code.
- `proto/check_probes.py`, 35 hand translations of the probes run on the prototype.
- `proto/bench.py` and `proto/bench.mjs`, the cost per form.
- `py_probes/`, the Python-only observations.
- `ledger/`, the AS lines grouped by meaning.

In this document, **MEASURED** means a command was run and the script is named. **ESTIMATE**
means it was not. Every JavaScript order and text quoted here is the recorded output of Node
v26.13.0 for the probe named beside it. None is written from memory, and a recorded answer is
never edited.

Rulings that bind here (RULINGS-P1, 2026-12-22):
- **Q-P6-1 = (B).** A Python caller of an exported async function gets a `JsPromise`. It can be
  awaited from asyncio and has a sync `.result()`. The function's synchronous part runs at the
  call, as in JS. Host rows keep today's sync form, so bantamkit's G6 does not move.
- **Q-P6-5.** Package mode may infer "runs work at once". Host rows never infer it.
- **Q-P6-3.** The runtime total limit is 800,000 bytes. Core stays 455,000, shipped 309,000, and
  each submodule 150,000.

---

## 0. The model, in plain words

In JavaScript an async function hands back a **promise** at once. A promise is a box that will
later hold an answer or an error. The function's body runs until its first `await`, and then it
pauses. The rest of the body, and every `.then` callback, waits in a **job queue**. JavaScript
empties that queue only when the code that is running has finished. Timers (`setTimeout`) wait
in a second, slower queue, and they run only when the job queue is empty. Everything that can
be observed about async code in JavaScript is the ORDER in which these jobs run. That order is
fixed exactly by the language standard and by Node.

crabpot copies this exactly, with no Python asyncio involved:
- A promise is a small runtime object, `JsPromise`.
- crabpot keeps its own job queue and its own timer lists, which follow Node's rules step by
  step.
- An async function's body becomes a Python generator. `await x` becomes `yield x`, and the
  runtime resumes the generator one job after `x` settles.

So the same program prints the same lines in the same order on Node and in Python. The 35 probes
that were translated to the prototype match Node line for line on Python 3.11, 3.12 and 3.15.

A Python program that calls such a function gets the `JsPromise`. It can do one of three things:
- write `await p` inside asyncio;
- call `p.result()` from plain code;
- call `run_loop()` to let pending timers fire.

The JavaScript jobs run only then. The Python caller is the "script" of the program: its own
next lines run before the queued jobs, exactly as a JavaScript script's next lines would.

Nothing changes for a compile that has a host file, which is how bantamkit compiles. There the
J103 rules (erased, kept, boundary, host callback) still emit byte for byte what they emit today.

---

## 1. Scope and ledger

### 1.1 The lines (MEASURED)

The AS lines are counted from the P6 planner's per-line dumps, at two points. The groups come
from `ledger/as-ledger-*.tsv`, made by the one-off grouping in this unit's report.
- **At `d4124e8`** (FM2b, which is main `5d30506` + FM2 + FM2b): `ledger-owned.tsv` owner AS has
  **149 lines**: C11 93, `instanceof Promise` 49, timers 7.
- **At `5d30506`** (`ledger-asis.tsv`, the driver's gate output classified at that SHA), the same
  rules give 158 lines:
  - 12 are lodash `debounce.js` nested-function lines (C08 9, C13 `cancel`/`flush` 2, and 1
    more). FM2 lifts them.
  - FM2 then unmasks 3 timer lines (`setTimeout` x2, `clearTimeout`) and 1 `.apply`, which goes
    to FM3.
  - Every other line is the same at both SHAs.

The AS units start from FM3's SHA, so `d4124e8`'s 149 is their ledger.

| Group (meaning) | Refusal printed today | Lines | Packages | Unit |
|---|---|---|---|---|
| `.then` / `.catch` / `.finally` on a promise value | `promise method .then (await the async call instead)` | 46 | zod 45, p-limit 1 | AS1 |
| `x instanceof Promise` | `instanceof anything but a compiled or Error class: x instanceof Promise` | 49 | zod 49 | AS1 |
| `Promise` itself (`new Promise`, `Promise.resolve`) | `Promise (each async call is awaited where it is made)` | 3 | zod 1, p-limit 1, events 1 | AS1 |
| a binding typed `Promise<T>` | `Promise-typed binding (an async call is awaited where it is made)` | 1 | zod 1 | AS1 |
| an async call that is not awaited (held, returned) | `async call anywhere but as the operand of await` | 4 | zod 2, yaml 2 | AS1 |
| an async member read as a value | `async member read as a value (...)` | 19 | yaml 19 | AS2 |
| a Promise-callable binding read as a value | `Promise-callable binding read as a value (...)` | 13 | zod 8, yaml 5 | AS2 |
| an async arrow function | `async arrow function (declare an async function instead)` | 7 | zod 6, p-limit 1 | AS2 |
| timers and lodash `debounce` | `global setTimeout`, `global clearTimeout`, `global debounced` (x3), `nested function declaration: function debounced()` | 7 | lodash 7 | AS2 |
| **total** | | **149** | | AS1 103, AS2 46 |

A correction to the planner's AS1 table: its `instanceof Promise` row said "zod 48, yaml 1". In
the ledger all 49 lines are zod's.

### 1.2 What changes, and where

- **Package mode is a compile call with no host file (no `--config`).** It is how the corpus
  packages compile (`scripts/corpus/run.py`). It gets this model: every async function, method
  and arrow answers a `JsPromise`. The R1 sentences in the `subset.md` table *Async functions*
  stop being refusals there, and so do UM2's, because every form becomes exact. The probes
  behind this are a30, a41 and a52 (section 3.5).
- **Host-row mode is a compile call with a host file.** It keeps J103's emission exactly: erased,
  kept, boundary, host callback, kept methods and kept exports. bantamkit's five compile commands
  all pass `--config` (`tests/corpus/members/bantamkit.toml`), so G6 sees no change except the
  shipped runtime.
- **G7.** ex-workflow's closure (169 files, the `ex-workflow.sha256` manifest) has no `async`,
  `await`, `Promise` or `setTimeout` token in code. MEASURED by a grep of the 99 ex-workflow
  files at `96f2ac0` and the ex-flow and exsorted files. The one hit is a comment in
  `exsorted/src/constants/index.ts:28`. So G7 cannot move.
- **The mode follows the ruling's own words.** Q-P6-5 says "package mode may infer, host rows
  never". A call that has a host file is a host-row call. No new CLI flag is added, so no
  existing command changes meaning. The tests that compile async code without a host file today
  move, and AS1 updates them with a red proof each: `tests/refusals.rs:72` (a `Promise`-typed
  parameter, refused today) and `tests/cmx_review_fixes.rs`. Every J103 test passes a host file
  and stays as it is.

### 1.3 What stays refused in package mode (each with its reason)

| Form | Sentence | Why it cannot be exact (or why it is not AS's) |
|---|---|---|
| a subclass of `Promise` (`class X extends Promise`), or a write to a promise's own property (`p.constructor = ...`, `Object.defineProperty(p, ...)`, an expando) | `class extending Promise (species is not modelled)`; at run time `crabpot: a property written on a promise is outside the subset` | Species lookups (`then` reads `constructor[Symbol.species]`, a25; `await` checks `constructor`, a54: a changed constructor costs 2 more ticks) are observable. A `JsPromise` with no own properties always answers `%Promise%`, so every read is exact. Only a program that writes one is refused, loudly. |
| a `catch` around an `await` of a promise rejected with `null` | the `throw e` row's loud stop (`subset.md`): catching a thrown `null` | The same rule as a synchronous `throw null`; any other value is caught as in Node (J105-GF3). `.catch(g)` and `.then(_, g)` hand any value to `g` exactly (a40, a12), because no Python `raise` is involved there. |
| a Python coroutine or asyncio future reaching compiled code where JS sees a value (awaited, adopted by a resolve function, `instanceof Promise`) | `crabpot: a Python coroutine (or asyncio future) reached compiled code where JS expects a value: hand it a JsPromise` | JS would see a plain object, not a promise. Python's author meant a promise. Either reading is a silent guess. |
| `process.nextTick` | (NG's `process` rows) | Its order against promise jobs depends on whether the entry is an ES module (t13: in an ES module, promise jobs run first). No corpus line uses it. |
| top-level `await` in a module of an import cycle (J105-ASX step 2) | `top-level await in a module of an import cycle` | Node's evaluation order for a cycle that holds an async module (ECMA-262 16.2.1.5.3's cycle root and async parent list) is not modelled. |
| an awaiting module imported before another import of a compiled module (J105-ASX step 2) | run time: `crabpot: <path> awaits at top level and <module> imports another module after it ...` | Node evaluates the later module while the awaiting one is suspended; a Python import that waits cannot (6.1). |

---

## 2. The loanword `JsPromise`

**Meaning.** A JS promise is `_JsPromise` (public name `JsPromise`, one class) in the lazy runtime
submodule `_async.py`. It is settled through the agent's job queue, in ECMA-262 order. Its proof
is the order traces of the probes.

### 2.1 State and reactions

`__slots__ = ("state", "value", "fulfill", "reject", "handled")`. These are [[PromiseState]]
(pending, fulfilled or rejected), [[PromiseResult]], the two reaction lists, and
[[PromiseIsHandled]]. A promise has no own JS properties and no `__dict__`. A reaction is a
`__slots__` record (capability or none, kind, handler), and a suspended async body has one resume
record (section 3.2). This matches the ECMA-262 operations one for one:
- **FulfillPromise and RejectPromise** set the state and enqueue a PromiseReactionJob per
  reaction, in the order the reactions were added (a01: `a1 b1 c1 a2 b2 c2 a3 b3 c3`).
- **RejectPromise** with `handled` false calls the rejection tracker with "reject" (section 2.8).
- **PerformPromiseThen** on a pending promise appends the reaction. On a settled one it enqueues
  the job at once. On a rejected, unhandled one it first calls the tracker with "handle". It then
  sets `handled`.

### 2.2 The job queue and the agent

- **The agent.** One agent per Python thread (a `threading.local`), as Node has one per isolate
  thread. It holds:
  - the job queue (a `deque` of (function, arguments));
  - the timer lists and the immediate queue (section 4);
  - the pending-rejection list (section 2.8);
  - a `draining` flag.
- **A promise belongs to the agent that made it.** Settling or reacting to it from another
  thread is a loud refusal: `crabpot: a JsPromise used from a thread other than the one that made
  it is outside the subset`.
- **PromiseReactionJob** works as follows:
  - A missing handler passes the value or the reason on to the derived capability.
  - Otherwise the handler is called with one argument and `this` undefined (a50 records
    `args 1`).
  - Its answer resolves the derived promise. A JS throw rejects it.
- **NewPromiseResolveThenableJob** calls the thenable's `then` (got once, when the resolve
  function ran) with two fresh resolving functions. A JS throw rejects. This is the only way a
  thenable is adopted, and it costs exactly the ticks Node shows:

| Probe | Trace (Node v26.13.0) | What it fixes |
|---|---|---|
| a02 `await 7` | `f start / sync end / f after await 7 / t1 / t2 / t3` | `await` of a non-promise: 1 tick |
| a03 `await` a resolved native promise | `... f after await 5 / t1 ...` | 1 tick (no thenable job: PromiseResolve answers the promise itself) |
| a04 `await` a thenable | `f start / sync end / then called function function 1 1 / t1 / f after await 9 / t2` | `then` called in the first job, with two functions of length 1; the resume comes 1 tick after `then` resolves |
| a54 `await` a promise whose `constructor` was replaced | `... t1 / t2 / f after await v / t3` | treated as a thenable: 2 extra ticks (refused here, section 1.3) |
| a05 `return inner()` vs `return await inner()` vs `return 1` | `retValue settled / t1 / retAwait settled / t2 / retPlain settled / t3` | returning a promise from an async function costs 2 more ticks than returning a value |
| a29 an async function returning a thenable | `thenable then / t1 / f T / t2` | |
| a35 a `then` handler returning a promise | `h1 / t1 / t2 / t3 / adopted x / t4` | 2 extra ticks |
| a21 `Promise.resolve(thenable)` | `identity true` (`Promise.resolve(p) === p`); `then` runs in a job after `sync end` | |

**FM3's `_js_await` must agree.** FM owns `_js_await`, the asyncio-side `await` of host-row
kept mode (the FM3 driver note from J105-CMR M2). For a thenable it must call `then` once, in the
turn after the `await` started, with two resolving functions of length 1. It must resume one turn
after `then` resolves, as a04 records. The prototype's `resolve_thenable_job`
(`proto/jsasync.py`) is the reference for both sides. In package mode, `await` is this model's
own driver (section 3), not `_js_await`.

### 2.3 Resolve functions

CreateResolvingFunctions works as follows:
- One shared "already resolved" flag: a second call does nothing (a20: `first wins 1`; a
  rejection after a resolve is ignored; a promise locked in to another one ignores later calls).
- **Resolving a promise with itself** rejects it with
  `TypeError: Chaining cycle detected for promise #<Promise>` (a13). The same text is used for a
  `then` handler that answers its own derived promise.
- **A resolution that is neither an object nor a function** fulfils the promise.
- **Otherwise `Get(resolution, "then")`** is read once (a26: `reads 1`):
  - A getter that throws rejects the promise with what it threw.
  - A `then` that is not callable fulfils the promise with the object itself (a26: `then` is 5).
  - A callable `then` enqueues NewPromiseResolveThenableJob. A thenable that calls `res` twice,
    or throws after calling it, keeps the first answer (a26: `twice a`, `throwsAfter ok`).
- **What counts as a thenable is read through the runtime's `_js_get`.** A plain object (a
  dict) with a `then` key counts, and so does a compiled-class instance with a `then` method or
  field. A `JsPromise` always answers `%Promise.prototype.then%` (no own properties).
- The resolve and reject functions have `length` 1 and `name` `""` (a23, a53). FM's function
  faces read these from the runtime's function objects.

### 2.4 `then`, `catch`, `finally`

- **`p.then(f, g)`** creates a new derived promise and its capability, then runs
  PerformPromiseThen. A handler that is not callable is dropped (a12: `then(5, 6)` passes 3 on;
  `then()` passes 4 on).
- **`p.catch(g)`** is `Invoke(p, "then", undefined, g)`.
- **`p.finally(h)`** is the spec's thenFinally/catchFinally:
  - The handler is called with no arguments (a11: `f5 args 0`).
  - Its answer is passed through `Promise.resolve`, and the original value or reason is
    re-delivered. That costs 2 extra ticks over `then`, as recorded in a11's full trace.
  - A throw in `h`, or a rejected promise it answers, replaces the outcome (a11 f3, f4).
  - A non-callable `h` is `then(h, h)` (a11 f6).
- **Species (SpeciesConstructor).** Without own properties and without subclasses (section 1.3)
  the constructor is always `%Promise%`. A program that could make it anything else is refused
  loudly. So the derived promise is always a plain `JsPromise`.
- **The receiver.** `Promise.prototype.then.call(x, ...)` on a non-promise throws
  `TypeError: Method Promise.prototype.then called on incompatible receiver 1` (or
  `#<Object>`), from a27. FM4's builtin method values route the call. Text formatting is V8's
  NoSideEffectsToString (the same rule `Promise resolver ...` uses, below).
- **`x.then(...)` on a receiver the compiler cannot type** is dispatched at run time:
  - a `JsPromise` takes the method above;
  - any other object calls its own `then` member, which is a user thenable.

  This is the same name-based dispatch rule as the accepted `host-class-method-dispatch` class.
  It applies in package mode only.

### 2.5 The constructor and the statics (Node 26's set; a48)

- **The surface (a48).** Own statics: `all, allSettled, any, length, name, prototype, race,
  reject, resolve, try, withResolvers`. The prototype has `catch, constructor, finally, then`.
  Lengths: `then` 2, `catch` 1, `finally` 1; every static 1 except `withResolvers` 0. The
  prototype's `Symbol.toStringTag` is `"Promise"`. `typeof` a promise is `"object"`, and
  `Object.prototype.toString` gives `[object Promise]` (a14).
- **`new Promise(executor)`** runs the executor at once, with `this` undefined (a53), passing
  (resolve, reject). A throw from the executor rejects the promise, unless it was already
  resolved (a19). The errors are:
  - a non-callable executor throws `TypeError: Promise resolver <v> is not a function` (a57), where
    `<v>` is V8's NoSideEffectsToString: `undefined`, `null`, `5`, `str`, `#<Object>`,
    `[object Array]`, `Symbol(s)`, `10` for `10n`, `true`;
  - `Promise()` without `new` throws
    `TypeError: Promise constructor cannot be invoked without 'new'`.
- **`Promise.resolve(v)`** answers `v` itself when it is a `JsPromise` (a21), and otherwise a new
  promise resolved with `v`. Called with a non-object `this`, it throws
  `TypeError: PromiseResolve called on non-object` (a27).
- **`Promise.reject(r)`** never unwraps its reason (a22).
- **`Promise.all`, `allSettled`, `race` and `any`** iterate the argument with the runtime's
  iteration protocol:
  - Each element goes through `Promise.resolve`, then `Invoke(next, "then", ...)`. The
    already-called guard is kept per element.
  - A non-iterable argument is a rejection, not a throw, with V8's text (a07, a10, a43):
    `number 5 is not iterable (cannot read property Symbol(Symbol.iterator))`,
    `object null is not iterable ...`, `undefined is not iterable ...`, and for `{}`
    `object is not iterable ...`. The runtime already has this text (`_js_not_iterable`,
    `runtime.py:4807`).
  - An iterator whose `next` throws rejects, and `return` is not called (a07).
  - A static called on a non-object `this` throws `TypeError: Promise.all called on non-object`
    (a27).
- **Combinator shapes.**
  - `allSettled` answers `{status, value}` or `{status, reason}` objects, in that key order
    (a09, a42).
  - `all([])` and `allSettled([])` fulfil in the first job (a28: `all([]) []` comes before `t1`).
  - `race` settles with the first member that settles in job order (a08).
  - `any` fulfils with the first fulfilled member. When every member rejects, it rejects with an
    `AggregateError`, as a10 records:
    - message `All promises were rejected`;
    - `errors` is the reasons in order;
    - own property names `stack,message,errors`;
    - `String(e)` is `AggregateError: All promises were rejected`;
    - `any([])` rejects with an empty `errors`.

    `new AggregateError(errs, msg)` is a row of the same class (AS1), as is
    `e instanceof AggregateError` and `instanceof Error`.
- **`Promise.withResolvers()`** answers `{promise, resolve, reject}` in that key order (a23).
- **`Promise.try(f, ...args)`** calls `f` at once with the args. A throw becomes a rejection, and
  an answer is resolved (adopted when it is a promise) (a24).

### 2.6 `instanceof Promise`

`x instanceof Promise` is `isinstance(x, _JsPromise)` (a14):
- false for a thenable;
- true for every async function's answer and every static's answer.

A subclass instance cannot exist (section 1.3). `Object.create(Promise.prototype)` is the
prototype model's (PM/OM0) and is refused until that model answers it. In host-row mode the form
stays refused as today, so G6 cannot move.

### 2.7 The Python face (Q-P6-1 (B))

- **`JsPromise.result()`** works as follows:
  1. It marks the promise handled (as a JS `await` would).
  2. It runs the agent (section 4.4) until the promise settles.
  3. It answers the value, or raises the reason.

  Raising the reason works like this:
  - An Error is raised as the very object, as today's boundary raises it.
  - Any other value is raised as `JsRejected`, a Python exception class of the runtime, with
    `.reason` holding the value.

  If nothing is left that could settle the promise (no job, no ref'd timer, no immediate), it
  raises `JsNeverSettles`: `crabpot: the promise can never settle: no job, ref'd timer or
  immediate is left to run (Node would exit with it pending)`. a37: Node exits with status 0 and
  runs nothing, and t10: an unref'd timer does not keep the loop alive.
- **`await p`** (the `__await__` method), on asyncio or any asyncio-compatible loop:
  1. It marks the promise handled.
  2. It runs every queued job synchronously.
  3. While the promise is pending and a timer is due later, it yields `asyncio.sleep(delay)`, so
     the host loop runs its own work in the meantime. Then it runs the due timers and
     immediates.

  The JS order stays the agent's own. The host's loop only provides the waiting. Being cancelled
  by asyncio cancels the Python awaiter only: JS has no cancellation, so the promise and its jobs
  stay queued for whoever drives next.
- **The call itself runs the synchronous part at once**, and nothing else (a41: `work sync part /
  caller continues / caller still sync / work continuation`). The Python caller's next statements
  are the script's next statements.
- **Re-entrancy.** Calling `.result()`, `await` or `run_loop()` while the agent is running jobs
  (from a Python callback that compiled code called) is a loud refusal:
  `crabpot: JsPromise.result() called while JS jobs run (JS cannot wait inside a job)`.
- **`run_loop()`** (a public function of the runtime) runs the agent until no job, ref'd timer or
  immediate is left. That is the point where Node would exit. A Python caller uses it after
  calls that schedule work and return no promise, such as a `debounce`d function's trailing edge.
- **Python names.** `JsPromise`, `JsRejected`, `JsNeverSettles`, `JsUnhandledRejection` and
  `run_loop` are importable from the runtime module the compile names (`_crabpot_runtime`). The
  core routes them lazily to `_async.py`. These five are the whole public surface (owner
  question Q-AS0-3).
- **Probes: why (B), and not (A) or (C)** (`py_probes/c_coroutine_reorders.py`, output
  `py_probes.out.txt`, Python 3.11.15, 3.12.13 and 3.15.2):
  - (C), a plain `async def`, prints `caller continues, caller still sync, work sync part, ...`.
    The body does not start at the call, which is a silent reordering against a41.
  - (B), on the prototype, prints Node's order with both `await` and `.result()`.
  - (A), a sync function that drains, would print `work continuation` before `caller continues`.
    That is J103-UM5's `public = "boundary"`, and it stays exactly as it is for host rows.

### 2.8 Unhandled rejections and uncaught exceptions

Node's default is `--unhandled-rejections=throw`. The rejection tracker and the checkpoint work
like this:
- **The tracker.** A promise rejected with no handler joins the agent's pending-rejection list
  (operation "reject"). Adding a handler before the list is processed takes it out ("handle").
- **When the list is read.** It is read at the end of each microtask checkpoint, that is, once
  every queued job has run (the job queue is empty after a script part, after each timer callback
  and after each immediate). Each promise still unhandled is reported, in order. a18: a handler
  added in a later job of the same checkpoint is in time. a17: one added in a timer is too late.
  a55: a rejection awaited two ticks later is handled; a56: one awaited after a timer is
  reported.
- **What Node does on a report.** It ends the process with status 1 at that checkpoint (a15:
  `microtask runs` is printed, `timer never runs` is not):
  - For an Error reason, stderr holds V8's source line excerpt, the `Error: boom` line, the stack
    and `Node.js v26.13.0`.
  - For any other reason it is the `UnhandledPromiseRejection: This error originated either by
    throwing inside of an async function without a catch block, or by rejecting a promise which
    was not handled with .catch(). The promise rejected with the reason "<r>".` line, with `code:
    'ERR_UNHANDLED_REJECTION'`. `<r>` is NoSideEffectsToString (a58: `17`, `undefined`, `null`,
    `#<Object>`, `[object Array]`, `Symbol(s)`, `10` for `10n`, and a string as it is).
- **What crabpot does: the drive raises.** The drive in progress (`.result()`, `await`,
  `run_loop()`) raises `JsUnhandledRejection`. Its message is exactly that first line: for an
  Error reason it is `<name>: <message>`, the line Node prints under the excerpt. It has
  `.reason`, `.code` (`'ERR_UNHANDLED_REJECTION'` for a non-Error reason), and `__cause__` the
  reason when it is an exception. Jobs still queued stay queued (where Node would have exited);
  the Python caller decides.
- **What crabpot does: the entry module.** A compiled program's entry (a module run as
  `__main__`, section 4.4) prints that line to stderr and exits with status 1, as Node does.
  V8's source excerpt and stack lines are not reproduced, the same rule as every uncaught throw
  today.
- **A JS throw that escapes a job, a timer or an immediate** is Node's uncaught exception. It
  ends the process with status 1, and the rest of the queue does not run (a34: the second
  microtask does not run; t14: `t2 never`). It leaves the drive as the very error object, with
  the agent's queue as it was.
- **A `process.on('unhandledRejection')` listener** makes Node report through it instead (a51).
  That is NG's `process` row. Until NG has it, `process.on` stays refused.

---

## 3. Async functions and `await` in package mode

### 3.1 The meaning

An `async function`, an async method, an async arrow or an async object method is a function
value (FM's faces: `typeof` `"function"`, `length`, `name`). Calling it answers a new `JsPromise`
and runs the body synchronously up to its first `await` (a06, a31, a41). Its `return v`
resolves that promise (a promise `v` is adopted, a05). A JS throw, before or after an `await`,
rejects it and never throws at the call (a06: `call returned true`, then `rejected with
TypeError: bad 1`).

The async-function faces (a49) are as follows. They are needed only where FM4 asks
(`Object.prototype.toString.call`, `x.constructor`):
- `Object.prototype.toString` gives `[object AsyncFunction]`;
- `constructor.name` is `AsyncFunction`;
- `new af()` throws `TypeError: af is not a constructor`;
- `'prototype' in af` is false.

One class attribute or a marker set at definition marks a function as async. It is set once per
definition, not per call.

### 3.2 The lowering (recommended: generator bodies on crabpot's job loop)

```ts
export async function f(a: number) { log('start'); const v = await g(a); return v + 1; }
```
```python
def _js_ab_f(a):                       # the body: a Python generator
    _js_console_log("start")
    v = (yield g(a))                   # await
    return _js_add(v, 1)

def f(a=_JS_UNDEFINED, *_js_extra):    # the function value: FM's parameter list and faces
    return _js_async(_js_ab_f(a))      # a JsPromise; the body ran up to its first yield
```

**`_js_async(gen)`** does the following:
- It creates the promise and one `_JsResume(gen, resolve, reject)` record, then steps the
  generator. A step is `send(value)`, or `throw(error)` for a rejection.
- **Body ends.** `StopIteration` resolves the promise with the returned value. A JS error, one
  that `_js_catch` would accept, rejects it.
- **Refusals and Python errors pass through.** A `crabpot:` refusal, a `RecursionError` or any
  other Python error is never a rejection. It leaves the step, and the drive, loudly.
- **A yielded value (Await).** It is handled as ECMA-262 27.7.5.3 says, with a fast path that
  makes no unobservable promise:
  - a `JsPromise` that is settled queues the resume job at once, and one that is pending gets a
    reaction (marking it handled);
  - a value that is not a thenable queues the resume job at once (the promise PromiseResolve
    would make cannot be observed);
  - a thenable goes through `Promise.resolve`, so its NewPromiseResolveThenableJob comes first.

  The fast path gives the same 35/35 traces (`proto/run-fast-*.txt`).

Methods lower the same way, with `self` and FM's `_js_this`, and so do arrows and object methods
(nested defs). A body with no `await` is a plain `def` whose answer, or JS throw, settles the
promise; no generator is needed.

**Where `await` may stand.** A `yield` is legal in any expression of the generator's own body,
including a conditional expression (zod `schemas.ts:5018`, `c ? await p(...) : args`). It is not
legal inside a lambda or a comprehension. Where crabpot writes a lambda today (the right side of
`&&`, `||` and `??`, J103's sentence `await inside &&, || or ??`), the lowering hoists the
operand into statements (`if` on the left value, then the awaited right side). That keeps JS's
short-circuit order. In package mode it does not refuse.

**`finally` and the abandoned body (MEASURED, `py_probes/gen_finally_on_gc.py`).** A suspended
generator that is dropped (its awaited promise never settles, so nothing references it) runs its
`finally` blocks when Python collects it. JS never runs them: a37 shows nothing after a pending
`await` ever runs. Every `try ... finally` in a generator body is therefore lowered with a guard:

```python
_js_finN = True
try:
    BODY
except GeneratorExit:
    _js_finN = False
    raise
finally:
    if _js_finN:
        FINALLY
```

On 3.11.15, 3.12.13 and 3.15.2 the plain form ran the JS `finally` at collection, and the guarded
form ran nothing. `catch` is already safe, because `_js_catch` does not take `GeneratorExit`. The
same hazard holds for `function*` bodies, which are SY's lane. This note goes to SY too.

### 3.3 The two options measured, and the recommendation

The options:
- **(i) The job loop above** (generator bodies stepped by crabpot's own queue).
- **(ii) asyncio, as kept mode does.** A promise is an `asyncio.Future`, and one JS job is one
  loop turn.

Correctness:
- **(i) is spec-literal by construction.** It reproduced 35 of 35 Node traces on all three
  Pythons, including thenable adoption, `finally`, `race`, `allSettled`, interleaving, timers in
  lists and immediates (`proto/run-*.txt`, `proto/run-fast-*.txt`).
- **(ii) gets JS order only through J103's machinery.** That is `_js_jobs_first`, `_JsHostLoop`,
  `_js_run_sync`'s worker thread, the "left running" refusals and the residual list in
  `subset.md`. That machinery exists because asyncio's loop is not a JS job queue. Every timer, I/O
  callback or host task that shares the loop has to be held back, and some orders on a host's
  loop are still not Node's (the J103-UX3 limits).

Cost: µs per operation, best of 7. MEASURED by `proto/bench.py` (N=20,000) and `proto/bench.mjs`
(N=200,000) on this shared machine, with the run-to-run spread visible across the three Python
columns. The output is in `proto/bench-*.txt`.

| Form | Node v26.13.0 | (i) prototype, 3.11 / 3.12 / 3.15 | (i) with the await fast path | (ii) asyncio, one `sleep(0)` per await |
|---|---|---|---|---|
| plain sync call (the erased path) | 0.0008 | 0.018 / 0.022 / 0.021 | | |
| async function, no await | 0.068 | 0.68 / 0.83 / 0.85 | | |
| async function, one await (throughput) | 0.266 | 4.7 / 5.6 / 3.5 | 2.8 / 1.7 / 2.4 | 3.6 / 4.5 / 7.3 (gathered); eager tasks 11.5 / 3.2 / 2.7 |
| async awaiting async (two levels) | 0.465 | 13.5 / 15.1 / 8.2 | 10.6 / 8.2 / 7.7 | 4.0 / 3.9 / 3.5 |
| one await, the caller waiting on each (`.result()` / Node `await`) | 0.055 | 2.3 / 2.0 / 2.9 | 1.6 / 1.9 / 2.0 | J103-UM5's wrapper: 123-220 per call (a boundary crossing) |
| `.then` x3 on a resolved promise | 0.302 | 15.8 / 17.3 / 10.1 | | |
| `Promise.all` over 10 values | 1.47 | 74.9 / 64.6 / 74.9 | | |

Reading the table:
- **Per await, (i) costs about what asyncio costs.** Per call as a Python caller sees it,
  (i) is about 60-100x cheaper than J103's boundary path: 0.002 ms against 0.12-0.22 ms. Node is
  about 30-40x faster than (i).
- **The prototype is unoptimized** (closures per element, generic reactions). Its `Promise.all`
  and `.then` rows are the ones AS1 should cut (section 7).

The `async def` flavour (a coroutine stepped with `send`) cost 5.8 / 5.8 / 3.8 µs against the
generator's 4.7 / 5.6 / 3.5. **Recommendation: (i) with generator bodies**, on correctness first
(the order is the spec's, not the order of a loop shared with host work), and then on speed
(equal to or better than asyncio per await, and far better per call). (ii) stays exactly as it
is for host rows.

### 3.4 Python values that meet the model

- **Arguments.** A Python caller may pass plain functions as callbacks. One that answers a
  `JsPromise` (made by `JsPromise`'s own helpers, below) is a promise to compiled code. One that
  answers a coroutine or an asyncio future meets the refusal in section 1.3.
- **Making a promise from Python.** Three classmethods give the static's meaning, as a Python
  caller would hand JS a promise:
  - `JsPromise.resolve(v)`;
  - `JsPromise.reject(r)`;
  - `JsPromise.with_resolvers()`.

  Settling such a promise from Python enqueues its jobs. They run at the next drive.

### 3.5 J103's modes keep their exact emission (G6 must not move)

- **Host-row mode is unchanged.** In a call with a host file, every path through `is_async_callee`
  (11569), `is_kept_callee` (11613), `is_promise_expr` (11893), `combinator` (12012),
  `promise_method` (12097), `for_await` (8663), `async_names` (17766), `export_answers_promise`
  (17864) and their callers takes today's branch. The new branches sit behind one predicate,
  `self.promise_model()`, which is true exactly when the call has no host file.
- **The shipped runtime.** Its only change is the `_JS_SUBMODULES` entry for `_async.py` (and the
  `TYPE_CHECKING` import). The helpers `_js_run_sync`, `_js_await`, `_js_start`, `_js_then`,
  `_js_combine` and `_JsForAwait` are not touched by AS.
- **AS1's row 9** proves it with the G6 byte check (the driver's gate). It also proves it with
  `tests/async_erasure.rs`, `async_mixed.rs`, `j103_um2..5.rs`, `j103_ux*.rs` and
  `b3_promise_handler_loop.rs` passing unchanged.

### 3.6 Q-P6-5: when the compiler infers "runs work at once"

**In package mode, always.** Every async function, method and arrow lowers to the promise model,
and no async function is erased there. Erasing one (running `await e` as `e`) is exact only if
no other JS job can run between the call and the end of its body. The probes show that this
fails in ordinary code:
- a30: two workers interleave `A 0 / B 0 / A 1 / B 1 ...`;
- a41: the caller's lines run between the sync part and the continuation;
- a52: zod's shape, a sync parse that holds a promise.

No compile-time rule can see every other job (the Python caller may hold promises too). So the
inference is the whole model, and the cost is the one measured in section 3.3. In host-row mode
nothing is inferred, as ruled: rows decide, and the J103 sentences stay.

---

## 4. Timers

**Meaning.** Node's timers are `setTimeout`, `setInterval`, `setImmediate`, their `clear*`
functions and `queueMicrotask`. They run on the agent's macrotask side in Node's phase order. A
microtask checkpoint runs after every callback.

### 4.1 Phases and order (each recorded)

- **The loop iteration.**
  - The timers phase runs the due timers, then the check phase runs the immediates. No I/O phase
    exists in package mode.
  - Inside a timer callback, a new `setTimeout(0)` runs after a new `setImmediate` (t02, 20/20
    runs).
  - In the main script, the order of `setTimeout(0)` against `setImmediate` is not fixed by Node
    (it depends on whether 1 ms passed before the loop started). In t01 the timeout ran first in
    40 of 40 runs. crabpot follows the real clock the same way, so both answers are Node's.
    Probes must not depend on it.
- **Microtasks run after each callback** (t07: `t1 / t1 micro / t1 qm / t2 / t2 micro / i1 /
  i1 micro / i2`; t03).
  - Immediates added during the check phase run in the next iteration (t18: `i1 / i2 /
    i1.child`).
  - The job queue runs to empty before any timer (a47: five chained microtasks, then
    `timeout 0`).
- **Timer lists.** As Node's `lib/internal/timers.js` does it, there is one list per duration, in
  the order the timers were created, and a heap of lists keyed by (expiry, list id):
  - A due list runs every due timer in it before the next list. So when the loop is late, a
    timer of a short list can run before an earlier-expiring timer of a longer list (t27, 10/10:
    `A (1 ms, at 0) / B (1 ms, at 9) / C (5 ms, at 0)`).
  - A list whose first timer is not yet due is rescheduled at that timer's expiry with a new id.
  - Equal expiries across two lists are not fixed by Node (t28: 6/10 and 4/10, depending on the
    millisecond each was created in). crabpot takes the heap order (the older list first).
  - Order by due time with equal durations in creation order: t15 (`1 / 0 / 5 / 5b / 10`) and
    t16 (`setTimeout(f, 1)` and `setTimeout(g, 0)` share the 1 ms list).
- **The delay.** It is ToNumber of the argument (a string `'3'` is 3, t08). A value below 1, NaN,
  or above 2^31-1 becomes 1, and Node prints a warning on stderr (t08, t20):
  - `(node:<pid>) TimeoutNegativeWarning: -5 is a negative number.\nTimeout duration was set to
    1.`;
  - `TimeoutNaNWarning: NaN is not a number.`;
  - `TimeoutOverflowWarning: 2147483648 does not fit into a 32-bit signed integer.`.

  These go through NG's `process.emitWarning` exact-stderr row. Node prints
  `(Use \`node --trace-warnings ...\` to show where the warning was created)` once per process.
  `<pid>` is the running process's PID (a host value, Q-P6-4). J105-ASX (merge of NG): the row is
  in the runtime, so a compiled program prints these lines on a later tick, as Node does; a delay
  that would warn in a synchronous call from Python (no later tick, `_js_p_tick_queue`) stays
  NG's loud refusal.
- **`setInterval`** re-arms after its callback from the time it ran (t06: 3 ticks, then cleared).
  `clearInterval(this)` works inside the callback (t17).
- **Callbacks.**
  - A callback gets the extra arguments, with `this` the `Timeout` object (t05, t17).
  - A non-callable callback throws `TypeError` with code `ERR_INVALID_ARG_TYPE` and V8's text
    (t11): `The "callback" argument must be of type function. Received undefined` (`... Received
    null`, `Received type number (5)`, `Received type string ('code')`,
    `Received an instance of Object`). The same applies to `queueMicrotask` and `setImmediate`.
- **`clearTimeout`** of `undefined`, `null`, an unknown number or a string does nothing (t04).
  Clearing a later timer from inside a callback stops it (t04).
- **A JS throw in a callback** is an uncaught exception (section 2.8; t14).

### 4.2 The `Timeout` and `Immediate` objects (t09, t10, t19)

- `typeof` is `"object"`, and the class names are `Timeout` and `Immediate`.
- `hasRef()`, `ref()` and `unref()` answer the object itself. `refresh()` restarts the delay from
  now (t19).
- `Symbol.toPrimitive` gives the timer's integer id (`+t`), and `clearTimeout(id)` with that
  number clears it.
- An `unref`'d timer does not keep the loop alive. `run_loop()` and `.result()` treat it as Node
  does (t10: the process exits, status 0, without running it).

### 4.3 The clock

- **Timers use a monotonic millisecond clock.** It is `time.monotonic_ns() // 1_000_000` relative
  to the agent's start, read when a timer is created and at each loop iteration, as libuv's
  `uv_now` is. A timer never fires before its expiry on that clock.
- **Node fires up to just under 1 ms early against `performance.now()`.** t12: 1-4 of 8 timers
  per run. This is a sub-millisecond difference in elapsed time, not in order. No order rule
  depends on it.
- **`Date.now`** is the wall clock (DT's rows), as in Node.
- **Debounce probes compare order, never times** (t21-t24).

### 4.4 How a Python caller lets timers run

- **Through the three drives of section 2.7.** `.result()` sleeps (`time.sleep`) until the next
  due timer. `await` yields `asyncio.sleep` for that delay. `run_loop()` runs until nothing ref'd
  is left.
- **A compiled program's entry** (a module run as `__main__`; the corpus `program` cases' `main()`
  is called by the driver instead) ends with `run_loop()`, as Node keeps running until the loop
  is empty.
- **A module imported as a library does not drain at import.** Its queued work runs at the next
  drive (owner question Q-AS0-1, for interpreter exit).

### 4.5 lodash `debounce` and p-limit

Both are compiled as their source says, on these timers:
- `debounce`'s nested functions, `this` and `arguments` come from FM and PM;
- p-limit's `queueMicrotask`, `new Promise` and `.then` come from AS1 and AS2.

The recorded traces t21-t25 (trailing, leading, `maxWait`, `cancel`/`flush`, p-limit with
concurrency 2: `start a / start b / end b / start c / end c / start d / end d / end a`) are their
proofs.

---

## 5. The Python boundary (Q-P6-1, ruled (B))

The rule is section 2.7, and these are the options as the planner put them:

| Option | Exact behaviour | Cost | Risk |
|---|---|---|---|
| (A) a sync def that drains the queue until the promise settles | the whole body runs at the call; the caller's next lines run after the continuation (the opposite of a41) | one drain per call | silent reordering of the caller's own effects; kept for host rows (UM5 `public = "boundary"`), where it is ruled |
| **(B) `JsPromise`** (ruled) | sync part at the call; jobs run at `.result()`, `await` or `run_loop()`; a41's order with both faces (`py_probes`) | 1.6-2.9 µs per call with `.result()` (section 3.3) | none known; re-entrant drives are refused loudly |
| (C) a plain `async def` | nothing runs until awaited (`py_probes/c_coroutine_reorders.py`: `caller continues, caller still sync, work sync part`) | asyncio's | silent: the body's effects move after the caller's |

**The corpus harness is part of the boundary (CS1's input, owned by AS1).**
`scripts/corpus/py_driver.py` must treat a `JsPromise` answer as `node_driver.mjs` treats a
`Promise` (`value instanceof Promise` -> `await value`, and `await ns.main()` for programs). That
means `value.result()` for both a call's answer and a program's `main()`. Both drivers must also
check each case's `"async": true` field: a case marked async whose answer is not a promise, or
the reverse, is a harness error. So a silent sync answer cannot pass for an async one. J105-CS1
reports 39 case programs marked `"async": true` that the harness ignores today. They read
`refused` now and would read `mismatch` once p-limit, events or zod compile.

---

## 6. `for await`, async generators and async iterators

All of these are AS2's.

- **`for await (const x of it)`** (GetIterator async):
  - When `it[Symbol.asyncIterator]` exists, the runtime calls `next()` and awaits each result.
  - Otherwise it uses CreateAsyncFromSyncIterator: each value is awaited.
- **Recorded orders.**
  - g01: an array of values and promises gives
    `sync end / t1 / x 1 / t2 / t3 / x 2 / t4 / t5 / x 3 / t6 / t7 / loop done`.
  - g04: a custom async iterator calls `next` once per step, and `return` is not called after
    `done`.
  - g10: elements are awaited in order even when a later one settles first.
- **A sync iterator whose value rejects is closed** (its `return` is called) before the
  rejection reaches the body (g05: `sync return called / caught Error: r2`).
- **An early exit** (`break`, `return` or a throw in the body) awaits the iterator's `return()`
  (g03).
- **Errors** (g08):
  - a value with neither method throws `TypeError: x is not async iterable`, with the operand's
    source text as V8 prints it;
  - `null` throws `Cannot read properties of null (reading 'Symbol(Symbol.asyncIterator)')`;
  - a string iterates its characters.
- **`async function*`** is a `_JsAsyncGenerator` object over a Python generator. The two kinds of
  suspension are told apart by a marker: `yield _JsYield(v)` is a JS `yield`, and a bare `yield x`
  is an `await`.
  - Its `next`, `return` and `throw` answer promises from a request queue, as ECMA-262
    AsyncGeneratorEnqueue / AsyncGeneratorDrainQueue say (g07: three `next()` calls before the
    first resumes settle in order, the third `{value: undefined, done: true}`).
  - `yield v` awaits `v` (g06: `i2-awaited`), and `yield*` delegates and answers the inner
    `return` value (g06).
  - `return()` on a generator that has not started completes it (g09).
  - Its tag is `[object AsyncGenerator]`, and `it[Symbol.asyncIterator]() === it` (g09).
  - g02 fixes the tick-by-tick interleaving against a ticker.
- **`Symbol.asyncIterator`** is the well-known symbol RF maps. For a compiled class or an object
  literal it is the method AS2 looks up.

### 6.1 Top-level `await` (J105-ASX step 2)

In package mode a module that awaits at module level (`await`, `for await`, in any position:
a statement, a declaration's initializer, a condition, a loop body) runs as Node runs an ES
module with top-level await (ECMA-262 16.2.1.5.3, async module evaluation):

- **The lowering.** From the first module-level statement that awaits, the module body is one
  async evaluation: its items, in order, are the body of the generator `_js_tla_body` (every
  module name they bind declared `global`, each `await` a `yield` that records its site in
  `_JS_TLA`), started by `_js_p_tla_start` where they stood, synchronously up to its first
  `await`, as an async function's body. Function declarations stay module `def`s (JS binds them
  before the module runs). Found on the first lowering round (`Assume::tla_from`); a module
  with none is written as before.
- **Run as a program**, `_js_p_main(_js_tla, _JS_TLA)` runs the loop: a rejection of the
  evaluation is reported as an uncaught exception (status 1, r54); a loop that ends with the
  evaluation pending prints Node's `Warning: Detected unsettled top-level await at <path>:<line>`,
  the source line and the caret, and exits with status 13 (r42). The path is the module's
  display path as compiled (Node prints the file's absolute path).
- **Imported by a compiled module**, the import waits: this thread's JS jobs and timers run until
  the reaction that would start the importer runs (Node runs the importer's body in that job),
  the jobs queued after it staying queued; so an importer of an importer waits too, and a program
  whose entry uses no promise itself still runs the loop to its end (`_js_program_loop`). Its
  rejection is raised from the import; never settling, a compiled program exits 13 as above.
- **Imported by Python**, the import waits the same way (`JsPromise.result()`'s drive);
  never settling, the import raises `JsNeverSettles`.
- **Loud, not modelled:**
  - a module of an import cycle (compile time: `top-level await in a module of an import
    cycle`): Node's evaluation order for a cycle with an async module is not modelled;
  - an awaiting module imported (directly or through modules that wait on it) before another
    import of a compiled module (run time: `crabpot: <path> awaits at top level and <module>
    imports another module after it ...`): Node evaluates that later module while the awaiting
    one is suspended, which a Python import that waits cannot do. The queued JS work is dropped
    with the stop.
- **`_js_adopt`** (FM's erased `await` of a thenable) is never emitted in package mode, whose
  `await` adopts a thenable in `_js_p_thenable_job` (resolving functions of `length` 1, `name`
  `""`, as FM's `_JsAdoptFn`). Erased code (a host file's) that meets a package-mode promise runs
  its JS work until it settles (`_js_p_adopt_erased`); a kept function returning one stops loudly.

---

## 7. Performance plan

1. **The erased fast path is unchanged.** Host-row programs (bantamkit) emit the same code and
   import the same runtime names. Package-mode sync code is unchanged: `_async.py` is imported
   only by a module that uses an async or promise form (the lazy submodule rule: pay only where
   used).
2. **AS1's implementation targets, measured as in `proto/bench.py`.** The rows AS1 reports are
   per-form µs on the three Pythons against Node, with the prototype's numbers as the starting
   line:
   - **Await fast path.** Await uses section 3.2's fast path (no promise made for a value or a
     settled `JsPromise`).
   - **No per-step closures.** Resume records and reactions are `__slots__` objects, with no
     closure per step.
   - **No per-element closures in combinators.** They keep per-element state in one list, with no
     closure per element; this is the largest prototype cost, 65-75 µs for 10 elements.
   - **Plain function calls for handlers.** A `then` handler is called directly, not through a
     `_js_loosen` wrapper, when the compiler proved its arity.
3. **Wall-clock rules.** Compare ratios to Node and to the prototype, never absolute times on a
   shared machine. Re-run any ratio that fails, alone, before calling it real (COMMON section 4).
4. **G6/G7 performance.** These are unchanged by construction (section 3.5). The B3 and DR-R16
   rows of COMMON section 7.8 are run once at AS1's final SHA, interleaved with the start SHA.

---

## 8. Runtime placement

- **`python/crabpot/_async.py`** is a new lazy submodule. It holds:
  - the agent, `_JsPromise`/`JsPromise`, the reactions, the resolving functions, the statics,
    `AggregateError`'s helper and the async-function driver (AS1);
  - the timer lists, `Timeout`/`Immediate`, `queueMicrotask` and the async generator and
    iterator machinery (AS2);
  - the public names of section 2.7.
- **Wiring** (COMMON section 5): one `_JS_SUBMODULES` line and the core's `TYPE_CHECKING` import
  in `runtime.py`, one `RUNTIME_SUBMODULES` line in `src/lib.rs`, the G6 `new_files` entry, and
  `tests/runtime_split.rs` passing.
- **Size: ESTIMATE 45-70 KB** for `_async.py`. The prototype's 17,054 bytes (MEASURED, `wc -c`)
  cover the promise core and the timers without texts, combinator variants, async generators or
  docstrings. That is under the 150,000-byte submodule limit. The total at `5d30506` is
  MEASURED at 603,058 bytes without `__init__.py` (`wc -c python/crabpot/*.py`: 603,336 with its
  278 bytes). That plus the estimate stays under the 800,000-byte total of Q-P6-3. The core grows
  by under 1 KB.
- **`tests/dr_budget.rs`.** Its total limit moves to 800,000, as the owner ruled. AS1 makes that
  change in its own commit, unless another P6 unit has made it first.

---

## 9. The unit split

Both units start from FM3's final SHA merged with main, as the driver note says. They merge
after FMX. AS2 continues in AS1's worktree.

### AS1: the promise core and async functions (103 lines: zod 98, p-limit 2, events 1, yaml 2)

| Row | Lifts | Probes it must match (Node-recorded) |
|---|---|---|
| 0 recount at the start SHA | | |
| 1 `_async.py`: the agent, `_JsPromise`, reactions, the job queue, the checkpoint; `promise_model()` in `lower.rs`; the submodule wiring and `dr_budget.rs` 800,000 | | a01, a33 (with AS2's `queueMicrotask`; a test-only enqueue until then) |
| 2 `new Promise`, resolving functions, thenable adoption (agreeing with FM's `_js_await`, section 2.2) | `Promise (...)` 3 | a04, a13, a19, a20, a21, a26, a29, a53, a57 |
| 3 `.then` / `.catch` / `.finally`, the receiver dispatch, the wrong-receiver texts | `promise method` 46 | a11, a12, a27, a35, a36, a50 |
| 4 the statics: `resolve`, `reject`, `all`, `allSettled`, `race`, `any` + `AggregateError`, `withResolvers`, `try` | (inside the `.then` lines) | a07, a08, a09, a10, a22, a23, a24, a28, a42, a43, a48 |
| 5 async functions, methods and object methods answer promises: the generator lowering, the await fast path, the `finally` guard, the `&&`/`\|\|`/`??` hoist, the async-function faces | `async call anywhere but as the operand of await` 4, `Promise-typed binding` 1 | a02, a03, a05, a06, a30, a31, a40, a41, a44, a49, a52, a54 (refused), a55 |
| 6 `instanceof Promise` | 49 | a14, a38 |
| 7 the boundary: `JsPromise.result()`, `__await__`, `run_loop()`, the Python names; `py_driver.py` and `node_driver.mjs` per section 5 | | `py_probes` (both faces, inside a running asyncio loop and with none); CS1's async cases |
| 8 unhandled rejections and uncaught job exceptions | | a15, a16, a17, a18, a34, a51 (refused until NG), a55, a56, a58 |
| 9 perf (section 7) and the G6 byte check | | |

File ownership:
- **`python/crabpot/_async.py`**, except its timers and async-generator sections.
- **`runtime.py`:** the `_JS_SUBMODULES` line and the `TYPE_CHECKING` import only.
- **`src/lib.rs`:** the `RUNTIME_SUBMODULES` line.
- **`tests/dr_budget.rs`:** the total.
- **`src/lower.rs`:**
  - `is_async_callee`, `is_kept_callee`, `is_promise_expr`, `promise_method`, `combinator`,
    `handler`, `async_callback`, `concurrent_await`, `promise_init`, `block_holds_promise`,
    `async_names`, `async_members`, `export_answers_promise`, `promise_params`, `sync_wrapper`;
  - the `instanceof Promise` arm;
  - the new async-body lowering and `promise_model()`.
- **`scripts/corpus/py_driver.py`** and **`scripts/corpus/node_driver.mjs`**: the promise answer
  and the `"async"` check.
- **`docs/compiler/subset.md`**: the package-mode rows of *Async functions*.
- **Not AS1's:** FM owns `_js_await`. AS1 does not edit it, and only reads FM3's report.

### AS2: async values, timers, `for await` (46 lines: yaml 24, zod 14, lodash 7, p-limit 1)

| Row | Lifts | Probes |
|---|---|---|
| 0 recount after AS1 | | |
| 1 async arrows (FM's function-value faces answering promises) | `async arrow function` 7 | a32, a45 |
| 2 async members and Promise-callable bindings as values | `async member read as a value` 19, `Promise-callable binding read as a value` 13 | a45, a46 |
| 3 timers, `setImmediate`, `queueMicrotask`, `Timeout`/`Immediate`, the delay warnings through NG's row | `global setTimeout` 2, `global clearTimeout` 1 | a33, a47, t01-t20, t26-t28 |
| 4 lodash `debounce` on the timers (with FM's nested functions and `arguments`) | `global debounced` 3, `nested function declaration: function debounced()` 1 | t21-t24 |
| 5 `for await` over everything, async generators, `Symbol.asyncIterator`; module-level `await` (no ledger line; J105-ASX step 2: section 6.1) | | g01-g10 |
| 6 perf, the G6 byte check, the leftover table for zod, yaml, lodash and p-limit (one owner per line) | | t25 (p-limit) |

File ownership:
- **`_async.py`:** the timers and async-generator sections.
- **`src/lower.rs`:** `allow_async_read`, `mark_names`, `check_inline_async`,
  `allow_promise_args`, `held_read`, `for_await` (its package-mode branch), and the timer and
  `queueMicrotask` arms of `global_read` only.

### Both units

- **Red proofs.** Each row has one: the probe's Node trace as a generic fixture, failing at the
  start SHA and passing at the head, on 3.11.15, 3.12.13 and 3.15.2.
- **Probes.** The fixtures copy the probes named above, and a recorded answer is never edited.
- **The verdict table.** A SILENT row blocks the unit.

---

## 10. Owner questions (each with a recommended default)

1. **Q-AS0-1. JS work still queued when the Python interpreter exits.** This is a library that
   was imported, not a compiled program entry: the entry runs the loop as Node does, section
   4.4.
   - Options:
     - (i) run it at exit, as Node would before exiting;
     - (ii) do not run it, and print one line on stderr:
       `crabpot: N JS jobs and M timers were left unrun at exit (call run_loop() to run them as
       Node would)`;
     - (iii) do nothing.
   - **Recommend (ii).**
     - (i) can block a Python program's exit for up to 2^31 ms on a timer it never asked for.
     - (iii) is silent.
     - (ii) is loud and leaves the choice to the caller.
2. **Q-AS0-2. A promise rejected with a value that is not an Error, as a Python caller's
   `.result()` sees it.** This is the `JsRejected(reason)` class of section 2.7. Its name, and
   whether an Error reason is raised as itself (recommended: yes, as J103-UM5's wrappers raise
   "the very object"), are the owner's to confirm. **Recommend as written.**
3. **Q-AS0-3. The public Python surface.** It is `JsPromise` (with `result()`, `__await__`, and
   the classmethods `resolve`, `reject`, `with_resolvers`), `JsRejected`, `JsNeverSettles`,
   `JsUnhandledRejection` and `run_loop`, importable from the compile's runtime module. No
   `then` is offered to Python: a Python caller awaits or calls `.result()`. **Recommend as
   written.** It is the smallest surface that lets a Python caller do everything a JS script can
   do with a promise.

No other choice in this spec is open: Q-P6-1, Q-P6-3 and Q-P6-5 are ruled, and every JS
behaviour is fixed by a recorded probe.
