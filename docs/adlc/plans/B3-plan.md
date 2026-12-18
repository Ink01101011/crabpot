# B3 plan — tasks

Spec: [`docs/adlc/specs/B3-spec.md`](../specs/B3-spec.md) (binding). Issue: crabpot #27. Branch: `experimental/adlc`.
Every task traces to a spec requirement (`Serves:`). Line numbers are at plan time (12a5014) and drift as tasks land:
search for the quoted text, not the number.

Waves:
1. **T1–T23** — one generic construct each (R2.1–R2.23), in this order (later tasks rely on earlier ones where noted).
2. **B3-RM** (planner) — rebuild, re-measure the closure, and append tasks T23a… for whatever refusals wave 1
   uncovered (refusals nested in refused code were never reported). It may re-point `B3-T24`'s `depends_on`.
3. **T24–T26** — the closure script (R1, R4, R5, R6), the parity driver (R3), the coverage record and docs (R7, R8).
4. **B3-REV** — whole-issue review (R9–R11).

## Conventions for every task

**Gates** (run all three before committing; all must pass):

```
cargo fmt --all -- --check && cargo clippy --locked --all-targets --all-features -- -D warnings && CRABPOT_PYTHON=python3.15 cargo test --locked --all-features
```

cargo is in `~/.cargo/bin` (`export PATH=$HOME/.cargo/bin:$PATH`). Run `git checkout Cargo.lock` before every commit.
One commit per task, message `feat(adlc): <what> (#27)` (or `test`/`docs`), ending with
`Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. Push to `origin experimental/adlc`. Open no PR.

**Fixtures are committed already.** `tests/fixtures/b3/tNN_<name>.ts` is the probe (an exported `probe(): string`
returning JSON) and `tests/fixtures/b3/tNN_<name>.node.txt` is Node 26.13.0's pinned answer. The shared helper is
`tests/b3_support/mod.rs` (`run`, `try_run`, `refused`). Each task adds `tests/b3_<name>.rs` shaped exactly like this
(T1's file; for another task change the three names):

```rust
//! ADLC B3 (#27), R2.1: `Object.values`.
mod b3_support;

const SOURCE: &str = include_str!("fixtures/b3/t01_object_values.ts");
const NODE: &str = include_str!("fixtures/b3/t01_object_values.node.txt");

#[test]
fn answers_as_node() {
    let got = b3_support::run("t01", &[("src/t01.ts", SOURCE)], "t01");
    assert_eq!(got, NODE);
}
```

Write the test first and run it: it must fail with the task's refusal (the "failing test"). Then implement.

**A fixture case hits an unrelated refusal.** Refusals nested inside a refused construct only appear once the outer
one compiles. If, after your change, the test fails on a refusal that is not your task's construct, do not implement
that construct. Replace only that case in the fixture with an equivalent one the subset accepts, re-pin with
`node --no-warnings -e "import('./tests/fixtures/b3/<file>.ts').then(m=>console.log(m.probe()))" > tests/fixtures/b3/<file>.node.txt`,
and write `Ruling: <case replaced> — <the refusal> — <cost if wrong>` in your report.

**Rules that bind every task.** Every list fast path in emitted Python keeps testing `type(x) is list`. No project
names (ex-flow, exsorted, ex-workflow) in `src/`. No hand-written domain logic. Do not read `node_modules`, `dist`,
lock files or secrets. Do not spawn subagents. Where JS semantics cannot be matched, refuse (compile time) or raise
`TypeError("crabpot: ... is outside the subset")` (run time); never approximate. Update any existing test whose
asserted refusal your task removes, by switching it to a construct that is still refused (named per task below).
Leave `docs/compiler/subset.md` to T26 unless the task says otherwise, but list in your report the one-paragraph
subset entry T26 should add (accepted form, what stays refused, run-time refusals).

**Report** `.shiftwork/reports/B3-T<n>.md`: commit SHA, gate results (passed/failed counts), the red-then-green test
output lines, rulings, the subset entry text.

---

## T1 — `Object.values` [haiku]
Serves: R2.1. Files: `src/lower.rs`, `python/crabpot/runtime.py`, `tests/b3_object_values.rs`.

Failing test: `tests/b3_object_values.rs` exactly as in Conventions. Fixture `t01_object_values.ts`; Node:
`[[1,"s",[true]],["c","d"],["p","q"],["h","i"],[1,"two"],[],"TypeError"]`. Red: `unsupported builtin call Object.values`.

Implementation (verified at plan time: the test passes, fmt and clippy clean):
1. `src/lower.rs`, table `STATIC_CALLS`, after the row `("Object", "entries", "_js_object_entries", 1, 1, Ret::Any),` add:
   ```rust
       // ADLC B3 (#27): `Object.values`, in `Object.keys` order.
       ("Object", "values", "_js_object_values", 1, 1, Ret::Any),
   ```
2. `python/crabpot/runtime.py`, immediately before `def _js_map_entries(value):` add:
   ```python
   def _js_object_values(value):
       """ADLC B3 (#27): `Object.values(value)`: the own enumerable string-keyed values, in
       `Object.keys` order (array indices ascending first); `null` / `undefined` raise Node's
       TypeError, a primitive other than a string has none."""
       if type(value) is dict and set(map(type, value)) <= _JS_STR_ONLY and not any(map(str.isdigit, value)):
           # J90-P: no key is an array index, so the dict's own order is `Object.keys`' order.
           return list(value.values())
       return [_js_get(value, key) for key in _js_own_property_names(value)]


   ```

Verify: `CRABPOT_PYTHON=python3.15 cargo test --locked --test b3_object_values` then the full gates.

## T2 — `Object.freeze` / `Object.isFrozen` of plain objects and arrays [sonnet]
Serves: R2.2. Files: `src/lower.rs`, `python/crabpot/runtime.py`, `tests/b3_freeze.rs`. Needs T1 (the fixture's
`deepFreeze` uses `Object.values`).

Failing test: `tests/b3_freeze.rs` (Conventions shape; `t02_freeze`, id `t02`). Node:
`[true,true,true,true,false,false,true,true,true,true,true,true,true,"{\"levels\":[\"low\",\"high\"],\"caps\":{\"n\":2}}","TypeError","{\"a\":1}"]`.
Red: `unsupported builtin call Object.isFrozen`.

Ruling (planner, recorded in the spec's R7 list): Python cannot retag an existing `dict`/`list` in place, so a frozen
plain object or array is recorded by identity. Implementation:
1. Runtime: `_JS_FROZEN: dict = {}` (id → the value, which keeps it alive so ids stay unique). Rewrite `_js_freeze`:
   a `_JsObject` keeps today's behaviour; a `dict` or `list` (holey included) is recorded and returned as is; a
   primitive (`None`, `_JS_UNDEFINED`, bool, int, float, str, `_JsBigInt`) is returned unchanged (JS does the same);
   anything else keeps raising outside the subset.
2. Runtime: `_js_is_frozen(value)`: a primitive → `True`; a `_JsObject` → its `_js_frozen`; a `dict`/`list` →
   `id(value) in _JS_FROZEN`; anything else raises outside the subset. Add `("Object", "isFrozen", "_js_is_frozen", 1, 1, Ret::Bool)`
   to `STATIC_CALLS`.
3. Runtime write guards: `_js_put`, `_js_delete`, `_js_object_assign` (target), and `_js_m_push` / `_js_m_pop` /
   `_js_m_splice` / `_js_m_unshift` / `_js_m_reverse` / `_js_m_sort` / `_js_m_copyWithin` on a recorded value raise
   `_JsTypeError` with Node's message: a property write `Cannot assign to read only property '<key>' of object '<shape>'`
   when the key exists, else `Cannot add property <key>, object is not extensible`; `Object.assign` and array
   mutators the same (`Cannot add property 1, object is not extensible` for `push` onto `[1]`). Check each message
   against `node -e` before pinning it in a test; extend the fixture only with cases whose messages you verified.
   Guard with `if _JS_FROZEN and id(obj) in _JS_FROZEN:` so programs that never freeze pay one truthiness test.
4. The compiler's inline fast-path writes and mutations must be guarded too (orchestrator ruling, 2026-12-18:
   crabpot answers exactly as Node or refuses, so an unguarded fast path is not allowed as a known limit). Every
   inline write or mutation the compiler emits on a value proven a dict or a list (`d[k] = v`, `xs[i] = v`, an inline
   `append`/`pop`/augmented assignment, a `del`) is preceded by the guard `_JS_FROZEN and _js_frozen_write(obj, key)`.
   `_js_frozen_write` raises the same `_JsTypeError` the runtime helpers raise and returns `False` otherwise, so a
   program that never freezes pays one truthiness test per write. Add a fixture case for each fast-path shape
   (a property write, an index write, an inline push, a compound assignment) on a frozen value: each must throw the
   Node TypeError. Do not add a Known limit for this.
5. If `module-level Object.freeze({...})` or a module-level call to a local function (the fixture's `deepFreeze`)
   is refused for a reason other than this task, apply the fixture rule from Conventions.

Verify: `CRABPOT_PYTHON=python3.15 cargo test --locked --test b3_freeze` then the gates.

## T3 — `at`, `findIndex`, `flat` [haiku]
Serves: R2.3. Files: `src/lower.rs`, `python/crabpot/runtime.py`, `tests/b3_array_methods.rs`.

Failing test: Conventions shape, fixture `t03_array_methods`, id `t03`. Node:
`[10,30,null,null,20,"c",null,1,-1,2,[1,2,3,[4]],[1,2,3,[4]],0]`. Red: `unsupported builtin method .at`.

Implementation (verified at plan time):
1. `src/lower.rs`, table `METHODS`, replace the closing lines
   ```rust
       ("toExponential", 0, 0, None, Ret::Str),
   ];
   ```
   with
   ```rust
       ("toExponential", 0, 0, None, Ret::Str),
       // ADLC B3 (#27): `at` (arrays and strings), `findIndex`, `flat`.
       ("at", 0, 1, None, Ret::Any),
       ("findIndex", 1, 1, Some(0), Ret::Num),
       ("flat", 0, 1, None, Ret::List),
   ];
   ```
2. `python/crabpot/runtime.py`, immediately before `def _js_m_push(receiver, *items):` add:
   ```python
   def _js_m_at(receiver, index=_JS_UNDEFINED):
       """ADLC B3 (#27): `xs.at(i)` / `s.at(i)`: ToIntegerOrInfinity(i), a negative index counted
       from the end; out of range is `undefined`. A string answers its UTF-16 code unit there."""
       if isinstance(receiver, str):
           items = receiver if receiver.isascii() else _js_code_units(receiver)
       elif isinstance(receiver, list):
           items = receiver
       else:
           raise _js_outside("at", receiver)
       k = _js_to_integer(index)
       if k < 0:
           k += len(items)
       if not 0 <= k < len(items):
           return _JS_UNDEFINED
       return items[int(k)]


   def _js_m_findIndex(receiver, callback):
       """ADLC B3 (#27): `.findIndex(cb)`: the first index whose `cb(item, index, a)` is truthy, else
       -1."""
       items = _js_array("findIndex", receiver)
       for index, item in enumerate(items):
           if _js_truthy(callback(item, index, items)):
               return index
       return -1


   def _js_m_flat(receiver, depth=_JS_UNDEFINED):
       """ADLC B3 (#27): `.flat(depth)`: `depth` (default 1, ToIntegerOrInfinity) levels of nested
       arrays spread into one new array; anything else is kept as it is."""
       items = _js_array("flat", receiver)
       levels = 1 if depth is _JS_UNDEFINED else _js_to_integer(depth)
       out = []

       def spread(values, level):
           for value in values:
               if level > 0 and isinstance(value, list):
                   if type(value) is _JS_HOLEY_CLASS:
                       _js_no_holes(".flat()", value)
                   spread(value, level - 1)
               else:
                   out.append(value)

       spread(items, levels)
       return out


   ```

Verify: `CRABPOT_PYTHON=python3.15 cargo test --locked --test b3_array_methods` then the gates.

## T4 — a data property named like a builtin method, read as a value [sonnet]
Serves: R2.4. Files: `src/lower.rs`, `tests/b3_member_data.rs` (+ an existing test if it asserts the old refusal).

Failing test: Conventions shape, `t04_member_data`, id `t04`. Node:
`[["2026-12-18T00:00:00Z",1,"2026-12-19T00:00:00Z",2],"x"]`. Red: `unsupported method .at read as a value`.

Implementation: in `src/lower.rs` the member-read arm that ends
`let construct = method_as_value(m.property.name.as_str()); return self.refuse(m.span, construct);` (≈6840–6851)
refuses any name in `JS_METHOD_NAMES`/`METHODS`. Change it so that when the name is **not** a method of a compiled
or adapter class (`self.ctx.class_methods` / `self.ctx.read_methods` / `self.imported_methods`, as
`is_method_name` consults them) the read lowers through the general property read (`_js_get(obj, "<name>")`, the
same code an unknown property gets). The runtime already raises `_js_method_value` when that name is read off a
list, string, Map, Set, RegExp or number, so an array's `xs.at` read as a value is still refused, at run time.
Keep the compile-time refusal for compiled-class method names. Do the same in the two other `method_as_value`
sites (≈6989, ≈7427/7438) only if the fixture needs them. Add to the test file a second `#[test]` that compiles
`export function f(xs: number[]): unknown { return xs.at; }` and asserts via `b3_support::try_run` that Python fails
with `reading the method 'at' as a value is outside the subset` in stderr (write the module's probe as
`export function probe(): string { return JSON.stringify(f([1]) === undefined); }` in the same source).

Verify: `CRABPOT_PYTHON=python3.15 cargo test --locked --test b3_member_data` then the gates.

## T5 — calling a function held in a property [sonnet]
Serves: R2.5. Files: `src/lower.rs`, `python/crabpot/runtime.py`, `tests/b3_field_call.rs`.

Failing test: Conventions shape, `t05_field_call`, id `t05`. Node:
`[[4,"n=1",10],["2",3],"TypeError:o.f is not a function","TypeError:Cannot read properties of undefined (reading 'g')"]`.
Red: `unsupported builtin method .tieBreaker`.

Implementation:
1. Runtime, after `_js_dispatch`:
   ```python
   def _js_call_member(receiver, key, text, *args):
       """ADLC B3 (#27): `receiver.key(...args)` where `key` is neither a builtin method nor a method
       a compiled class declares: the property's value (a plain object's own key, a class
       instance's field), called with the arguments. No `this` is passed: the subset has no
       function that reads one (object methods using `this` are refused). A nullish receiver is
       Node's TypeError for the read; a value that is not a function is Node's `<text> is not a
       function`; a compiled class called without `new` is outside the subset."""
       if receiver is None or receiver is _JS_UNDEFINED:
           raise _JsTypeError(f"Cannot read properties of {_js_str(receiver)} (reading '{key}')")
       fn = _js_get(receiver, key)
       if isinstance(fn, type):
           raise TypeError(f"crabpot: calling the class {key!r} without new is outside the subset")
       if _js_typeof(fn) != "function":
           raise _JsTypeError(f"{text} is not a function")
       return fn(*args)
   ```
2. `src/lower.rs`, in the method-call lowering, the `let Some(&(_, min, max, callback, ret)) = builtin else { ... }`
   block (≈10074–10095): when `class_method` is false, instead of refusing with `builtin method .{method}`, lower to
   `_js_call_member(<receiver>, "<method>", "<text>", <args>)` (`Ret::Any`). `<text>` is V8's rendering of the
   callee: the member chain with TS wrappers (`as`, `!`, `satisfies`, type arguments) and parentheses removed,
   identifiers, `this` and non-computed members joined by `.` (`this.options.tieBreaker`, `o.f`); any other
   receiver renders as `(intermediate value)`. Use `py_str` for both strings. Evaluate the receiver once and the
   arguments after it, left to right (the helper's argument order does this).
3. A method name that *is* a builtin (`map`, `get`, ...) keeps its builtin lowering, and a name in `JS_METHOD_NAMES`
   that `METHODS` does not implement (`s.trimEnd()`) keeps its compile-time refusal (`tests/refusals.rs` asserts it):
   `_js_call_member` is only for names in neither list.

Verify: `CRABPOT_PYTHON=python3.15 cargo test --locked --test b3_field_call` then the gates.

## T6 — optional call [sonnet]
Serves: R2.6. Files: `src/lower.rs`, `python/crabpot/runtime.py`, `tests/b3_optional_call.rs`. Needs T5.

Failing test: Conventions shape, `t06_optional_call`, id `t06`. Node:
`[["x:1",2],[null,null],[null,null],["a"],"none",2,["g"]]`. Red: `unsupported optional call`. Then update
`tests/optional_chain.rs::the_rest_stays_refused`: its first case (`o.m?.()`) now compiles — replace it with
`export function f(o: { m?: () => number }): unknown { return o.m?.call(o); }` asserting `unsupported` (check the
exact diagnostic and pin it).

Implementation: lower the call link of an optional chain inside the existing `_js_opt_then(object, lambda p: rest)`
machinery (≈7480–7495 and ≈9634): `X?.(args)` evaluates `X` once; nullish → `undefined` without evaluating the
arguments; otherwise call it through
```python
def _js_call_value(fn, text, *args):
    """ADLC B3 (#27): `fn(...args)` for a value read at run time (an optional call's callee): Node's
    `<text> is not a function` unless it is one; a compiled class called without `new` is outside
    the subset."""
    if isinstance(fn, type):
        raise TypeError("crabpot: calling a class without new is outside the subset")
    if _js_typeof(fn) != "function":
        raise _JsTypeError(f"{text} is not a function")
    return fn(*args)
```
For `recv.key?.(args)` the callee value is `_js_get(recv, "key")` (or the `p` of an enclosing link); for a bare
`f?.(args)`, `f` a local, it is `f`. Arguments go inside the lambda so a short circuit never evaluates them
(`calls` in the fixture proves it). Keep refusing an optional call of a builtin method name (`xs.map?.(...)`) and
any optional call whose argument would need a statement.

Verify: `CRABPOT_PYTHON=python3.15 cargo test --locked --test b3_optional_call --test optional_chain` then the gates.

## T7 — object-literal method shorthand [sonnet]
Serves: R2.7. Files: `src/lower.rs`, `tests/b3_object_method.rs`. Needs T5 (calls go through `_js_call_member`).

Failing test: Conventions shape, `t07_object_method`, id `t07`. Node:
`["low",["t:1<3"],[],"any",["t1"],["u5"]]`. Red: `unsupported object method or accessor`.

Implementation: in `fn object` (≈7753), a property with `p.method && p.kind == PropertyKind::Init` whose value is a
plain (not async, not generator) function whose body names no `this`, `super`, `arguments` or `new.target` lowers
exactly as the property `name: (params) => { body }` would (the arrow-as-value path: inside a function a nested
`def`, at module level a module-level `def`). With `this`/`super`/`arguments` the shorthand stays refused with a new
diagnostic `object method that uses this, super or arguments`; getters, setters, async and generator methods keep
`object method or accessor`. Add a second `#[test]` asserting the `this` refusal on
`export const o = { n: 1, get(): number { return this.n; } };`.

Verify: `CRABPOT_PYTHON=python3.15 cargo test --locked --test b3_object_method` then the gates.

## T8 — computed property keys [sonnet]
Serves: R2.8. Files: `src/lower.rs`, `python/crabpot/runtime.py`, `tests/b3_computed_key.rs`. Then
`scripts/check-portable-dependency.py`: its `REFUSALS["dynamic"]` case (`{[key]: value}`) compiles now — replace it
with a still-refused construct (`{ get [key]() { return value; } }`, diagnostic `object method or accessor`).

Failing test: Conventions shape, `t08_computed_key`, id `t08`. Node:
`[{"7":"seven","a":1,"item-1":{"done":true},"item-1-b":2},["0","2","z","1.5"],{"0":"zero","2":"two","z":1,"1.5":"x"}]`.
Red: `unsupported computed property key`.

Implementation: in `fn object`, a computed key evaluates its expression in source order (between the properties
around it) and lowers to a dict entry keyed by
```python
def _js_property_key(key):
    """ADLC B3 (#27): ToPropertyKey of a computed key: a string as it is; a number, boolean, null,
    undefined or BigInt as `String(key)` (so `-0` is "0" and 1.5 is "1.5"); an object or array,
    whose key is its `toString()`, is outside the subset."""
    if type(key) is str:
        return key
    if _js_is_primitive_key(key):
        return _js_str(key)
    raise TypeError("crabpot: a computed property key that is not a primitive is outside the subset")
```
A literal key that is a string or number (`[2]`, `["k"]`) may be folded at compile time to the same string. Integer-
like keys must then read back in JS order (array indices ascending, first) through `Object.keys`, `JSON.stringify`
and spread; the runtime's `_js_own_keys` already orders a dict's digit keys — confirm the fixture passes and that no
fast path (`_js_object_entries`' `not any(map(str.isdigit, value))` test, J90-P3 proven shapes) assumes a literal
object never holds a digit key. If a proven-shape fact is recorded for object literals, record none for an object
with a computed key.

Verify: `CRABPOT_PYTHON=python3.15 cargo test --locked --test b3_computed_key` then the gates.

## T9 — functions defined inside a loop [sonnet]
Serves: R2.9. Files: `src/lower.rs`, `tests/b3_loop_closure.rs`.

Failing test: Conventions shape, `t09_loop_closure`, id `t09`. Node:
`[["a!,A!","b!,B!"],["a/A/2","b/B/2","k0","k10"]]`. Red: `unsupported function defined inside a loop`.

Implementation: `nested_def_with` (≈12521) refuses whenever `self.breaks` holds a loop. JS gives each iteration its
own `let`/`const` bindings; a Python `def` captures cells shared across iterations. Lower instead by binding, at
`def` time, every **loop-scoped** binding the function reads as a keyword-only default after `*_`, the mechanism
`lambda_binds` already uses for generator variables (`def cb(x=_JS_UNDEFINED, *_, id=id, tag=tag):`). Loop-scoped
means declared with `let`/`const` in a for-of/for-in head or anywhere in the loop body (at any block depth inside
the iteration, outside the function itself). Refuse, with the old diagnostic plus a reason, when the function:
- assigns a loop-scoped binding (it would need the JS cell);
- reads a loop-scoped `let` that is assigned anywhere after its declaration (the closure would see the update in JS);
- reads a loop-scoped binding declared after the function in the iteration (TDZ in JS);
- reads a `for (let ...; ...; ...)` head binding (copied per iteration in JS).
Bindings declared outside the loop are shared in both languages and are captured as today. The same rule applies to
a block-bodied arrow passed as a callback inside a loop (the hoisted-arrow path) and to expression arrows lowered
as `lambda` inside a loop (add the keyword-only defaults to the lambda).

Verify: `CRABPOT_PYTHON=python3.15 cargo test --locked --test b3_loop_closure` then the gates.

## T10 — `++` / `--` / compound assignment on a property chain [sonnet]
Serves: R2.10. Files: `src/lower.rs`, `python/crabpot/runtime.py`, `tests/b3_prop_update.rs` (+ `tests/` cases that
assert the old refusals, switched to a computed-receiver form such as `f().n++`, which stays refused).

Failing test: Conventions shape, `t10_prop_update`, id `t10`. Node:
`[{"rounds":1,"hits":{"caps":8,"concurrency":1},"label":"x"},["p","q","r"],3,1,1,6,{"rounds":2,"hits":{"caps":5,"concurrency":0},"label":"r23"}]`.
Red: `unsupported compound assignment to a property of anything but a local`.

Implementation: a **pure chain** is an identifier (local or module binding), `this`, or a non-optional static member
of a pure chain (`this.m.hits`, `metrics.hits`). Reading one has no side effect in the subset (no getters), so it may
be evaluated twice.
1. Compound `chain.k op= v` (the arm at ≈6000–6080 that requires a local receiver): accept a pure-chain receiver and
   emit the same read-combine-put the local case emits, with the receiver lowered from the chain.
2. `chain.k++` / `--` / `++chain.k` / `--chain.k` as a statement (`update_stmt`, ≈4366): emit the put of `_js_inc` /
   `_js_dec` of the read, as the local-object case would.
3. As a value (`update_expr`, the diagnostic `update expression (++/--) used as a value ...`): emit
   ```python
   def _js_prop_update(obj, key, delta, prefix):
       """ADLC B3 (#27): `o.k++` / `o.k--` / `++o.k` / `--o.k` as a value: the old value read once,
       ToNumeric'd, plus `delta` (1 or -1), written back with `_js_put`; the answer is the new
       value when `prefix`, else the old one as a number (`"5"` answers 5)."""
       old = _js_get(obj, key)
       if isinstance(old, _JsBigInt):
           raise TypeError("crabpot: ++/-- on a BigInt is outside the subset")
       old = _js_num(_js_to_number(_js_to_primitive(old)))
       new = _js_num(old + delta)
       _js_put(obj, key, new)
       return new if prefix else old
   ```
   as `_js_prop_update(<receiver>, "<k>", 1 or -1, True or False)`. Python evaluates call arguments left to right,
   so `frame.items[frame.next++]` reads `frame.items` first, as JS does.
4. A computed or call receiver (`a[i].k++`, `f().k += 1`) stays refused.

Verify: `CRABPOT_PYTHON=python3.15 cargo test --locked --test b3_prop_update` then the gates.

## T11 — assignment used as a value [sonnet]
Serves: R2.11. Files: `src/lower.rs`, `tests/b3_assign_expr.rs`.

Failing test: Conventions shape, `t11_assign_expr`, id `t11`. Node:
`[[false,1,1],["w"],[["a",{"n":2}],["b",{"n":1}]],5,10,"both","fallbackboth"]`. Red:
`unsupported assignment inside an expression`.

Implementation (`Expression::AssignmentExpression` arm, ≈7397): when the target is an identifier bound in the
current Python function scope (a local of the enclosing `def`, or a parameter of the innermost `lambda` when the
expression sits in that lambda's body), lower with an assignment expression:
- `x = e` → `(x := e)`;
- `x ??= e` → `(x if not _js_is_nullish(x) else (x := e))`;
- `x ||= e` → `(x if _js_truthy(x) else (x := e))`;
- `x &&= e` → `((x := e) if _js_truthy(x) else x)`;
- other compound operators (`x += e`) as `(x := <the statement form's combined value>)`.
Drop every narrowed fact of `x` after the expression (the facts system must not assume its old type). Refuse when the
walrus would bind the wrong scope: inside a comprehension or generator, inside a lambda for a name that is not that
lambda's own parameter, at module level inside a function (`global`), or for a name a nested `def` would need as
`nonlocal` unless that machinery already declares it (check `nonlocal` emission covers walrus targets; add it if
not). Keep refusing destructuring and member targets here (member targets are T10's statement forms).

Verify: `CRABPOT_PYTHON=python3.15 cargo test --locked --test b3_assign_expr` then the gates.

## T12 — object rest in destructuring declarations [sonnet]
Serves: R2.12. Files: `src/lower.rs`, `python/crabpot/runtime.py`, `tests/b3_object_rest.rs`.

Failing test: Conventions shape, `t12_object_rest`, id `t12`. Node:
`[{"id":"a","stage":"s1","role":"dev"},{"id":"a","estimate":3},{"id":"a","stage":"s1","estimate":3,"role":"dev"},false,["id","stage","role"],{"id":"b","stage":"s2"}]`.
Red: `unsupported object destructuring with a rest element or nothing to bind`.

Implementation: in the object-pattern declaration lowering (≈12757), allow `o.rest` (a plain identifier) and an empty
property list with a rest. After the named properties are read (in order), bind the rest:
```python
def _js_object_rest(value, taken):
    """ADLC B3 (#27): the `...rest` of an object pattern: a new plain object holding the own
    enumerable properties of `value` whose keys the pattern did not name, in `Object.keys` order."""
    if value is None or value is _JS_UNDEFINED:
        raise _JsTypeError(f"Cannot destructure '{_js_str(value)}' as it is {_js_str(value)}.")
    return {key: _js_get(value, key) for key in _js_own_property_names(value) if key not in taken}
```
`taken` is a tuple of the statically named keys (a computed key in the same pattern stays refused). Read the source
once into a temporary when it is not pure, as the existing code does.

Verify: `CRABPOT_PYTHON=python3.15 cargo test --locked --test b3_object_rest` then the gates.

## T13 — destructuring parameters [sonnet]
Serves: R2.13. Files: `src/lower.rs`, `tests/b3_pattern_params.rs`. Needs T12.

Failing test: Conventions shape, `t13_pattern_params`, id `t13`. Node:
`[["x:2","y:1"],{"claim":"c","source":{"path":"p","lines":[1,2]}},false,{"claim":"d"},5]`.
Red: `unsupported destructuring parameter`.

Implementation: `params` (≈3214) and the hoisted block-bodied callback path refuse any pattern. Lower a pattern
parameter as a positional temporary (`_js_argN`, as `callback` already does for array patterns at ≈8403) and bind
the pattern at the top of the body with the declaration lowering (`const <pattern> = _js_argN;` — object patterns
including T12's rest, array patterns through the existing `_js_destructure`). For an expression-bodied arrow lowered
as a `lambda` (or a module-level `def` for an arrow constant), wrap: `lambda _js_arg0: (lambda source, rest: <body>)(_js_get(_js_arg0, "source"), _js_object_rest(_js_arg0, ("source",)))`
— or, simpler and acceptable, lower such an arrow as a `def` with the binding statements. Defaults inside parameter
patterns stay refused.

Verify: `CRABPOT_PYTHON=python3.15 cargo test --locked --test b3_pattern_params` then the gates.

## T14 — rest parameters and spread arguments [sonnet]
Serves: R2.14. Files: `src/lower.rs`, `python/crabpot/runtime.py`, `tests/b3_rest_params.rs`.

Failing test: Conventions shape, `t14_rest_params`, id `t14`. Node:
`[true,true,false,"\"x\" lacks \"a\" or \"b\"","ok 1",0,3,3,"ok 2"]`. Red: `unsupported rest parameter`.

Implementation:
1. `...name` (a plain identifier) as the last parameter of a function, method or arrow: Python `*name`, then
   `name = list(name)` as the body's first statement (a JS array, so `type(name) is list` fast paths apply); the
   binding's fact is "list". In a `lambda`, wrap the body: `lambda a, *name: (lambda name: <body>)(list(name))`.
2. A spread argument `f(a, ...xs)` to a compiled function (not a builtin method — those keep `spread_list`
   handling): `f(a, *_js_spread_args(xs))` with
   ```python
   def _js_spread_args(value):
       """ADLC B3 (#27): the arguments `f(...value)` passes: an array's elements (a hole as
       `undefined`), a string's code points, a Map's `[key, value]` entries, a Set's items; anything
       else is Node's TypeError."""
       if type(value) is list or isinstance(value, (list, _JsMap, _JsSet)):
           return list(value)
       if isinstance(value, str):
           return list(value)
       raise _JsTypeError("Spread syntax requires ...iterable[Symbol.iterator] to be a function")
   ```
   (a Python `str` iterates code points, as JS strings do). Check that message against
   `node -e 'function f(){} f(...1)'` and use Node's exact text.
3. The arity rules stay: a compiled function still accepts the number of positional arguments it did before plus
   the rest.

Verify: `CRABPOT_PYTHON=python3.15 cargo test --locked --test b3_rest_params` then the gates.

## T15 — block case bodies and the last clause [sonnet]
Serves: R2.15. Files: `src/lower.rs`, `tests/b3_switch_block.rs`.

Failing test: Conventions shape, `t15_switch_block`, id `t15`. Node:
`[["plain"],["big 2"],[],["empty"],["n1"],["other"]]`. Red: `unsupported switch case that falls through`.

Implementation: `case_body` (≈12917) accepts a body ending in an unlabelled `break` or one that `ends_in_exit`.
Also accept: (a) a body that is exactly one block statement whose own statements end in `break` or exit — lower the
block's statements (in their own block scope) as the case body, dropping its trailing `break`; (b) the **last**
clause of the switch whatever its ending (running off the end leaves the switch, as `break` does). A non-last clause
that falls through stays refused.

Verify: `CRABPOT_PYTHON=python3.15 cargo test --locked --test b3_switch_block` then the gates.

## T16 — the comma operator [sonnet]
Serves: R2.16. Files: `src/lower.rs`, `tests/b3_comma.rs`. Needs T11 (the fixture assigns in a sequence).

Failing test: Conventions shape, `t16_comma`, id `t16`. Node: `[1,"review",false,"plain",false,2,2,1,"c","s"]`.
Red: `unsupported comma operator`.

Implementation: `Expression::SequenceExpression` in a value position lowers to `(e1, e2, ..., en)[-1]` (Python
evaluates a tuple's elements left to right; the last is the value). As an expression statement, emit each element as
its own statement. Facts: only the last element's fact is the expression's.

Verify: `CRABPOT_PYTHON=python3.15 cargo test --locked --test b3_comma` then the gates.

## T17 — `do ... while` [sonnet]
Serves: R2.17. Files: `src/lower.rs`, `tests/b3_do_while.rs`.

Failing test: Conventions shape, `t17_do_while`, id `t17`. Node:
`["resolved@0","move@2","resolved@0","none",6,1]`. Red: `unsupported do-while`.

Implementation: `do S while (c)` → `while True:` / `S` / `if not _js_truthy(c): break` (use the same truthiness
lowering a `while` test uses). Refuse when the body holds a `continue` that targets this loop (unlabelled and not
inside an inner loop, or labelled with this loop's label): JS's `continue` runs the test, Python's would skip it.
The loop pushes `BreakTarget::Loop` like other loops (so T9's rules apply inside it).

Verify: `CRABPOT_PYTHON=python3.15 cargo test --locked --test b3_do_while` then the gates.

## T18 — statements before `super(...)` in an Error subclass [sonnet]
Serves: R2.18. Files: `src/lower.rs`, `tests/b3_error_prologue.rs`.

Failing test: Conventions shape, `t18_error_prologue`, id `t18`. Node:
`[true,true,"WorkflowError","id is bad","BAD-ID","pass a good id",["a"],true,"WorkflowError: fix must not be empty"]`.
Red: `unsupported constructor in a class that extends Error whose first statement is not super(...)`.

Implementation (≈12096): accept a constructor whose statements before the one top-level `super(...)` call
expression statement name neither `this` nor `super` (walk them; nested functions included). Lower those statements
first, then the existing opening (`super` call), then the rest. A `super(...)` anywhere else (nested in a block, a
second call, inside an expression) stays refused with today's diagnostics; so does a prologue reading `this`.

Verify: `CRABPOT_PYTHON=python3.15 cargo test --locked --test b3_error_prologue` then the gates.

## T19 — `WeakMap` and `WeakSet` [sonnet]
Serves: R2.19. Files: `src/lower.rs`, `python/crabpot/runtime.py`, `tests/b3_weak.rs`.

Failing test: Conventions shape, `t19_weak`, id `t19`. Node:
`[1,2,1,true,false,true,false,true,true,true,false,false,true,false,"TypeError:Invalid value used as weak map key","TypeError:Invalid value used in weak set",false,false]`.
Red: `unsupported new WeakMap`.

Implementation:
1. Runtime, after `class _JsSet`:
   ```python
   def _js_weak_key(key):
       """ADLC B3 (#27): a value JS lets be a weak key: an object, array, Map, Set, class instance or
       function (never a primitive)."""
       return isinstance(key, (dict, list, _JsMap, _JsSet, _JS_OBJECT_CLASS)) or callable(key)


   class _JsWeakMap:
       """ADLC B3 (#27): `WeakMap`, keyed by identity. A `dict` or `list` cannot be held weakly in
       Python, so each key stays alive while it is in the map (its `id` stays unique); what JS lets
       the collector drop is never observable through the subset (no size, no iteration)."""

       __slots__ = ("_entries",)

       def __init__(self):
           self._entries = {}

       def get(self, key):
           hit = self._entries.get(id(key)) if _js_weak_key(key) else None
           return _JS_UNDEFINED if hit is None else hit[1]

       def set(self, key, value):
           if not _js_weak_key(key):
               raise _JsTypeError("Invalid value used as weak map key")
           self._entries[id(key)] = (key, value)
           return self

       def has(self, key):
           return _js_weak_key(key) and id(key) in self._entries

       def delete(self, key):
           return _js_weak_key(key) and self._entries.pop(id(key), None) is not None


   class _JsWeakSet:
       """ADLC B3 (#27): `WeakSet`, by identity, its items kept alive as `_JsWeakMap`'s keys are."""

       __slots__ = ("_items",)

       def __init__(self):
           self._items = {}

       def add(self, item):
           if not _js_weak_key(item):
               raise _JsTypeError("Invalid value used in weak set")
           self._items[id(item)] = item
           return self

       def has(self, item):
           return _js_weak_key(item) and id(item) in self._items

       def delete(self, item):
           return _js_weak_key(item) and self._items.pop(id(item), None) is not None
   ```
   In `_js_m_get`, `_js_m_set`, `_js_m_has`, `_js_m_delete`, `_js_m_add`, before the final `raise _js_outside(...)`,
   dispatch `_JsWeakMap` / `_JsWeakSet` receivers to their method of that name (`get`/`set` on a WeakMap only,
   `add` on a WeakSet only; `has`/`delete` on both). `_js_typeof` of either is `"object"`; `_js_json` of either is
   `{}` (check what `_js_json` does with an unknown object and match Node's `"{}"`).
2. `src/lower.rs` `new_expr`: `new WeakMap()` / `new WeakSet()` with no arguments (the builtin, not a local or
   class) lower to `_JsWeakMap()` / `_JsWeakSet()`; with arguments, refuse `WeakMap with entries`.

Verify: `CRABPOT_PYTHON=python3.15 cargo test --locked --test b3_weak` then the gates.

## T20 — `Math.round` and `Date.parse` [haiku]
Serves: R2.20. Files: `src/lower.rs`, `python/crabpot/runtime.py`, `tests/b3_round_parse.rs`, `tests/refusals.rs`,
`scripts/check-portable-dependency.py`.

Failing test: Conventions shape, `t20_round_parse`, id `t20`. Node:
`[1,2,3,0,-1,-2,0,4503599627370496,-4503599627370495,2,-3,1e+300,true,true,true,1797552000000,1797589230000,1797589230500,1797589230123,1797564000000,1767225600000,1769904000000,1677628800000,1772496000000,null,null,1797638400000,null,8640000000000000,null,-62198755200000,-8640000000000000,1797675570000,-1]`.
Red: `unsupported builtin call Math.round`.

Implementation (verified at plan time against Node on 42 values, test green, fmt/clippy clean):
1. `src/lower.rs` `STATIC_CALLS`, after `("Math", "trunc", "_js_trunc", 1, 1, Ret::Num),` add:
   ```rust
       // ADLC B3 (#27): `Math.round`, and `Date.parse` of an ISO date-time string.
       ("Math", "round", "_js_round", 1, 1, Ret::Num),
       ("Date", "parse", "_js_date_parse", 1, 1, Ret::Num),
   ```
2. `python/crabpot/runtime.py`, immediately before `def _js_number_is_finite(value):` add:
   ```python
   def _js_round(value):
       """`Math.round`: ToNumber, then the nearest integer, a tie toward +Infinity; NaN, the
       infinities and the sign of a zero kept, so `Math.round(-0.4)` is -0 (ECMA-262 21.3.2.28)."""
       if type(value) is int and _JS_SAFE_MIN <= value <= _JS_SAFE_MAX:
           return value
       if type(value) is not float:
           value = _js_math_arg(value)
       if type(value) is int or value != value or value in (_js_math.inf, -_js_math.inf):
           return value
       if -0.5 <= value < 0 or (value == 0 and _js_math.copysign(1.0, value) < 0):
           return -0.0
       whole = _js_math.floor(value)
       if value - whole >= 0.5:
           whole += 1
       return _js_double_out(float(whole))


   _JS_DATE_ISO = _js_re.compile(
       r"([+-]\d{6}|\d{4})(?:-(\d{2})(?:-(\d{2}))?)?"
       r"(?:T(\d{2}):(\d{2})(?::(\d{2})(?:\.(\d{1,9}))?)?(Z|[+-]\d{2}:\d{2})?)?\Z"
   )


   def _js_date_parse(text):
       """`Date.parse(text)` for ECMA-262's Date Time String Format (21.4.1.32): a date-only form is
       UTC; a date-time form needs `Z` or an offset, since without one JS reads local time, which the
       subset does not model. A day up to 31 runs into the next month, as V8 lets it; a value out
       of range is NaN. Any other string (V8's implementation-defined fallback formats) is refused
       at run time, never guessed."""
       if not isinstance(text, str):
           raise TypeError("crabpot: Date.parse of anything but a string is outside the subset")
       m = _JS_DATE_ISO.match(text)
       if m is None:
           raise TypeError(
               f"crabpot: Date.parse of {text!r}, not an ISO date-time string, is outside the subset"
           )
       year_s, month, day, hour, minute, second, frac, zone = m.groups()
       if hour is not None and zone is None:
           raise TypeError(
               "crabpot: Date.parse of a local date-time (no Z or offset) is outside the subset"
           )
       if year_s == "-000000":
           return _js_math.nan
       year = int(year_s)
       month = int(month or 1)
       day = int(day or 1)
       hour = int(hour or 0)
       minute = int(minute or 0)
       second = int(second or 0)
       ms = int((frac or "0")[:3].ljust(3, "0"))
       if not (1 <= month <= 12 and minute <= 59 and second <= 59):
           return _js_math.nan
       if hour > 24 or (hour == 24 and (minute or second or ms)):
           return _js_math.nan
       if not 1 <= day <= 31:
           # V8 takes any day up to 31 and lets it run into the next month (`2023-02-29` is March 1).
           return _js_math.nan
       # Days from 1970-01-01 to `year-month-day` (proleptic Gregorian, any sign of year).
       y = year - (month <= 2)
       era = y // 400
       yoe = y - era * 400
       doy = (153 * (month + (-3 if month > 2 else 9)) + 2) // 5 + day - 1
       doe = yoe * 365 + yoe // 4 - yoe // 100 + doy
       days = era * 146097 + doe - 719468
       t = ((days * 24 + hour) * 60 + minute) * 60000 + second * 1000 + ms
       if zone not in (None, "Z"):
           sign = 1 if zone[0] == "+" else -1
           oh, om = int(zone[1:3]), int(zone[4:6])
           if oh > 23 or om > 59:
               return _js_math.nan
           t -= sign * (oh * 60 + om) * 60000
       if abs(t) > 8.64e15:
           return _js_math.nan
       return t


   ```
3. `tests/refusals.rs::unsupported_builtin_calls`: replace the `Math.round(1.5)` case with
   `"export function f(): number {\n  return Math.log(1.5);\n}\n"` →
   `"t.ts:2:10: unsupported builtin call Math.log: Math.log(1.5)"`.
4. `scripts/check-portable-dependency.py` `REFUSALS["round"]`: use `Math.log(x)` and diagnostic `"Math.log"`.
5. Add a second `#[test]` asserting with `b3_support::try_run` that a probe returning `String(Date.parse("Dec 18 2026"))`
   fails in Python with `not an ISO date-time string` and one with `"2026-12-18T10:00"` fails with `local date-time`.

Verify: `CRABPOT_PYTHON=python3.15 cargo test --locked --test b3_round_parse --test refusals` then the gates.

## T21 — `localeCompare` (owner ruling) [haiku]
Serves: R2.21. Files: `src/lower.rs`, `python/crabpot/runtime.py`, `tests/b3_locale_compare.rs`.

Failing test: Conventions shape, `t21_locale_compare`, id `t21`. Node:
`[[""," ","_x","-x","~","$","0","9","a","A","a b","a_b","a-b","ab","aB","Ab","AB","apple","b","B","x1","x10","x2","Zebra"],[-1,1,-1,0,-1,-1,0]]`.
Red: `unsupported builtin method .localeCompare`. Plan-time check: the Python below agrees with Node 26.13.0 on
36 384 pairs (all 128×128 single ASCII characters plus 20 000 random short strings, controls included).

Implementation (verified: test green, fmt/clippy clean):
1. `src/lower.rs` `METHODS`: before the closing `];` add (after T3's rows):
   ```rust
       // ADLC B3 (#27, owner ruling 2026-12-18): ASCII by ICU's root collation, other text refused at
       // run time; locales and options arguments are refused (max 1 argument).
       ("localeCompare", 1, 1, None, Ret::Num),
   ```
2. `python/crabpot/runtime.py`, immediately after the function `_js_string_receiver` (after its blank lines) add:
   ```python
   # ADLC B3 (#27, owner ruling 2026-12-18): ICU's root collation for ASCII, as Node 26.13.0's
   # default locale (`en-US`) answers it: C0 controls and DEL are ignorable; every other character
   # has the primary weight of its place below, a letter's upper case the same one as its lower case.
   _JS_COLLATION_ORDER: _Final = (
       "\t\n\x0b\x0c\r _-,;:!?.'\"()[]{}@*/\\&#%`^+<=>|~$0123456789abcdefghijklmnopqrstuvwxyz"
   )
   _JS_COLLATION_PRIMARY: _Final = {ch: i + 1 for i, ch in enumerate(_JS_COLLATION_ORDER)}
   _JS_COLLATION_PRIMARY.update(
       {ch.upper(): _JS_COLLATION_PRIMARY[ch] for ch in "abcdefghijklmnopqrstuvwxyz"}
   )


   def _js_m_localeCompare(receiver, that):
       """ADLC B3 (#27, owner ruling 2026-12-18): `s.localeCompare(t)` with no locales or options:
       -1, 0 or 1 by ICU's root collation, level by level: the primary weights of both strings
       (ignorables skipped), then the case of each letter (lower case first). A string outside ASCII
       is refused at run time: its order needs ICU's full tables, which the subset does not carry."""
       text = _js_string_receiver("localeCompare", receiver)
       other = that if isinstance(that, str) else _js_str(that)
       if not (text.isascii() and other.isascii()):
           raise TypeError("crabpot: localeCompare of text outside ASCII is outside the subset")
       primary = _JS_COLLATION_PRIMARY
       a = [primary[ch] for ch in text if ch in primary]
       b = [primary[ch] for ch in other if ch in primary]
       if a == b:
           a = [ch.isupper() for ch in text if ch in primary]
           b = [ch.isupper() for ch in other if ch in primary]
       if a == b:
           return 0
       return -1 if a < b else 1


   ```
3. Add a second `#[test]`: a probe returning `String("é".localeCompare("e"))` fails in Python (`try_run` → `Err`)
   with `localeCompare of text outside ASCII is outside the subset`; and `b3_support::refused` on
   `export function f(a: string): number { return a.localeCompare("b", "en"); }` with `argument count for .localeCompare`.

Verify: `CRABPOT_PYTHON=python3.15 cargo test --locked --test b3_locale_compare` then the gates.

## T22 — `structuredClone` (owner ruling) [sonnet]
Serves: R2.22. Files: `src/lower.rs`, `python/crabpot/runtime.py`, `tests/b3_structured_clone.rs`.

Failing test: Conventions shape, `t22_structured_clone`, id `t22`. Node:
`[false,true,true,false,false,true,true,true,"[\"a\"]",false,"[[\"k\",[1,2]]]","refused"]`.
Red: `unsupported global globalThis`.

Implementation:
1. Runtime (verified at plan time: cycles, shared references, Map keys, Set items, holes, refusals):
   ```python
   def _js_structured_clone(value):
       """ADLC B3 (#27, owner ruling 2026-12-18): `structuredClone(value)` over the subset's values: a
       primitive is itself; a plain object (`dict`), an array (`list`, holes kept), a `Map` and a `Set`
       are copied deeply, each source container copied once, so cycles and shared references keep
       their shape. A class instance, a function, or any other value is refused at run time (JS would
       throw a DataCloneError for a function and drop an instance's prototype)."""
       memo = {}

       def clone(v):
           if v is None or v is _JS_UNDEFINED or isinstance(v, (bool, int, float, str, _JsBigInt)):
               return v
           done = memo.get(id(v))
           if done is not None:
               return done
           kind = type(v)
           if kind is dict:
               out = memo[id(v)] = {}
               for key, item in v.items():
                   out[key] = clone(item)
               return out
           if kind is list:
               out = memo[id(v)] = []
               out.extend(clone(item) for item in v)
               return out
           if kind is _JS_HOLEY_CLASS:
               out = memo[id(v)] = _JS_HOLEY_CLASS.__new__(_JS_HOLEY_CLASS)
               list.__init__(out, (clone(item) for item in v))
               out._js_holes = v._js_holes
               out._js_hole_at = type(v._js_hole_at)(v._js_hole_at)
               return out
           if kind is _JsMap:
               out = memo[id(v)] = _JsMap()
               for key, item in v:
                   out.set(clone(key), clone(item))
               return out
           if kind is _JsSet:
               out = memo[id(v)] = _JsSet()
               for item in v:
                   out.add(clone(item))
               return out
           raise TypeError(
               f"crabpot: structuredClone of {_js_typeof(v) if callable(v) else type(v).__name__}"
               " is outside the subset"
           )

       return clone(value)
   ```
   Place it after `_js_holes_outside`/`_js_no_holes` (it needs `_JS_HOLEY_CLASS`, defined late in the file; a name
   read at call time is fine anywhere after the class).
2. `src/lower.rs`: `globalThis` (not a local) is accepted only as the object of `.structuredClone`:
   `globalThis.structuredClone(x)` and a bare `structuredClone(x)` (not a local, not imported) → `_js_structured_clone(x)`
   (one argument; an options argument is refused); `typeof globalThis.structuredClone` and `typeof structuredClone`
   → the string `"function"` (a constant, so `!== "function"` folds as the existing `typeof` lowering allows). Every
   other use of `globalThis` keeps `unsupported global globalThis`.
3. Second `#[test]`: a probe whose `structuredClone(new C())` (a compiled class) fails in Python with
   `structuredClone of C is outside the subset`.

Verify: `CRABPOT_PYTHON=python3.15 cargo test --locked --test b3_structured_clone` then the gates.

## T23 — `export { default as X } from`, and classes through re-exports [sonnet]
Serves: R2.23. Files: `src/lower.rs` (and `src/lib.rs` if the export tables live there), `tests/b3_reexport_default.rs`.

Failing test (multi-module):
```rust
//! ADLC B3 (#27), R2.23: `export { default as X } from`, and a class imported through it.
mod b3_support;

const ERR: &str = include_str!("fixtures/b3/t23_reexport_default/err.ts");
const FLOW: &str = include_str!("fixtures/b3/t23_reexport_default/flow.ts");
const INDEX: &str = include_str!("fixtures/b3/t23_reexport_default/index.ts");
const USE: &str = include_str!("fixtures/b3/t23_reexport_default/use.ts");
const NODE: &str = include_str!("fixtures/b3/t23_reexport_default/use.node.txt");

#[test]
fn answers_as_node() {
    let got = b3_support::run(
        "t23",
        &[
            ("src/err.ts", ERR),
            ("src/flow.ts", FLOW),
            ("src/index.ts", INDEX),
            ("src/use.ts", USE),
        ],
        "use",
    );
    assert_eq!(got, NODE);
}
```
Node (run through `tests/fixtures/b3_closure/node-hooks.mjs`, the sources use extensionless specifiers):
`[6,"1",true,true,"NEG","negative"]`. Red: `unsupported renamed re-export: default as Flow`.

Implementation: in `re_export` (≈11662), accept a renamed specifier whose local name is `default` (and, if cheap, any
rename `a as b`): look up the target module's `default` binding and export it under the new name — the export table
of the re-exporting module must list it, so `import { Flow } from "./index"` resolves (today "a name imported through
a re-export ... is refused as one the module does not export" for renamed ones). A **class** reached through a
re-export (renamed or not; cp6 refused this) must be usable with `new`, `instanceof`, `extends` and static calls,
exactly as a directly imported class: carry the class facts (`self.classes`, the class-method sets used by
`is_method_name`, error-class status for `instanceof`) through the re-export, chains and cycles included. Check that
`tests/export_star.rs` and `tests/default_export.rs` assertions about refused class re-exports are updated to what
remains refused (e.g., a re-exported name colliding with a local one).

Verify: `CRABPOT_PYTHON=python3.15 cargo test --locked --test b3_reexport_default --test export_star --test default_export`
then the gates.

---

## T23a — an object method whose comments name `this` [haiku]
Serves: R2.24. Files: `src/lower.rs`, `tests/b3_method_comment.rs`, `tests/b3_object_method.rs`. Needs T7.
Found by B3-RM: the only refusal left in the 83-file closure (`docs/adlc/b3-wave2-refusals.txt`). The R2.7 check
`names_receiver` scans the method's source text, comments included, so a method whose body has a comment with the
word `this` in it ("so this match never fires") is refused although its code names no receiver.

Failing test (`tests/b3_method_comment.rs`, complete):
```rust
//! ADLC B3 (#27), R2.24: an object-literal method whose comments name `this`, `super`,
//! `arguments` or `new.target`.
mod b3_support;

const SOURCE: &str = include_str!("fixtures/b3/t23a_method_comment.ts");
const NODE: &str = include_str!("fixtures/b3/t23a_method_comment.node.txt");

#[test]
fn answers_as_node() {
    let got = b3_support::run("t23a", &[("src/t23a.ts", SOURCE)], "t23a");
    assert_eq!(got, NODE);
}

#[test]
fn a_method_that_uses_this_beside_a_comment_is_refused() {
    let source = "export const o = { n: 1, get(): number { /* this */ return this.n; } };\n";
    b3_support::refused(
        &[("src/t23ab.ts", source)],
        "object method that uses this, super or arguments",
    );
}

#[test]
fn a_method_that_names_this_in_a_string_stays_refused() {
    let source = "export const o = { get(): string { return \"this\"; } };\n";
    b3_support::refused(
        &[("src/t23ac.ts", source)],
        "object method that uses this, super or arguments",
    );
}
```
Node: `["line",["t:1<3"],[],"block",["t0"],["u0","u1","u2","u3","u4"]]`.
Red: `unsupported object method that uses this, super or arguments` (lines 11 and 20 of the fixture; nothing else).

Implementation (verified at plan time on 89bd1d2: test green, 412 passed, fmt and clippy clean, and the 83-file
closure then compiles with 0 refusals and its 67 emitted modules import on python3.15):
1. `src/lower.rs`, `pub struct Lowerer<'s>`, after `src: &'s str,` add:
   ```rust
       /// ADLC B3 (#27), R2.24: the spans of the module's comments, delimiters included, in source
       /// order (`program.comments`), so a textual check can read code without them.
       comments: Vec<Span>,
   ```
   and in `with_assume`, after `src,` in the `Lowerer { ... }` literal, add `comments: Vec::new(),`.
2. After `fn text(&self, span: Span) -> &'s str { ... }` add:
   ```rust
       /// ADLC B3 (#27), R2.24: the source text of `span` with every comment inside it blanked to
       /// ASCII spaces of the same byte length, so a textual scan reads only code (a comment still
       /// separates the tokens around it, as in JS).
       fn code_text(&self, span: Span) -> String {
           let mut bytes = self.text(span).as_bytes().to_vec();
           for c in &self.comments {
               if c.start >= span.start && c.end <= span.end {
                   bytes[(c.start - span.start) as usize..(c.end - span.start) as usize].fill(b' ');
               }
           }
           String::from_utf8(bytes).expect("a comment span ends on a character boundary")
       }
   ```
3. First statement of `pub fn program(&mut self, program: &Program<'_>) -> String`:
   ```rust
           self.comments = program.comments.iter().map(|c| c.span).collect();
   ```
4. In `fn object`, the R2.7 method branch, replace `let text = self.text(f.span).to_string();` (just before
   `if names_receiver(&text) {`) with:
   ```rust
                           // R2.24: a comment that names `this` (or `super`, `arguments`,
                           // `new.target`) is not a use of it.
                           let text = self.code_text(f.span);
   ```
5. `tests/b3_object_method.rs`: `a_method_spelling_new_target_with_a_comment_is_refused` asserted
   `unsupported expression` because the comment in `new/*c*/.target` hid `new.target` from the scan; with comments
   blanked the scan now sees it, so the source stays refused by the receiver check. Change its assertion to
   `"object method that uses this, super or arguments"` and its doc comment to say so (keep the `arguments`-escape
   test as is, with its doc comment narrowed to that one spelling).

What stays refused: a method whose code names `this`/`super`/`arguments`/`new.target`; a method whose **string or
template text** names one (the scan still reads strings: it errs toward refusing, pinned by the third test);
getters, setters, async and generator methods. No run-time change.

Verify: `CRABPOT_PYTHON=python3.15 cargo test --locked --test b3_method_comment --test b3_object_method` then the
gates, then `.shiftwork/harness/run-exwf.sh` prints nothing (exit 0).

---

## B3-RM — re-measure and plan wave 2 (planner)
After T23R. Rebuild (`cargo build`), stage the inputs if missing, and run `.shiftwork/harness/run-exwf.sh`
(the 83-file closure in one call). For every refusal left, add a task T23a, T23b, ... to this plan in the same format
(fixture + pinned Node output committed by the planner, failing test, implementation, verify), append the
implementer/reviewer unit pairs to the checkpoint after `B3-T23R`, and set `B3-T24`'s `depends_on` to the last new
reviewer unit. If no refusal is left, record that and change nothing else. Also compile-and-import-check the 83-file
output (`python3.15 -c "import ..."` of every module through the package layout) and add a task for each import-time
failure. Report: refusal count, new task list, rulings.

## T24 — the closure script: compile, reproducibility, fail-closed, pins [sonnet]
Serves: R1, R4, R5, R6. Files: `scripts/adlc-b3-closure.py`, `tests/fixtures/b3_closure/inputs.sha256` (already
committed; 83 lines `<sha256>  <repo>/<path>`).

Failing test: run `python3 scripts/adlc-b3-closure.py compile --ex-workflow /Users/kktest/Documents/Codex/adlc-wt/ex-workflow --ex-flow ~/Documents/Projects/ex-flow --exsorted ~/Documents/Projects/exsorted --compiler target/debug/crabpot`
before writing the script (fails: no script). The command is green when it prints evidence JSON with
`"refusals": 0` and exits 0.

Implementation: Python 3 standard library only (the style of `scripts/check-portable-dependency.py`). Pins:
```python
PINS = {
    "ex-workflow": "1a3b7111915c6624479da74483bbbf41be04f196",
    "ex-flow": "5490108745ecc0ce4a084fbd9211f28ede507955",   # tag 1.1.1
    "exsorted": "a32224305b41141693f9c8cbc55a02b53d0534bc",  # tag 1.2.3
}
```
Stage each input with `git -C <checkout> archive <sha> | tar -x -C <tmp>/<repo>` (never the working tree), then
check every file in the manifest against its SHA-256 and that the staged closure is exactly the manifest's file set
(abort with the first mismatch). Subcommands (all print one JSON object and exit non-zero on failure):
- `compile`: run, from `<tmp>/ex-workflow`, the compiler on the manifest's files in manifest order with
  `--out-dir <out> --package-root src --package ex-flow=../ex-flow/src --package exsorted=../exsorted/src
  --package exsorted/base=../exsorted/src/sorted/base --package exsorted/non-compare=../exsorted/src/sorted/non-compare`;
  emit the runtime with `--emit-runtime`; report `refusals` (stderr lines with `: unsupported`), exit status,
  `outputs` (relative path → SHA-256); then import every output module on `CRABPOT_PYTHON` (`python3` default) and
  report import failures.
- `repro`: `compile` twice into different directories and once more from a second staging directory at a different
  path; require identical `outputs` maps.
- `refuse`: copy the staged closure, append `export function zz(a: unknown): boolean { return a == 1; }` (loose
  equality, refused per `tests/refusals.rs`; check it still refuses before relying on it) to one module,
  compile into a fresh directory; require exit 1, every stderr refusal line matching `^\S+:\d+:\d+: unsupported `,
  and the output directory absent or empty.
- `evidence`: pins, manifest SHA-256, crabpot `git rev-parse HEAD`, compiler binary SHA-256, `crabpot --version`,
  `Cargo.lock` SHA-256, `rustc -V`, `node --version` (must start `v26.13.`), CPython version (must start `3.15.`),
  `python/crabpot/runtime.py` SHA-256, the async grep count over the staged closure (R3.g; must be 0), and the
  results of `compile`, `repro`, `refuse`.

Verify: `python3 scripts/adlc-b3-closure.py evidence --ex-workflow /Users/kktest/Documents/Codex/adlc-wt/ex-workflow --ex-flow ~/Documents/Projects/ex-flow --exsorted ~/Documents/Projects/exsorted --compiler target/debug/crabpot`
exits 0 with `refusals` 0, `repro` and `refuse` passing; then the cargo gates.

## T25 — the parity driver [sonnet]
Serves: R3. Files: `tests/fixtures/b3_closure/driver.ts`, `scripts/adlc-b3-closure.py` (a `parity` subcommand),
`tests/fixtures/b3_closure/node-hooks.mjs` (committed already; change only if a scenario needs it).

Failing test: `python3 scripts/adlc-b3-closure.py parity <same args as T24>` — fails (no subcommand) first.

Implementation: `driver.ts` imports the closure's public API (`ExFlow`, `ExFlowRuntimeError` from the bare
`ex-flow`; ex-workflow core functions from their `src/core` / `src/common` paths, the way `src/index.ts` of
ex-workflow re-exports them) and prints one JSON line per scenario of spec R3.a–R3.f, each wrapped so an exception
prints `{"scenario": ..., "error": [constructor name, code if any, message]}` instead of escaping. It is generic test
code: it builds inputs and prints results, it reimplements nothing. The `parity` subcommand stages the inputs (T24),
copies `driver.ts` into `<tmp>/ex-workflow/src/b3_driver.ts`, compiles it with the closure, runs it on Python
(`from b3_driver import main`-style, as the package layout names it) and on Node
(`B3_PACKAGES='{"ex-flow": ".../ex-flow/src", "exsorted": ".../exsorted/src", "exsorted/base": ".../sorted/base",
"exsorted/non-compare": ".../sorted/non-compare"}' node --no-warnings --import <hooks> <tmp>/ex-workflow/src/b3_driver.ts`),
and requires byte-identical stdout. R3.f's non-ASCII `id-asc` case is a separate Python-only run that must raise
TypeError mentioning `localeCompare`. Print `"parity": "PASS"`, the scenario count and both outputs' SHA-256.
If a scenario diverges or Python raises an `outside the subset` error, do not change the driver to avoid it: stop,
record the divergence in the report, and finish with status `BLOCKED` naming the construct (the coordinator re-plans).

Verify: `python3 scripts/adlc-b3-closure.py parity --ex-workflow /Users/kktest/Documents/Codex/adlc-wt/ex-workflow --ex-flow ~/Documents/Projects/ex-flow --exsorted ~/Documents/Projects/exsorted --compiler target/debug/crabpot`
exits 0; then the cargo gates.

## T26 — coverage record and subset docs [sonnet]
Serves: R7, R8. Files: `docs/adlc/b3-coverage.md`, `docs/compiler/subset.md`, `docs/compiler/architecture.md`.

Failing test: `test -f docs/adlc/b3-coverage.md` (fails first).

Implementation: write `docs/adlc/b3-coverage.md` from `scripts/adlc-b3-closure.py evidence` output: the 83 compiled
files; uncompiled dependencies with reasons (ex-workflow modules outside `src/core` + `src/common` — list the
directories; ex-flow `src/react/`, `src/playground.ts`, `src/__test__/`; exsorted modules outside the closure);
adapters and Node builtins used (none); run-time refusal points (non-ASCII `localeCompare`, `structuredClone` of a
class instance or function, `Date.parse` of a non-ISO or local date-time, writes to frozen values on the compiled
fast path), each with its ruling; baseline 115 refusals → final 0; how outputs map to inputs (package layout,
`--package` names). In `docs/compiler/subset.md` add one entry per R2 row under the matching section (use the
"subset entry" text each task report lists), move `Math.round` out of the Refused list (≈line 1526), and add the
Known limit from T2. In `docs/compiler/architecture.md` replace the B3 NO-GO paragraph's status with a pointer to the
coverage record (do not claim GO; B3-REV decides).

Verify: `test -f docs/adlc/b3-coverage.md && grep -c "ADLC B3" docs/compiler/subset.md` (≥ 23) and the cargo gates.

## B3-REV — whole-issue review (reviewer)
Check every spec requirement R1–R11 against its proof at the final SHA, from a fresh build: run the gates, the four
closure-script subcommands, the R9 grep, and read the full diff `12a5014..HEAD` for hand-ported logic, project-named
branches and approximated semantics. Write the #27 evidence comment draft to `.shiftwork/reports/B3-REV-comment.md`
(pins, SHAs, gate counts, parity/repro/refuse results, coverage link, rulings, explicit GO or NO-GO per acceptance
criterion). Report findings as a numbered list with severity; a NO-GO names the failing requirement.
