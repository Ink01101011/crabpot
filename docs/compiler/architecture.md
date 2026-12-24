# Architecture

CrabPot is a **single Rust crate** with a library and CLI at repository root. A workspace is unnecessary until there are independently versioned crates.

| Component | Responsibility |
|---|---|
| `src/main.rs`, `src/cli.rs` | executable, arguments, input/output, exit status |
| `src/lib.rs` | parse, compile and coordinate modules |
| `src/lower.rs`, `src/types.rs` | AST lowering and conservative type facts |
| `src/lower/*.rs` | the lowering groups (J105-LS); for history before the split, use `git log 364aca03^ -- src/lower.rs` |
| `src/dictionary.rs`, `dictionary/` | the meaning dictionary: what a builtin JS phrase means and which runtime helper says it, as embedded TOML rows (`docs/compiler/dictionary.md`) |
| `src/lower/rows.rs` | the selection step (J105-GE1): at each dictionary site of the lowering (a method, `Ns.name` or global call or statement, `new` of a global, a global or `Ns.name` read as a value) it gathers what the site proves and asks `Dictionary::select` for the most specific row whose guard holds, then writes the row, refuses the site (`status = "refuse"`) or hands it back to the lowering's own code for the unguarded row (`dictionary.md` 5.4d) |
| `src/pyfmt.rs` | emitted Python formatting |
| `src/host.rs`, `src/adapters.rs` | optional generic host contract |
| `python/crabpot/runtime.py`, `python/crabpot/_regex.py` | standard-library Python helpers embedded by default: the core and its lazily imported submodules (below) |
| `python/pyproject.toml`, `python/crabpot_build.py` | the same helpers as the `crabpot-runtime` package (import `crabpot_runtime`); `--runtime-module crabpot_runtime` makes each generated module check at import that the installed version and `RUNTIME_SHA256` are the compiler's (`docs/release/runtime-package.md`) |
| `tests/` | refusal, semantics, generic adapter and distribution tests |
| `packages/`, `scripts/` | distribution assembly and validation, not compiler dependencies |

The parser is OXC. Only the documented subset is lowered; unsupported syntax is a diagnostic, never a speculative translation. Node is the semantic oracle for the fixtures. No consuming application is needed to build the compiler or run its tests.

The source tree is the development package for 1.0.0. Cargo publication is intentionally disabled; npm/native artifact distribution remains gated.

## The runtime's submodules (J105-HP3, owner ruling Q1)

The runtime is a **core** (`python/crabpot/runtime.py`, `crabpot::RUNTIME`) plus **submodules** the core imports
the first time one of their names is needed (`python/crabpot/_regex.py` first: the JavaScript RegExp engine; `_unidata`, J105-PYX: its Unicode 17.0 tables, which `_regex`
loads when the first non-ASCII fold or group name needs one, so an ASCII-only regex never loads them, and since J105-PY2
the core's for `toLowerCase()` and `normalize()`, loaded on a Python whose Unicode is not 17.0 and for a U+03A3; `_binary`
(J105-VR3), `_date` (J105-DT1), `_url` (J105-NG2) and `_async` (J105-AS1) below; `_class` (J105-SY2): `super.x` and
run-time heritage of a class that extends a compiled class; `_object` (J105-RF1: descriptors, symbol keys, Reflect) and
`_proxy` (J105-RF2: Proxy, docs/compiler/object-model.md 7.1); `_node` comes with the job that adds its code; and the
six of J105-RTS below: `_hostloop`, `_console`, `_scope`, `_pattern`, `_rare`, `_numeric`); and the two of J105-OC2: `_math` (`Math.sqrt`, `cbrt`, `hypot`, `imul`, `exp`, the
logarithms, trigonometry and hyperbolic functions, as V8 computes them, and each as a value (`_js_mt_value`); its arm64 and x64 builds differ in some last bits, and `_math` answers as
the Node of the machine it runs on) and `_modern` (`toSorted`, `toReversed`, `toSpliced`, `with`, `findLast`, `findLastIndex`,
`reduceRight`, `groupBy`, the Set operations, `toPrecision`, the reviver of `JSON.parse`). A program that never needs a
submodule never loads it. Limits (`tests/dr_budget.rs`: `runtime_size`, `shipped_size`, `submodule_sizes`, `total_size`,
`shipped_total_size`; `scripts/corpus/gate.py` `LIMITS`): core 455,000 B source / 309,000 B shipped, each submodule
150,000 B source, all files together 1,500,000 B source and 1,000,000 B shipped (owner ruling 2026-12-22 "total runtime
size"; the source total was 800,000 by Q-P6-3). `--emit-runtime` writes every file in its shipped form (`crabpot::shipped`:
comments and docstrings stay in the source).

**The J105-RTS split (owner ruling 2026-12-22 "core limit").** The P6 jobs grew the core to 559,029 B (357,432 shipped)
under a temporary 560,000 / 380,000. J105-RTS moved code that bantamkit's and ex-workflow's generated modules never reach
(the B3 closure, DR-R16, G7 meth and G6's 80 modules: the names they import, closed over the core's call graph, plus
the names bantamkit's hand-written modules import) out of the core, unchanged, into six new submodules:

| submodule | holds | source | shipped |
|---|---|---:|---:|
| `_hostloop` | the erased async model and the host's loops: `_js_run_sync`, the 3.11 eager task factory, `_JsHostLoop`, `await` / `.then` / `Promise.all` / `for await` outside package mode | 49,495 | 31,100 |
| `_console` | `console.log` and its siblings, colors on a TTY, `console.dir`, the program's exit status | 9,067 | 6,110 |
| `_scope` | the TDZ marks of `let` / `const`, ESM scope errors, the `new Error(...)` makers but `ReferenceError`'s, private members (`#x`), sloppy-mode writes | 11,849 | 7,642 |
| `_pattern` | the guards and walks of destructuring patterns (nested, open, empty, rest) | 10,736 | 7,255 |
| `_rare` | `.shift`, `.unshift`, `.concat`, `.fill`, `.trimStart` / `.trimEnd`, `.toExponential`, `.clear`, `apply` / `bind`, `arguments`, `typeof` of a member read, `instanceof` a builtin, `atob` / `btoa` | 28,548 | 19,067 |
| `_numeric` | `==` / `!=`, unary `+`, `**`, the bitwise and shift operators, `Math.fround` | 13,304 | 9,532 |

The core is now 450,564 B source / 291,664 B shipped; all files 1,320,332 B source / 968,780 B shipped. No core function
calls a moved name, so no guard was added and no hot path changed: a generated module that imports a moved name gets the
submodule's own function through the core's `__getattr__`. A name the other submodules import from the core stayed in
the core (`_js_then_of`, `_JsBigIntPrototype`, `_JsBigIntFunction`, `_js_bigint_as_int_n`, ...), so loading `_async`,
`_object` or `_proxy` loads nothing new; only `_node` imports `_console` (its `console` object), which is why `_console`
comes before `_node` in the index (inlined, the bodies run in index order). Each index entry's prefixes name only names
of its own file (exact names where a shorter prefix would also match a core name). What raises `_JsReferenceError` stays in the core
(`_js_tdz`, `_js_tdz_put`, `_js_cycle_get`, `_js_cycle_getattr`, `_JsPendingModule`, `_js_not_defined`,
`_js_make_reference_error`): it is a `NameError` whose `name` is `"ReferenceError"`, and from 3.14 an uncaught one's
last line gains "Did you mean: '_JsReferenceError'?" when the raising frame's module has fewer than 750 names (the
core has more; `names.txt` pins each raise site in a submodule as a `nameerror` line: only `_node`'s, which predates
the split).

**What holds the layout.**
- `tests/runtime_split.rs` `every_runtime_file_reads_only_names_it_has` runs `tests/fixtures/runtime_split/names.py`, a
  free-name check over every runtime file (symtable): a submodule reads only builtins, its own names and what its import
  from the core names, never `globals()` (its own namespace: `_js_helper(name)` reads the core's); the code a submodule
  runs at import reads no name of a later submodule; the core's reads no submodule name. The core functions that read a
  submodule's name without `_js_submodule(...)` (they hold a value only that submodule makes) and the submodule imports
  that load another submodule are pinned in `names.txt`, so a new one is a decision. `the_free_name_check_reports_a_missing_import`
  is its red proof (a dropped import, a `globals()` read, an import-time read of a later submodule).
- `fixtures_answer_alike_in_both_layouts` runs every probe fixture of 24 fixture directories in the shipped split
  layout and in `runtime_single()` and requires the same answer (or the same error).
- `CRABPOT_TEST_LAYOUT=split cargo test` runs the whole suite's `tests/b3_support` and `tests/dr_support` programs in the
  shipped split layout (stripped files, as `--emit-runtime` writes them) instead of `runtime_single()`; two white-box
  tests that replace an engine global through `rt` run inlined only (`rt_single`).
- The gate scripts take the list of runtime files from the compiler under test (`member_lib.runtime_submodule_files`,
  `adlc-b3-closure.py` `runtime_files`, `dr-r16/run.sh`), so a new submodule needs only its file and its two index lines.

**How a name in a submodule is reached.** Generated modules do not change: they import every runtime name from
the core, as before (`from ._ts2py_runtime import (_js_regexp_new, ...)`).
- The core keeps no stub. Its module `__getattr__` (PEP 562, bound as `globals()["__getattr__"]` because a
  compiled `def __getattr__` crashes mypyc 2.4.1's module) maps a missing name to its submodule by the name's
  prefix (`_JS_SUBMODULES`, the index), imports the submodule and copies the submodule's `__all__` into the
  core's globals.
- So a generated module that imports `_js_regexp_new` receives the submodule's own function: no wrapper sits on
  any call. The core's own helpers that dispatch to the engine (`_js_m_replace`, `_js_get`, ...) read the same
  globals; they reach the engine only with a `_JsRegExp` in hand (only the submodule makes one), and the two
  that make one from a string (`.search`, `.matchAll`) call `_js_submodule("_regex")` first.
- A submodule imports what it reads from the core with one `from <core> import (...)` statement. It lists every
  name it defines in `__all__`.
- A module that needs no submodule name imports the core only.

**The modes.**
- Embedded (`--runtime-module ._x` with `--emit-runtime <dir>/_x.py`): `--emit-runtime` writes the core to the
  path and each submodule beside it (`<dir>/_regex.py`, its import line rewritten to `from ._x import (`). The
  core looks for `<its package>._regex`; with no package (a top-level `_x.py`) for a top-level `_regex`. A
  top-level core is written with `--emit-runtime <dir>/x.py --runtime-module x`: an absolute `--runtime-module` is
  the name each submodule imports the core by (`from x import (`). A top-level core written without it is refused
  by name at its first regex use (`crabpot: the top-level runtime x cannot load _regex.py beside it ...`;
  `tests/runtime_split.rs`, J105-HPX). A host that copies the runtime must copy every file `--emit-runtime` writes.
- Package (`--runtime-module crabpot_runtime`): the wheel holds `crabpot_runtime/__init__.py` (the core),
  `crabpot_runtime/_regex.py`, `crabpot_runtime/_unidata.py` (`from . import (`) and `py.typed`. `RUNTIME_SHA256` is the sha256 of the core's
  source followed by each submodule's source, in index order (`crabpot::runtime_sha256`).
- Inlined (no `--runtime-module`, except for the modules of an `--out-dir` run that import each other, for which
  crabpot writes one shared `_crabpot_runtime.py` and its submodules into the output directory, J105-GF1): the
  runtime is pasted into the module as one text, `crabpot::runtime_single()`:
  the core, then each submodule's body (its import line and `__all__` left out), then a line that marks it
  loaded. Tests that write the runtime as one file use the same text.
- mypyc (the core and its submodules compiled in one group, as bantamkit's build compiles every file of
  `_generated/`): the core names the submodules to mypy only, `if TYPE_CHECKING: from ._regex import *` (and `._unidata`), so the
  types are exact, the core's calls into the engine are native calls, and nothing is imported at run time until
  first use. A submodule must therefore sit in the same package as the core under the fixed name, and be
  compiled with it.

**Measured** (J105-HP3, CPython 3.12.13, against 9c36d0e; scripts and outputs in the bantamkit checkout's
`.shiftwork/briefs-job105/J105-HP3-scripts/`). Sizes: core 334,763 B source / 214,875 B shipped (was 452,515 /
307,082), `_regex` 123,706 / 97,240. Import, best of 7 in fresh interpreters: the core alone 7.78 ms (was 7.98), a
module without a regex 7.58 ms (8.45), a module with one 8.62 ms (8.17: the engine's file is a second import).
Per call, interpreted, the same code as before: `_js_regexp_match` 154 ns (161), `_js_m_test` 261 ns (264),
`_js_m_replace` of a regex 708 ns (715). bantamkit in process, embedded, best of 7 rounds: repomap 441.4 ms (442.1)
interpreted and 255.5 ms (255.2) compiled with mypyc, dream 13.12 ms (13.12) compiled; answers equal.

**Adding a submodule** takes its file (head: the import line and `__all__`) and an index entry: the
`_JS_SUBMODULES` line of the core (name and name prefixes) and the `RUNTIME_SUBMODULES` line of `src/lib.rs`.
`tests/runtime_split.rs` checks that the two agree, that `__all__` is exactly the file's names, that every name
routes to its own submodule, and, with a made-up `_probe` submodule, that nothing else is needed.

### `_binary`: binary data (J105-VR3, C12a core)

**What it holds.** `python/crabpot/_binary.py`, prefixes `_js_bin_`, `_JsBin`, `_JS_BIN_` (one `_JS_SUBMODULES`
line, one `RUNTIME_SUBMODULES` line, `if TYPE_CHECKING: from ._binary import *` in the core, and `_binary.py` in
G6's `new_files`, as `_unidata.py` is). Its values are four classes and one object:

| JS | class | storage |
|---|---|---|
| `ArrayBuffer` | `_JsBinArrayBuffer` | a `bytearray` of fixed length (never resized) |
| `Uint8Array`, `Uint32Array` | `_JsBinUint8Array`, `_JsBinUint32Array` | the buffer, a byte offset, an element count; elements read and written through a `memoryview` of the buffer's bytes (`cast("I")` for 32 bits: native byte order, as V8's typed arrays use) |
| `DataView` (minimal) | `_JsBinDataView` | the buffer, a byte offset, a byte length; `get`/`set` `Int8`, `Uint8`, `Int16`, `Uint16`, `Int32`, `Uint32` with the little-endian argument (`int.from_bytes` / `int.to_bytes`, in the spec's order: offset, value, endianness, bounds); the float and BigInt accessors are refused |
| `crypto` | `_JS_BIN_CRYPTO` (`_JsBinCrypto`) | one object; `getRandomValues` fills from `os.urandom`; its errors are `_JsBinQuotaExceededError` and `_JsBinTypeMismatchError` |

Every write to an element converts the value as JS does: ToNumber (after ToPrimitive), then ToUint8 or ToUint32
(NaN and the infinities are 0, a fraction truncates toward zero, the rest modulo 2^8 or 2^32), so `u8[0] = 256`
stores 0, `-1` stores 255, `1.7` stores 1. A read past the end is `undefined`, a write past it is dropped (after
the value was converted, as V8 does). Two views over one buffer see each other's writes (`subarray`,
`new Uint8Array(buffer, offset)`); `slice` copies.

**How the core reaches it.** The core holds two empty base classes, `_JsViewBase` (all five) and `_JsTypedBase`
(the typed arrays), and asks the value; the code lives in `_binary.py`. A program that never makes one never
loads the file: every value is made by a dictionary row whose helper is the submodule's (`new Uint8Array` is
`global.Uint8Array.new`, `_js_bin_uint8array_new`), and `globalThis.crypto` loads it through `_js_module_getattr`.

| JS site (any receiver: every row of these values returns `"any"`) | lowered to | the core's branch |
|---|---|---|
| `a[i]`, `a.length`, `a.byteLength`, `.byteOffset`, `.buffer`, `.BYTES_PER_ELEMENT` | `_js_get`, `_js_len` | `_JsViewBase._js_read` |
| `a[i] = v` | `_js_put` | `_js_write`; any key that is not an index is refused |
| `a[i] += v`, `-=`, `*=`, `a[i]++` (an element of a local) | the lowering's read-modify-write through `_js_get` / `_js_put` | `_js_read` then `_js_write` (the probe set matched Node); `|=` and the other compound operators are refused by the lowering (job OP's ground) |
| `for (const x of a)` | Python `for x in a` | `__iter__` of the typed arrays (each element read when reached); an ArrayBuffer or DataView refuses |
| `[...a]`, `f(...a)`, `Array.from(a)`, `new Set(a)`, `const [x] = a` | `_js_spread_list`, `_js_spread_args`, `_js_array_from`, `_js_iterable`, `_js_destructure` | `_JsTypedBase` is one of `_JS_ITER_TYPES` |
| `JSON.stringify(a)` | `_js_json` | `_js_json_text` (`{"0":1,"1":2}`; `{}` for a buffer or view); with a replacer or space, refused |
| `Object.keys(a)`, `.values`, `.entries` | `_js_own_property_names` | `_js_keys` (`"0"`, `"1"`, ...; none for a buffer or view) |
| `String(a)`, `` `${a}` ``, `a + ''`, `a.toString()` | `_js_str`, `_js_to_primitive`, `_js_m_toString` | `_js_text` (`1,2`, `[object ArrayBuffer]`, `[object DataView]`, `[object Crypto]`) |
| `a.slice`, `.subarray`, `.set`, `.fill` | `_js_m_slice`, `_js_m_subarray`, `_js_m_set`, `_js_m_fill` (rows `method.*`) | `_js_slice`, `_js_subarray`, `_js_set_from`, `_js_fill`; the base refuses the ones a value lacks |
| `dv.getInt8(i)` and the other DataView methods, `globalThis.crypto.getRandomValues(v)` (no row: not builtin method names) | `_js_call_member` | `_js_method`; reading one as a value (`const g = dv.getInt8`) is refused, as V8 would throw on the detached call |
| `typeof a`, `a === b`, truthiness, `Array.isArray(a)` | `_js_typeof`, `_js_strict_eq`, `_js_truthy`, `isinstance(a, list)` | none needed: `object`, identity, `true`, `false` |

**No list fast path reaches a typed array.** The lowering takes a fast path only on a proven fact, and every row
that makes or answers one of these values declares `returns = "any"`, so the value has no fact: not `list`, not
`str`, not `map`. The fast paths that assume a `list` (the ones found in `src/lower.rs` and in compiled probes) and why each is not
taken:
- `.length` as `len(x)`, `x[i]` as `x[i]`, `x[i] = v` as an item write, `for` over `range(len(x))`: need `list`;
- the callback methods (`.map`, `.filter`, `.forEach`, `.some`, `.every`, `.find`, `.reduce`, ...) written as
  comprehensions over `_js_array(name, x)`: `_js_array` refuses anything but a list at run time, so
  `u8.map(...)` (which Node answers with a Uint8Array, not an array) stops loudly;
- `[...x]` as `[*x]` and `Array.from(x)` as `list(x)`: need `list` (or `map`, below);
- `.slice`, `.indexOf`, `.includes`, `.join`, `.concat`, `.push` and the string methods' `str` paths: need `list`
  or `str`; the general helpers they fall back to refuse a typed array unless they have its branch (`.slice` only).
One fact can still be met: `fill_fact` (`src/lower.rs`) reads `x.set(k, v)` with two arguments as proof that `x`
is a Map, as it was while only a Map had `.set`. The Map paths it enables either test `type(x) is _JsMap` at run
time (`.get`, `.has`, `.size`: a typed array stops loudly there) or iterate (`[*x]`), which a typed array answers
as JS does; the probe set of J105-VR3 runs each after `u8.set(src, offset)` against Node. One of them differs, and
not because of the typed array: `for (const [k, v] of u)` destructures each number, which Node refuses (`is not
iterable`) and the subset answers `undefined`, exactly as it does for a plain array of numbers (a pre-existing
difference of destructuring, recorded in the J105-VR3 report). Changing `fill_fact` is the lowering's lane, not this
one.

**Refused, by name.** `Buffer.allocUnsafe` (and every other `Buffer` constructor; full `Buffer` is after 0.2.0),
the other typed arrays (`Int8Array`, `Float64Array`, `BigInt64Array`, ...), `SharedArrayBuffer`, resizable
buffers (`new ArrayBuffer(n, options)`, by arity), `u8.map` and every other typed-array method without a branch,
a property that is not an index on a typed array (read or write), `instanceof Uint8Array` (job FM's ground), a
typed array to `console.log` or `structuredClone`, and allocations past 2^28 bytes (Node allocates more; the
subset stops loudly rather than exhaust the host).


### `_async`: the promise model of package mode (J105-AS1, C11)

**What it holds.** `python/crabpot/_async.py`, prefixes `_js_p_`, `_JS_P_`, `_JsPromise`, `_JsAsync`, `_JsAggregateError`,
`_js_async` and the five public names `JsPromise`, `JsRejected`, `JsNeverSettles`, `JsUnhandledRejection`, `run_loop`
(one `_JS_SUBMODULES` line, one `RUNTIME_SUBMODULES` line, `if TYPE_CHECKING: from ._async import *` in the core, and
`_async.py` in G6's `new_files` and the other runtime-file lists). Its stdlib imports (`atexit`, `collections`,
`threading`) follow its `__all__`, so the inlined runtime holds them too. The design is
[async-model.md](async-model.md): a thread's own agent (a job deque, the rejections the tracker holds), `_JsPromise`
with its reactions, the statics and combinators, `_js_async` / `_js_p_step` (an async body is a generator), the
checkpoint, `run_loop`, a program entry's `_js_p_main` and the exit note. A module compiled with a host file never names
it; a package-mode module loads it at the first promise form it runs. The core keeps two hooks: `_JsThrownValue` (a
thrown value that is no Error, which `_js_catch` unwraps) and the `_js_face` lookup of
`_js_function_face` (the resolving functions' `name` and `length`).

### `_date`: the Date value (J105-DT1, C12c `Date`)

**What it holds.** `python/crabpot/_date.py`, prefixes `_js_dt_`, `_JsDate`, `_JS_DT_` (one `_JS_SUBMODULES` line, one
`RUNTIME_SUBMODULES` line, `if TYPE_CHECKING: from ._date import *` in the core, and `_date.py` in G6's `new_files` and
the other runtime-file lists, as `_binary.py` is). Its value is one class:

| JS | class | storage |
|---|---|---|
| a `Date` | `_JsDate` (a subclass of the core's `_JsTimeBase`, itself a `_JsViewBase`) | one slot, the time value: an `int` of milliseconds since the epoch in TimeClip's range (`abs(t) <= 8.64e15`), or the float NaN for an invalid Date. Nothing else: the local fields are computed when read |

**Construct** (`global.Date.new` and, for no argument, `global.Date.new.now`: one helper `_js_dt_new`): no argument is the clock (`_js_now`); one argument is a Date's own time
value, else ToPrimitive (default hint), then a string is parsed (the core's ISO reader, `_JS_DATE_ISO`, with a local
date-time read through the local zone; J105-DT3: a fixed list of V8's legacy shapes is answered by `_js_dt_parse_legacy` in `_date`, a string with no digit is NaN, any other string is refused) and anything else is
ToNumber; two to seven are fields in local time (`MakeDay` / `MakeTime`, a year 0..99 is 1900 + year, a month past 11
or below 0 runs into the next or previous year, a NaN field is an invalid Date). TimeClip last: past ±8.64e15 or not
finite is NaN, the rest truncated toward zero (`new Date(1.9)` is 1, `new Date(-1.9)` is -1, `-0` is 0).
`Date.UTC(...)` (`date.utc`, `_js_dt_utc`) is the same field arithmetic in UTC (one argument is a year; none is NaN).
`Date()` called (`global.Date.call`, `_js_dt_call`) is the clock's `toString()`; its arguments are ignored.

**Local time.** ECMA-262 21.4.1.25-26 as V8 answers it: LocalTime(t) = t + offset(t); UTC(local) takes, in a gap
(the spring-forward hour), the offset before the transition, so 02:30 on 2026-03-08 in New York is 03:30 EDT, and in
an overlap (the fall-back hour) the earlier instant, so 01:30 on 2026-11-01 is 01:30 EDT. Python's `zoneinfo` with
`fold=0` answers both exactly so (PEP 495: in a gap fold 0 uses the offset before, in an overlap the first). The zone
is `TZ`, read on each local-time answer (one cached `ZoneInfo` per key):
- `UTC`: offset 0 for every time value, no `zoneinfo` import at all;
- `America/New_York`: `zoneinfo.ZoneInfo`, imported the first time a local-time answer is needed (`_js_dt_zone`),
  for local years 1970..2037 (a wall time is checked by its year; a time value by the range 1969-12-31T00:00Z ..
  2038-01-02T00:00Z, a day either side, so every local time of those years is in it), the range the proofs cover; an
  hourly sweep of 1900..2099 found Node's and `zoneinfo`'s offsets equal (J105-DT1 report), but outside the proven range
  a local-time answer is refused (Node's ICU and the system tz database are not proven to agree there: before 1883
  New York is LMT, -4:56:02, which Node prints as `GMT-0456` and counts as a 296-minute `getTimezoneOffset`);
- any other value, `TZ` unset (Node then takes the machine's zone) or empty (Node's name is `GMT+00:00`): every
  local-time answer is refused, naming `TZ`. A UTC answer (`getTime`, `getUTC*`, `toISOString`, `toJSON`,
  `Date.UTC`, a date-only or zoned ISO string) needs no zone and is never refused for it.
`getTimezoneOffset()` is `(t - LocalTime(t)) / 60000`, positive west (300 for EST, 240 for EDT).

**The zone's name.** `toString()` (and so `String(d)`, a template literal, `d + ''`, `Date()`) ends with ICU's long
name, `(Coordinated Universal Time)`, `(Eastern Standard Time)`, `(Eastern Daylight Time)`; the table holds only
these three, each recorded from Node 26.13.0, and the daylight one is chosen by `zoneinfo`'s `dst()`. A zone outside
the table is refused, never guessed. An invalid Date is `Invalid Date` in every zone.

**How the core reaches it.** `_JsTimeBase(_JsViewBase)` is an empty class in the core, so every helper that already
asks a `_JsViewBase` value (J105-VR3) asks a Date too, and the code stays in `_date.py`:

| JS site | lowered to | the core's branch |
|---|---|---|
| `d.getFullYear()`, `.getMonth()`, `.getDate()`, `.getDay()`, `.getHours()`, `.getMinutes()`, `.getSeconds()`, `.getMilliseconds()`, their `getUTC*` twins, `.getTimezoneOffset()`, `.toJSON()` (no rows: not builtin method names) | `_js_call_member` | `_JsViewBase._js_method` |
| `d.getTime()`, `d.toISOString()` (any receiver but the fused `new Date(x)` forms) | `_js_date_method` (core, as before) | now asks a `_JsTimeBase` value; anything else is still refused |
| `new Date(x).getHours()` and any other call on a `new` expression that is not a fused form | refused by the lowering (`a call whose callee V8 words differently`) | none: bind the Date to a local first |
| `d.valueOf()` | new row `method.valueOf`, `_js_m_valueOf` (core) | a Date's time value; a primitive is itself; anything else refused |
| `d.toString()`, `String(d)`, `` `${d}` `` | `_js_m_toString`, `_js_str` | `_js_text` |
| `d + x`, `d == x` (hint default: string), `+d`, `d < e`, `isNaN(d)`, `Number(d)` (hint number) | `_js_add`, `_js_loose_eq`, `_js_pos`, `_js_lt`, `_js_global_is_nan`, `_js_number` through `_js_to_primitive` | one new branch: a `_JsTimeBase` with hint `number` is its time value; the default and string hints go to `_js_str`. `d - e` and `d * 2` of two `any` values are still lowered as Python's operators (a Python `TypeError`; job OP's follow-up `_js_sub`) |
| `JSON.stringify(d)` | `_js_json` | `_js_json_text` (`toJSON`: the ISO string, `null` when invalid) |
| `d instanceof Date` | `_js_is_date` (core) | `isinstance(value, _JsTimeBase)` |
| `typeof d`, `d === e`, truthiness, `Object.keys(d)` | `_js_typeof`, `_js_strict_eq`, `_js_truthy`, `_js_own_property_names` | `object`, identity, `true`, `_js_keys` (none) |
| the fused `new Date(x).toISOString()` / `.getUTC<Field>()` (bantamkit's 42 sites) | `_js_date_to_iso`, `_js_date_utc` (core, unchanged for a number) | a string or a Date argument, refused before, now goes through `_js_dt_new` |

**What stays in the core, and why.** `_js_date_parse` (`Date.parse`, row `date.parse`), `_js_date_to_iso`,
`_js_date_utc`, `_js_civil`, `_js_is_date` and `_js_date_method` keep their names and places: bantamkit's generated
modules import `_js_date_to_iso` and `_js_date_utc` from the core (31 and 11 sites at release/1.0.0), so G6 sees no
changed import and no changed body of theirs for a number argument; only their non-number branch reaches `_date`.
`Date.parse` of a local date-time (no `Z` or offset), refused until now, loads `_date` for the zone. A program that
makes no Date and reads no local time never loads `_date.py`, and a UTC-only program never imports `zoneinfo`.

**Refused, by name.** The setters (`setFullYear`, ...), `toDateString`, `toTimeString`, `toUTCString`,
`toLocale*String`, `getYear`, `Symbol.toPrimitive` read directly, a property read or write on a Date, `Date` read as a
value (`ctor === Date`), `new Date(bigint)` (Node's TypeError message is not modelled), a non-ISO string, and every
local-time answer outside the zones and the range above.

## Experimental downstream compatibility audit (ADLC A3, #26)

Status: proposed, 2026-12-17. This is a bounded **no-go for integrated
ADLC Python distribution today**, not a release gate change or an
application-specific compiler design. The next compiler research/build task
is [B3 (#27)](https://github.com/Ink01101011/crabpot/issues/27).
[ADLC A1](https://github.com/Ink01101011/ex-workflow/issues/59) owns the live
dependency index and architectural decision. No change to the compiler,
standalone release, consumer code, artifact or public API is authorized here.

### Reproduction manifest

| Input | Pinned revision / evidence |
|---|---|
| ex-workflow 1.4.2 | [`7b26d0bc5f3cea94aecf6f184f2aaadab7eeb7c8`](https://github.com/Ink01101011/ex-workflow/tree/7b26d0bc5f3cea94aecf6f184f2aaadab7eeb7c8). Local A1 checkout has identical src/package/lock diff to that revision; it contains only the ADR append. |
| ex-flow 1.1.1 | [`5490108745ecc0ce4a084fbd9211f28ede507955`](https://github.com/Ink01101011/ex-flow/tree/5490108745ecc0ce4a084fbd9211f28ede507955), actual Git ref `1.1.1`, verified package version. ex-flow uses exsorted base mergeSort and non-compare radixSort. |
| exsorted 1.2.3 | [`a32224305b41141693f9c8cbc55a02b53d0534bc`](https://github.com/Ink01101011/exsorted/tree/a32224305b41141693f9c8cbc55a02b53d0534bc), actual Git ref `1.2.3`, verified package version. |
| npm lock | ex-flow 1.1.1 with exsorted 1.2.3 peer; ex-flow integrity `sha512-GvuNmklNSqFubamGRN3Iy8ixDfdt4d9jyl86erzZSpopy5fR+SFXxnX+UuRyv8qwKQAz2MdMylD3Gbivm3PiOQ==`; exsorted `sha512-ginLKl4mx74j3mnEoIGs0xy3APzRq8+uSWdxTq8HmMoDKbZ2XW1Cp8KSLdPa9MVEJ7taL9e6jqLhHCEmP+3j3A==`. These lock integrities identify registry artifacts, not Git source reproducibility. |
| Crabpot source contract | [`5513ddc9ea410ca355d15b4a821f4239111a9bba`](https://github.com/Ink01101011/crabpot/tree/5513ddc9ea410ca355d15b4a821f4239111a9bba) release/0.1.0: docs/compiler/{subset,adapters,cli}.md. |
| Tested compiler executable | Installed npm prerelease `crabpot 0.1.0-alpha.0`, `BUILD-PROVENANCE.json` reports source [`a11e137776dfb7d8e34a4643d769f28b231e6825`](https://github.com/Ink01101011/crabpot/tree/a11e137776dfb7d8e34a4643d769f28b231e6825), version-only difference from candidate above; measured SHA-256 `9ecb7e05cb33864d1d2a6b1f394484e2c82bbcfe1063ecd046d98a055b89fb9b` matches provenance. macOS arm64, rustc 1.100.1 in local build record (not an authenticated attestation). Node 26.13.0, Python 3.15.2 for semantic probes. |
| Options | For each input `crabpot <original-source-path> -o <fresh-output.py>` (embedded runtime, no host adapters/config, otherwise defaults). Duplicate-stem probe `crabpot a/index.ts b/index.ts --out-dir out`. New output directory per probe; refusals exit 1, no generated target. No assumption of successful cross-module closure when individual imports are absent. |

Bantamkit release 1.0.0 remains a separate gate; existing extraction and
distribution issues #1/#3/#4/#5/#6/#17 and Bantamkit #337 are reused,
not re-created. A3 does not require shipment of a second compiler.

### Reachability and portability inventory

Static TypeScript AST traversal from the twelve public ex-workflow package
entries in tsup.config.ts, plus CLI bin, follows relative imports/re-exports
(including type-only edges) and counts unique source modules per entry.
This is a conservative source reachability inventory, not a bundler's
runtime tree-shaking manifest.

| Entry | Reachable local files | Bare specifiers / boundary |
|---|---:|---|
| root | 30 | ex-flow |
| types | 3 | none; type-only metadata |
| scrum | 27 | ex-flow, exsorted |
| kanban | 32 | ex-flow, exsorted |
| waterfall | 36 | ex-flow, exsorted |
| investigation | 31 | ex-flow |
| experimentation | 30 | ex-flow |
| schema | 8 | none; generated schema/validator |
| registry | 78 | ex-flow, exsorted |
| policies | 30 | ex-flow |
| adapters | 11 | node:crypto, node:fs/promises, node:path |
| cli | 95 | ex-flow, exsorted and three Node builtins |
| CLI bin | 95 | same as CLI |

Union = **102 local source modules**; duplicate stems: index (10), types
(2), state (3), registry (3), record (3), policies (2), rules (6),
ceremonies (5), config (5), metrics (4), roles (5), stages (5).
The compiler emits one Python module per input stem, so a flat entire-source
build cannot work without an explicit generic module identity/layout plan.
A root-level generated `types.py` also shadows the Python stdlib `types`
module; a package-relative generated layout/import namespace is required,
not a change to domain logic.

The ex-workflow pure core/common/interface/methodology code is the portable
candidate. The actual direct dependency edges are
`src/core/planner.ts -> ex-flow` (ExFlow, ExFlowRuntimeError, options);
`src/methodologies/kanban/{metrics,board,reports,index}.ts`,
`waterfall/traceability.ts`, `scrum/ceremonies.ts -> exsorted` (timSort).
ex-flow's `src/core/exFlow.ts` reaches mergeSort from exsorted/base and
radixSort from exsorted/non-compare, preset config, constants, errors and
types. Inspecting the pinned exsorted roots: index -> sorted/types/utils;
standard exports tim/gnome/shell/intro/block; the needed timSort, mergeSort
and radixSort use comparator/key-selector, assertions and key-cache helpers.
Full export-star breadth is not needed for this closure; retain only the
source reachable from actual consumed public functions with explicit
traceable package/module mapping. React is not an imported entrypoint.

| Construct / semantic requirement | Observed source or boundary | Required treatment |
|---|---|---|
| Type erasure, overloads and module forms | ex-workflow core/planner/budget overloads; ex-flow default exports/imports, renamed re-exports and inferred type imports; exsorted export-star and radix/keyGetter overloads | Generic lowering/tooling or behavior-preserving source refactor; do not flatten independent exports without a namespace map. |
| Collections, ordering, identity, callbacks | independence Set/order, frozen own keys/undefined; ExFlow maps, batch ties, comparator closure, resource/fairness, numeric radix keys; timSort stable in-place vs merge/radix new-array semantics | Exact shared semantic fixtures, preserve stable order/aliasing, JS identity/undefined vs null and key order; never replace scheduler or sort algorithm with handwritten Python domain code. |
| JSON/schema, regex, numeric behavior, errors | WorkflowError payload/throw, `assertId` pattern and reserved names; schema validator optional chain and flagged RegExp; Math.round, Object.values, computed keys, ++/-- | Preserve error code/fix and rejection order, Unicode/regex semantics, JS rounding and edge values; explicit generic support or refactor with TS equivalence tests. |
| Host/time/platform | Node filesystem/crypto/path only in outer adapters/CLI; core nowOf and planner Date.parse; exsorted default comparator Date semantics; ex-flow structuredClone | Inject clock, workspace and transport ports; use native adapters only for true platform services with specified semantics. Generic date/clone operations require conformance or explicit rejection; not an excuse for a second domain engine. |
| Async | CLI/adapters use promises, async fs and host lifecycle, not core dispatch; alpha subset has documented erasure/configured mixed mode | Do not erase async at the host boundary without observing cancellation/errors/order, keep host-specific I/O out of pure slice. #6 controls async semantics. |
| Public surface | source export/re-export names, JSON schemas, CLI and error types | Native packaging/shim may map snake_case to public API equivalently; no implicit compatibility claim. Dedicated Python namespace, schema and API surface parity tests. |

### Measured compiler probes and results

Original source passed unchanged to the installed compiler. The dependency
files below were fetched at the pinned commits and staged locally with
their original bytes/paths. SHA-256, exit status and representative
diagnostics (line:column from that input) are recorded below. Import
diagnostics in single-module probes are **unresolved closure**, not proof
that a specific named import would fail with a correct multi-module build.
Non-import diagnostics establish blockers independently.

| Module (repo-relative) | SHA-256 | Exit / evidence |
|---|---|---|
| ex-workflow src/common/independence.ts | `9b80043dae3dd44d0919c50ff5454c94a3d34295ae388519e532de35cb41f9f7` | 0; generated independence_conflicts, parity below |
| ex-workflow src/common/frozen.ts | `b6951cae2e7d43627fb3310945a81dca44f6137316eb76f16886ae4895638a4f` | 0; generated frozen_changes, parity below |
| ex-workflow src/core/types.ts | `f2e04c5b3d1c23c19c7d17cb843c9e42219d4892562ef60e82797424a2500d81` | 0; type-only emit is not runtime proof; flat Python name shadows stdlib |
| ex-workflow src/core/budget.ts | `0e68d907d29adb622a12c88aa823edc3b74fcc5df4c7750a40cf511eb45e2c76` | 1; 37:8 and 43:8 unsupported function overload signature; 72:10 unsupported builtin call Math.round |
| ex-workflow src/core/errors.ts | `e326a6f93ebf69bce1a875580f2834effcf79158edff78f1ad38acc846a479ed` | 1; 14:3 unsupported constructor in a class that extends Error whose first statement is not super(...); 16:5 unsupported super(...) anywhere but as the first statement of a constructor |
| ex-workflow src/core/planner.ts | `9a4d6547ca4c144a7e2b382e659f1741b59ad3b209dbd853dbae5398fa68db18` | 1; 1:10 unsupported import of ExFlow from ex-flow: no compiled module and no declared adapter; 22:8 overload; 96:19 unsupported builtin call Object.values; 132:51 unsupported builtin call Date.parse; 173:15 unsupported builtin method .candidates; 334:31 unsupported computed property key |
| ex-workflow src/schema/validate.ts | `ca173f9330fc9b33aa2c51b25ae907f9cedc7a9148bfe003f47cfe16196d06e8` | 1; 1:10 unresolved fail import; 70:17 unsupported optional chaining other than one member read; 132:42 unsupported new RegExp with flags |
| ex-workflow src/index.ts | `d841326e53085078d369bc26c2e7d8b03050f7b4b1f70e3e2dfb2959b5191b61` | 1; 2:1 unsupported export *; unresolved re-exports |
| ex-flow src/core/exFlow.ts | `7932beb584d17a4e794b52c5a2e281633c04acea50e73c12c4d5b0f3c6d7f524` | 1; 1:10/2:10 unresolved sort imports; 5:8 unsupported default or namespace import; 172:60 unsupported function defined inside a loop; 373:23 unsupported builtin method .tieBreaker; 386:14 unsupported builtin method .localeCompare; 682:44 unsupported update expression (++/--); 723:5 unsupported compound assignment to a property of anything but a local; 737:14 unsupported builtin call globalThis.structuredClone; 758:1 unsupported export default |
| ex-flow src/core/presets.ts | `50cf2ebd8821a06dba5338030059e7ad361dacabd524a1a622fdd0540f69f3ad` | 1; 1:10/32/47/65 unresolved type imports; classify module/type preprocessing, no claim of independent syntax refusal |
| ex-flow src/errors/exFlowRuntimeError.ts | `e5fd8df1f2e262a629e3aa820774fd0180aabc80ac80d1328597f015cb0d3fdc` | 1; 16:1 unsupported export default; unresolved imports |
| ex-flow src/index.ts | `ae07570f0952933a4f1b50b9bb46a491260c322e282e895a1249db64b80d968b` | 1; 5:10 unsupported renamed re-export: default as ExFlow; 6:10, 10:10 same shape |
| exsorted src/index.ts | `94ca7dcd126741421e42dca43efa74dc803dc3262f0e92efd0c32f90d40bc068` | 1; 1:1, 2:1, 3:1 unsupported export * |
| exsorted src/sorted/base/merge/mergeSort.ts | `891eaa19e6d7b2c7e4eb1ab66aafae48df973588e59bb3916085cdfe68ef0c74` | 1; 24:10 unsupported name collision (mergeSort (its typed body) and _mergeSort (its typed body) both lower to _merge_sort__typed); 41:24,43:25 unsupported update expression (++/--) |
| exsorted src/sorted/non-compare/radix/radixSort.ts | `32070ad5fa7b52edb54ca1a4647c1f28805e234560e3424038667e35c25fb410` | 1; 8:8,9:8 overload; 43:17 unsupported builtin method .fill; 44:18,45:22 unsupported new Array; 49:5,58:22 update expression |
| exsorted src/sorted/standard/tim/timSort.ts | `9736cfc32fd9b6045bd3944ba2ca5edbb8c45ea656a92df194fc651a5d21ac` | 1; 195:11,195:26,197:11,197:25,202:9,202:24 unsupported update expression (++/--) (plus unresolved imports) |
| exsorted src/utils/defaultCompareFn.ts | `e80a419d0f817b18c452827d05ebfa8d3cbe333fff808ac1366ae6f8fc7f61ed` | 1; 26:7 unsupported instanceof anything but a compiled or Error class; 27:19 unsupported builtin method .getTime; 79:19 unsupported builtin method .toISOString |
| exsorted src/utils/keySelector.ts | `641f697edd3bb948f4c70c140278eed1e2f71f39f95c416a7d1493451c047261` | 1; 5:8,6:8 unsupported function overload signature |

**Result: 3 of 18 source modules emitted; 15 refused.** The type-only emit
does not imply runtime parity. For the two genuine pure slices, compiled
Python executed in an isolated module path; Node oracle was the original
ex-workflow 1.4.2 dist. Captured normalized results exactly equal (5 cases):

| Case | Both TS and generated Python |
|---|---|
| independence ordered/deduped/case-sensitive conflict, verifiers A,B,A,a and workers A,a | ["A","a"] |
| independent verifier B vs worker A | [] |
| frozen values a="1", b=2 vs a="1", b=3 | ["b"] |
| absent supplied record (JS undefined / runtime _JS_UNDEFINED) | ["a","b"] |
| explicit keys [b,a], supplied a changed | ["a"] |

Independent generated source SHA-256
`39a9d9364d856d68a30730fa77ec33ec86f10b78c9ed2559d19453be1c1dac73`;
frozen generated `df9a15fd2d71c5bf7c7e64bc58255fd136e1f146c8a4b37a63a14b4887f28d62`.
Initial combined output directory imported generated types.py instead of
stdlib types and Python raised ImportError for MappingProxyType; isolating
the two tested modules resolved it, which establishes a packaging hazard
rather than a semantic failure of either function. No full DAG path emitted,
so no DAG runtime parity claim. The minimal duplicate-stem test below
proves the flat-module limitation without relying on the entire app.

### Generic minimal repros, classification and B3 handoff

Each snippet is source to a fresh file and `crabpot <file.ts> -o <file.py>`;
these are generic reproduction inputs, not committed modifications or
application-specific compiler conditions. Each observed refusal exited 1.

| Reproduction source / input | Exact diagnostic summary | Classification / required expected behavior |
|---|---|---|
| `export function size(x: string): number; export function size(x: string): number { return x.length; }` (signature and body on separate lines) | overload.ts:1:8 unsupported function overload signature | Generic support/type erasure or consumer refactor retaining public overload types, behavior equivalence. |
| `export function round(x: number): number { return Math.round(x); }` | math.ts:1:51 unsupported builtin call Math.round | Generic builtin gap; preserve JS ties toward +∞, negative zero; do not substitute Python round. |
| `export function mergeSort(x: number): number { return _mergeSort(x); }` newline `function _mergeSort(x: number): number { return x; }` | collision.ts:2:10 unsupported name collision ... both lower to _merge_sort__typed | Generic proven naming collision/unsupported; compiler should generate unique deterministic names or explicit consumer rename while preserving public aliases. |
| `export function take(xs: number[]): number { let i = 0; return xs[i++]; }` | increment.ts:1:67 unsupported update expression (++/--) | Generic subset limitation or TS refactor preserving evaluation order/old value. |
| `export function keyed(key: string, value: number): object { return {[key]: value}; }` | dynamic.ts:1:69 unsupported computed property key | Generic object semantics or equivalent TS refactor, including reserved keys. |
| `export function match(s: string): boolean { return new RegExp('a', 'u').test(s); }` | reg.ts:1:52 unsupported new RegExp with flags (historical: observed before ADLC DR, #48; `new RegExp(p, f)` is now lowered to `_js_regexp_new`, and the only `new RegExp` refusals left are in `docs/compiler/subset.md` "Refusals, as emitted") | Generic flag support or explicitly scoped consumer refactor with Unicode tests. |
| `export function first(xs: number[][]): number[] \| undefined { return xs[0]?.filter(x=>x>0); }` | optional.ts:1:70 unsupported optional chaining other than one member read | Generic optional-call lowering or refactor preserving undefined and short circuit. |
| `export class CustomError extends Error { constructor(message: string) { if (!message) throw new Error('empty'); super(message); } }` | constructor.ts:1:42 unsupported constructor in a class that extends Error whose first statement is not super(...); 1:113 unsupported super(...) anywhere but as first statement | Consumer refactor only with error-order/observable semantics test, or generic compiler support. |
| a/index.ts exports one() → 1, b/index.ts exports two() → 2; invoke both with --out-dir out | b/index.ts:1:1 unsupported module name: index is not a distinct Python identifier | Generic package/namespace tooling, no ambiguous output; package-qualified identity required, collision refusal is correct. |

Additional confirmed categories: ex-flow default/renamed re-exports and
exsorted export-star are documented non-goals of current subset, not
surprise compiler bugs. Resolve via generic source-module preparation
with export/alias maps or approved equivalent consumer refactors.
Non-import capability gaps (Object.values, Date.parse, callback members,
closures inside loops, compound assignments, structuredClone, localeCompare,
Date comparator, new Array/fill) require independently measured generic
fixtures; decide support versus source refactor based on scope. Node fs,
crypto, path, system time and actual execution use native adapter contracts
only. A hand-written Python ExFlow or sorting substitute would duplicate
business behavior and is rejected. Unsupported source should continue to
fail closed, not emit best-effort code.

### Decision

**GO** for bounded B3 generic source-closure and adapter research using the
above existing compiler issues and regression seeds. **NO-GO** for consuming
Crabpot as a proven compiler of the full ADLC workflow closure or publishing
Python artifacts now. Prefer source packages pinned to immutable source
revisions, explicit actual-reachable imports, package-qualified output
and verified shared runtime helper (one version/hash), over opaque external
domain adapters or compiling minified npm JS. A generic package bundling
or TS preprocessing stage must preserve TS semantics and provide source
diagnostics/mapping, with independently testable Node oracle; do not rewrite
business rules into Python. If consumer source simplifications prove
necessary, review them in the owning repository after identifying exact
probes; no dependency repo change in A3. Any new public dependency/package
layout requires owner approval.

MIT license texts were checked for ex-flow and exsorted at pinned refs;
Crabpot and ex-workflow are MIT. Preserve source copyright/license notices
and compiler/runtime third-party notices with generated distribution;
record source manifest, locked dependency integrity, generated helper
version and SHA, compiler provenance and native target. Verify #4 runtime
helper packaging and #5 pinned consumption when required; #6 async
boundaries and #17 release/import gates remain separate. Current evidence
is macOS arm64 only, not a registry/cross-platform certification.

B3 must close the actual graph compilation proof with source hashes,
module maps, generic fixtures, stable sort/aliasing, errors, DAG order,
cycle/refusal, budget, role/evidence checks and supported Node/Python
targets. Fail closed on missing construct, unmapped import or divergence.
F1 later tests final application artifacts after integration. This audit
did not execute the entire compiler test suite: the local Crabpot Git
checkout is main skeleton and lacks the pinned release source commit;
the installed alpha binary's local provenance and executable checksum were
verified, then the original source probes executed. Run repository
contribution checks on the experimental branch before opening its PR.
No feature implementation, publication or release claim is made.

### B3 checkpoint 1: reproducible portable slice (not full closure)

The opt-in `scripts/check-portable-dependency.py` probe reads the two
ex-workflow source files identified in A3 directly from their pinned Git
revision, verifies their SHA-256 before compilation, and stages unchanged
bytes as `src/independence.ts` and `src/frozen.ts`. The test driver imports
both modules; it does not implement their behavior. The standalone
`generic.ts` fixture checks generic semantics, not exsorted or ExFlow.

From the Crabpot repository root, with a local ex-workflow clone containing
the revision from the A3 manifest:

```sh
cargo build --locked
python3 scripts/check-portable-dependency.py \
  --consumer ../ex-workflow --compiler target/debug/crabpot
```

Node and Python are mandatory; use `CRABPOT_PYTHON` to select the Python
interpreter. The script has no network dependency and does not modify either
checkout. It stages the original source and generic fixtures in a temporary
directory, runs the compiler twice with the same relative source paths and
`--runtime-module ._crabpot_runtime`, and compares all emitted Python
module and shared runtime SHA-256 values. The entry drivers are
`generated.probe.probe` and `generated.generic.oracle`. Node executes
the same TypeScript drivers directly; Python executes the generated
modules. Each JSON output is compared byte-for-byte. Source diagnostics
refer to the staged paths; the source manifest maps them back to the two
original paths and revision. No arbitrary path remapping/bundling is implied.

Measured locally on macOS arm64, Node 26.13.0, Python 3.15.2,
Rust 1.100.1, Crabpot 0.1.0 debug build:
compiler SHA-256
`6ceab4ac051986c391def8d3fbd63f764889e27682dd912ebce64238f45c0804`
from the A3 checkout `99c1faf98022bf60cb6fa03911ac54d44c9dd55d`
(compiler source identical to the candidate release in A3).
Shared emitted runtime SHA-256
`03c2d10d6ef947f46f952fcf1f52a2a89b5c8f96878c7c6979d10d1006d16452`.
The executable hash identifies the binary actually exercised, not a promise of
byte-identical native builds across machines. The script reports the current
checkout and binary hash separately; it does not authenticate their relationship.

| Check | Observed result |
|---|---|
| Actual dependency slice | 2 unchanged modules plus driver; 7 Node/Python matching validation cases, including undefined/null and Unicode identity |
| Generic fixture | Stable sort with aliasing: b,d,a,c; TypeError classification; JSON omits undefined; astral character UTF-16 length 2 |
| Determinism | 4 generated modules and 1 runtime match across two runs |
| Fail-closed | 10 refusal cases: the 8 syntax/naming repros in A3, unresolved import and duplicate stem; each exits 1, each output directory remains empty even with a valid module in the same invocation |
| Generic host contracts | Existing compiler adapter tests remain the owner; this slice needs no native adapter |

The probe intentionally treats known refusals as expected inventory evidence:
if compiler behavior changes, re-evaluate the associated fixture and oracle
instead of quietly updating a diagnostic. It does not claim a successful
translation of these semantics or the whole dependency graph.

**Remaining no-go:** no ex-flow scheduler (ties/cycles), exsorted algorithm,
full module/package namespace, schema or public API closure emitted yet.
The A3 table owns the remaining generic construct gaps and source preparation
requirements, including async/host-specific boundaries; no Python replacement
is introduced. B3 remains open until the actual minimum reachable
cross-repository closure and negative scheduler cases are verified.
Do not unblock B4, F1, F2 or integration/release on this checkpoint alone.

### B3 checkpoint 2: typed implementation naming and downstream Node oracle

Checkpoint 1 is merged. The generic collision from A3 is now resolved on
the experimental branch: distinct module functions such as `rank` and
`_rank` may require typed bodies with the same preferred generated name.
Reserve all real module bindings first, allocate wrapped implementation
names in a deterministic order, and choose a private alternative on a
collision. The public entry and actual source bindings keep their names;
genuine source-name folding collisions still fail closed. No consumer
name, algorithm, adapter or public compiler interface is changed.

The regression in `tests/typed_name_collision.rs` initially refused the
public/private pair. After the fix, proven numeric and unproven string
calls match Node, a source binding occupying the preferred typed name
keeps its value, and a real source-name collision remains refused.
The checkpoint 1 probe now exercises that formerly refused construct as
a positive case; its collision refusal instead checks real source folding.

The original exsorted mergeSort source (A3 SHA-256
`891eaa19e6d7b2c7e4eb1ab66aafae48df973588e59bb3916085cdfe68ef0c74`)
was passed unchanged to the checkpoint 1 and checkpoint 2 binaries.
Both exited 1 with no generated file. The diagnostic at 24:10
(typed implementation name collision) is gone; unresolved imports and
postfix update expressions at 41:24 and 43:25 are unchanged.
The actual algorithm therefore still cannot be emitted.

For an independent Node reference on an ex-workflow checkout with its
locked dependencies already installed:

```sh
cargo build --locked
python3 scripts/check-portable-dependency.py \
  --consumer ../ex-workflow --compiler target/debug/crabpot --node-oracle
```

This optional reference invokes the actual installed ex-flow 1.1.1
and exsorted 1.2.3 public APIs. It checks installed versions and the
consumer pnpm lock file against the pinned Git revision, executes twice,
and reports reference values and hashes; it does not authenticate the
installed package contents or claim Python parity for these packages.
Observed on Node 26.13.0 (Python 3.15.2 for the existing portable probe):

| Node-only case | Observed reference |
|---|---|
| Diamond with equal-priority middle nodes | Batches [A], [C,B], [D]; sequence A,C,B,D |
| Priority ordering | high,middle,low |
| Cycle | ExFlowRuntimeError, EXFLOW_CYCLE_DETECTED |
| Missing dependency | ExFlowRuntimeError, EXFLOW_UNKNOWN_DEPENDENCY |
| mergeSort and radixSort, equal and negative keys | b,d,a,c; new array, original a,b,c,d |
| timSort, same input | b,d,a,c; same array mutated |

The existing compiled consumer slice still matches all seven Node cases;
its generic oracle now includes the typed name pair, with answers 6
and "a1". Four generated modules plus the shared runtime remain
deterministic; ten refusal cases continue to emit no partial outputs.

**NO-GO remains:** this checkpoint resolves one generic compiler blocker
and establishes an independent downstream reference, not a complete
compiler closure. Next work must address update expressions (including
evaluation order), source/module mappings, overloads and remaining A3
diagnostics. Scheduler and sort outputs above must later match generated
Python for the real canonical source closure, not a manually ported
algorithm. Keep B3 open and B4/integration gated.

### B3 checkpoint 3: update expressions of a local and their facts

Checkpoint 2 is merged. `++` / `--` of a local name is now part of the
generic subset (`docs/compiler/subset.md`), with no consumer-specific
condition:

- As a statement (`i++;`), lowered exactly as the existing C-style `for`
  update (J89-2).
- As a value (`xs[i++]`, `arr[dest++] = left[leftIndex++]`,
  `const old = i--`, `return ++i`), lowered to a Python assignment
  expression evaluated where JS evaluates the update, so the order of
  effects and exceptions and the old (postfix) or new (prefix) value are
  kept. A local not proven a number goes through ToNumeric once
  (`_js_to_numeric`, then `_js_inc` / `_js_dec`); a BigInt still raises the
  subset's own `TypeError`, which no JS `catch` sees.
- Fail closed for everything else: a property (`o.n++`, `count[d]++`), a
  second mention of the name in the same statement (`xs[i] + xs[i++]`,
  `xs[i] = ys[i++]`), a loop header (`while (xs[i++] > 0)`), a callback, a
  lambda (the right side of `&&` / `||` / `??`) or a comprehension.

**Compiler defect found and fixed.** On the checkpoint 2 base, the
existing `for (let i = 2; i > -3; i--)` update kept `i`'s index fact, so a
guard without `0 <=` read `xs[-1]` as Python's last element where JS
reads `undefined` (Node `[30,20,10,null,null]`, Python
`[30,20,10,30,20]`). Every update now binds the new value as a number at
most (nothing, for a target not proven a number), as an assignment
does. `tests/update_expression.rs` covers the loop, statement and value
forms of this regression.

`tests/typed_name_collision.rs` (checkpoint 2) named a test with a word
the package boundary test forbids; it is renamed, so `tests/boundary.rs`
passes again.

The original exsorted sources at 1.2.3 (mergeSort SHA-256
`891eaa19e6d7b2c7e4eb1ab66aafae48df973588e59bb3916085cdfe68ef0c74`,
timSort `9736cfc32fd9b6045bd3944ba2ca5edbb5b8c45ea656a92df194fc651a5d21ac`)
were passed unchanged to the checkpoint 3 binary. Both still exit 1 with
no generated file, but every remaining diagnostic is an unresolved import
(four each: `CompareFn`, `SortedArray`, `assertArrayInput`,
`defaultCompareFn`); the update expressions at mergeSort 41:24 / 43:25
and timSort 195:11 to 202:24 are accepted. radixSort (`count[digit]++`,
`--count[digit]`) and ex-flow (`frame.next++`) update properties, which
stay refused, alongside their other A3 blockers.

The portable probe's generic oracle adds a two-pointer merge
(`[1,2,4,4,4,8,9]`) and a countdown past index 0 (`[30,20,10,null,null]`),
both equal on Node and generated Python. Its `increment` refusal now
checks a property update, and `increment_read_twice` a second mention of
the name: eleven refusal cases, each without partial output. Two runs on
Python 3.15.2 / Node 26.13.0 gave identical evidence; generated SHA-256:
`generic.py` `5517e889141042658dd493a320a8be341d2082b6516765bf79b4b2a16069130b`,
runtime `03c2d10d6ef947f46f952fcf1f52a2a89b5c8f96878c7c6979d10d1006d16452`
(unchanged). Contribution checks on this branch: fmt, clippy, full Cargo
suite (239 passed, 0 failed, loopback targets included) and
`npm run check:quick` passed.

**NO-GO remains:** no module of the real dependency closure is emitted
yet. Next blocker for both sorts is the multi-module closure itself
(source module mapping of relative imports and type-only imports), then
overloads (`keySelector`, `radixSort`), `defaultCompareFn`'s builtins and
the remaining A3 diagnostics. Keep B3 open and B4/integration gated.

### B3 checkpoint 4: extensionless module resolution and erased type imports

Checkpoint 3 is merged. The exsorted and ex-flow sources import without
an extension and import types without `type`; both were refused for any
multi-module call. Two generic resolution rules close that gap, with no
change to the output layout:

- An extensionless relative import resolves among the modules of the
  same call only, in TypeScript's order: the path, `<path>.ts`, then
  `<path>/index.ts`. Nothing on disk outside the call is probed, so an
  import naming no input is refused exactly as before
  (`lower::resolve_module`, every former `resolve_specifier` caller).
- A type alias or interface a compiled module exports, imported without
  `type`, is erased like `import type`; used as a value it is refused as
  an unknown global (`ModuleExports::type_names`).

`tests/module_resolution.rs` failed 3 of 3 before and passes 4 of 4
after: extensionless and type imports from nested directories, a
directory import resolving to its `index.ts`, `x.ts` taking precedence
over `x/index.ts`, and three refusals (a module outside the call, a type
used as a value, an unexported type). Each package is compiled twice with
identical bytes and executed on Python. Contribution checks: fmt, clippy,
full Cargo suite (243 passed, 0 failed) and `npm run check:quick` passed
on Python 3.15.2; the portable probe still passes with eleven refusals.

**Measured next blocker (decision needed).** Passing the actual mergeSort
closure at exsorted 1.2.3 (mergeSort, `types/function-type`,
`utils/assertion/{index,assertArrayInput,assertNumber}`,
`constants/index`, `utils/defaultCompareFn`) now stops at the flat output
naming: `function-type` is not a Python identifier and two inputs are
named `index`. A package-qualified output layout (Python packages that
mirror the source tree, with relative imports between them) is a change
to the compiler's output layout, which the A3 decision reserves for
owner approval. After it come `export *` in the `index.ts` modules,
`defaultCompareFn`'s builtins and the remaining A3 diagnostics.

### B3 checkpoint 5: opt-in package layout (owner ruling 2026-12-17)

Checkpoint 4 is merged. The owner chose an **opt-in** package-qualified
output over a new default or renaming consumer files. With
`--package-root DIR` (`Options::package_root`), each input below `DIR`
compiles to the Python module its path names: directories become
packages, `index.ts` its directory's `__init__.py`, segments are spelled
as bindings (`function-type` -> `function_type`), imports between inputs
are relative across packages, and a relative runtime or adapter module is
read from the output directory at every depth. Names Python could not
import (a non-identifier segment, an input outside the root, a module
and a package of one name, two spellings of one name) are refused with
nothing written. Without the flag, output is byte-for-byte the flat
layout (`Compiled::file` is then `<stem>.py`).

`tests/package_layout.rs`: a six-module nested closure (hyphenated file,
`index.ts` package importing a sibling and a parent module, camelCase
files, an erased type import) compiles twice to identical bytes, lands in
the expected files and runs on Python; the flat layout's names and
imports are unchanged; six refusals; and the CLI writes the packages,
runs, and refuses `-o` with a package root.

**Measured on the actual mergeSort closure** (exsorted 1.2.3, unchanged
sources, `--package-root src`): the module-naming refusals are gone.
What remains is code, not layout: `export *` in `utils/assertion/index.ts`
(mergeSort imports `assertArrayInput` through it), arrow-function values
and `Number` in `constants/index.ts`, and `Date` (`instanceof`,
`getTime`, `toISOString`) in `utils/defaultCompareFn.ts`. NO-GO for full
closure remains; next is `export *` re-exports.

Contribution checks: fmt, clippy, full Cargo suite (247 passed, 0
failed), `npm run check:quick` and the portable probe passed on Python
3.15.2; the probe's flat generated SHA-256s equal checkpoint 4's.

### B3 checkpoint 6: `export *` re-exports

Checkpoint 5 is merged (#36). Every module's export table is now closed
over its re-exports among the call's compiled modules
(`lower::close_re_exports`, ECMAScript `GetExportedNames`): `export *`
carries every name of its source but `default` and the module's own,
through chains and cycles; two `export *` of different declarations make
a name ambiguous (exported by neither) unless an explicit
`export { a } from` names it. A module can now import a name through
`export *` or `export { a } from` (J90-3 refused the latter); a class
imported through a re-export is refused, as its declared fields and Error
ancestry are keyed by its declaring module. `export * from` is an edge of
the import graph, so cycles through it import late.

`tests/export_star.rs`: a chain with a shadowing own export, a value and
an erased type through two levels (`[[100,2],10]`); an explicit
re-export settling an ambiguous name (`["b",1]`); a cycle of `export *`
(`["x","y","x"]`); refusals for an ambiguous import, `export * as ns`, a
source outside the call, and a class through a re-export.

**Measured on the actual mergeSort closure** (exsorted 1.2.3,
`--package-root src`): `utils/assertion/index.ts` now compiles and
mergeSort imports `assertArrayInput` through it. What remains:
arrow-function values and `Number` in `constants/index.ts`, and `Date`
(`instanceof`, `getTime`, `toISOString`) in `utils/defaultCompareFn.ts`.
NO-GO for full closure remains.

Contribution checks: fmt, clippy, full Cargo suite (251 passed, 0
failed), `npm run check:quick` and the portable probe passed on Python
3.15.2; the probe's generated SHA-256s equal checkpoint 5's.

### B3 checkpoint 7: arrow values in module-level initializers

Checkpoint 6 is merged (#37). An arrow function used as a value in a
module-level `const` / `let` initializer (an object literal's member, an
array element) is now a module-level `def` written before the binding,
as one inside a function already was (J88-2); it reads module bindings
when called and may not assign a module-level `let`.
`Number.MIN_SAFE_INTEGER` joins `MAX_SAFE_INTEGER`. Calling such a member
as a property (`o.f(x)`) stays refused; exsorted only passes these
members on as values (`guardRange(range, max, ERROR_MESSAGES.X)`).

`tests/module_arrow_values.rs`: an `ERROR_MESSAGES`-shaped object
(template arrows, a block arrow reading a module `let` another function
assigns, the two safe-integer bounds in a template) and an array of
arrows, imported and called through local bindings, matching Node
(`["plain","too large (max: 10)",6,7,"between -9007199254740991 and
9007199254740991",12,"too large (max: 7)"]`); `let f = () => ...` stays
refused.

**Measured on the actual mergeSort closure** (exsorted 1.2.3,
`--package-root src`): `constants/index.ts` now compiles. The only
refusals left are `Date` in `utils/defaultCompareFn.ts` (`instanceof
Date`, `getTime`, `toISOString`). NO-GO for full closure remains.

Contribution checks: fmt, clippy, full Cargo suite (253 passed, 0
failed), `npm run check:quick` and the portable probe passed on Python
3.15.2; the probe's generated SHA-256s equal checkpoint 6's.

### B3 checkpoint 8: `Date` tests in `defaultCompareFn`; the mergeSort closure compiles

Checkpoint 7 is merged (#38). The subset already held a Date only inside
fused forms (`new Date(ms).toISOString()`, `.getUTC<Field>()`), never as
a value. Keeping that, `x instanceof Date` (the builtin) is false for
every value (`_js_is_date`, `x` still evaluated), and `x.getTime()` /
`x.toISOString()` of any other receiver, where no compiled class
declares the method, is `_js_date_method`, refused at run time. Real
Date values stay outside the subset; a branch under `instanceof Date`
compiles and is never taken.

`tests/date_values.rs`: a `getTypeRank`-shaped function and a Date-only
branch match Node (`[1,3,7,8,"plain","plain","1970-01-01T00:00:00.000Z"]`),
a Date method reached with a plain object is the run-time refusal, and a
compiled class named `Date` is still that class (`[true,42]`).

**Measured on the actual mergeSort closure** (exsorted 1.2.3, unchanged
sources, `--package-root src`): **all seven modules compile** (no
refusal). A driver compiled with them and run on Python 3.15.2, against
the same sources on Node 26.13.0 (extensions added for Node's loader),
prints the same line for numbers with NaN and -0, strings, mixed types
(null, undefined, booleans, arrays, objects), a custom comparator,
stability, an empty array, nested values, and the non-array error.
This is one sort and its closure. Status of B3 (#27) at the time of
this edit: the full pinned closure is recorded in
[`docs/adlc/b3-coverage.md`](../adlc/b3-coverage.md): the commands, the
pins, the observed counts and the Node/Python parity result are there.
That record is evidence, not a verdict: whether B3 is GO is decided by
the B3-REV review, not by this document.

Contribution checks: fmt, clippy, full Cargo suite (256 passed, 0
failed), `npm run check:quick` and the portable probe passed on Python
3.15.2; of the probe's generated SHA-256s only the runtime's changed
(the two helpers), every compiled module's equals checkpoint 7's.
