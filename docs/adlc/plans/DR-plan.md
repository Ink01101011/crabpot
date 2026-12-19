# DR plan: tasks for #48 (dynamic RegExp and the `u` flag)

Spec: [`docs/adlc/specs/DR-spec.md`](../specs/DR-spec.md). The spec is binding. Issue: crabpot #48. Branch:
`feat/dynamic-regexp`. Each task traces to spec requirements through its `Serves:` line. Line numbers are as of plan
time (00e5936) and drift as tasks land, so search for the quoted text, not the number.

## Waves

1. **R16 first: DR-T1 to DR-T5.** These add the runtime parser in `u` mode, the fast translator with FP-U, the
   `_JsRegExp` object, the `new RegExp` lowering, and the R16 replay. X1–X4 take the fast path, so the replay
   reaches 72/72 before the engine exists. Until DR-T6 lands, a pattern that needs the engine is refused at run
   time, loudly.
2. **Engine: DR-T6 to DR-T9.** The VM core, then backreferences, lookaround and modifiers, then case folding, then
   Annex B.
3. **Widen: DR-T10 to DR-T12.** String methods and the `d` flag, then properties and value kind, then literal
   routing through oxc.
4. **Prove: DR-T13 to DR-T17.** The syntax agreement test (AT2), the parity scenarios and R1–R22 rows, the
   budgets, the docs, and the closing gates with R16 run again.

Order: T1 → T2 → T3 → T4 → T5 → T6 → T7 → T8 → T9 → T10 → T11 → T12 → T13 → T14 → T15 → T16 → T17.
T6 to T9 depend only on T3, but they run in order because they share the engine code. T13 needs T9 and T12. T14
needs T10 to T12.

## Conventions for every task

**Gates.** Run these before committing. All must pass.

```
PATH=$HOME/.cargo/bin:$PATH cargo fmt --all -- --check && cargo clippy --locked --all-targets --all-features -- -D warnings && CRABPOT_PYTHON=python3.15 cargo test --locked --all-features
```

After the gates, run `git checkout Cargo.lock`.

**B3 closure non-regression.** Run this from T4 on, and in every task that touches `src/lower.rs` or the regex
consumers in the runtime:

```
cargo build && python3.15 scripts/adlc-b3-closure.py --ex-workflow ../ex-workflow --ex-flow $HOME/Documents/Projects/ex-flow --exsorted $HOME/Documents/Projects/exsorted --compiler target/debug/crabpot parity
```

Options go before the subcommand. It must pass, as it does at 00e5936.

**Commits.** Make one commit per task, using conventional commits: `feat(regexp): <what> (#48)`, or `test(regexp)`
or `docs(regexp)`. End the message with a `Co-Authored-By:` trailer that names the model you actually ran on. Do
not merge, do not publish, and do not push unless your unit brief says to.

**Pinning.** Expected values are Node 26.13.0's output. Nobody types them in by hand. Tests share two files, and T1
writes both:
- `tests/fixtures/dr/pin.mjs`: `node tests/fixtures/dr/pin.mjs <cases.json>` writes `<cases>.node.jsonl`.
- `tests/dr_support/exec_cases.py`: it runs the same cases against the runtime and prints the same lines.

A case is `{"p": pattern, "f": flags, "s": subject, "li": lastIndex or null, "op": "exec" | "new" | "test",
"expect": "answer" | "refused"}`. Only `p` and `f` are required. `op` defaults to `exec`. Each case gives one line.
The line is produced by the runtime's `_js_json_stringify` on the Python side and by `JSON.stringify` in Node:
- `{"m": [match, captures...], "index": n, "groups": {...} | null, "indices": [[s,e] | null, ...] | null, "li": n}`;
- `{"m": null, "li": n}`;
- `{"error": "SyntaxError", "message": "..."}`;
- `{"refused": true}` (Python only).

An undefined capture is `null`, and `indices` appear only under `d`. A case marked `"expect": "refused"` must
refuse on Python. Its Node line is kept for the record and not compared. When Python's message read is refused
(a reason outside table M), `exec_cases.py` prints `"message": null`. The test then requires that Node's reason is
not in table M.

**Probes.** A TypeScript probe is `tests/fixtures/dr/<id>_<name>.ts`. It exports `probe(): string`, which returns
one JSON string, and Node's answer sits beside it as `<id>_<name>.node.txt`. Pin it with this command:

```
node --no-warnings -e "import('./tests/fixtures/dr/<file>.ts').then(m=>console.log(m.probe()))" > tests/fixtures/dr/<file>.node.txt
```

The probe test is shaped like `tests/b3_object_values.rs`. It uses `mod b3_support;` and `b3_support::run`.

**Runtime helper.** `tests/dr_support/mod.rs`, written by T1, provides two functions:
- `rt(code: &str) -> Result<String, String>`: writes `crabpot::RUNTIME` to a temp dir as `_crabpot_runtime.py`, then
  runs `CRABPOT_PYTHON -I -c "import sys; sys.path.insert(0, <dir>); import _crabpot_runtime as rt\n<code>"`.
- `exec_cases(path) -> Vec<String>`.

**Rules that bind every task.**
- The runtime stays pure stdlib and mypyc-compatible. Use plain classes with `__slots__`. Do not use dataclasses,
  metaclasses or generators inside the VM loop, and do not use `match` statements on classes. Follow the existing
  `_JsGlobalRegExp` style.
- Every new runtime name starts with `_js_`, `_Js` or `_JS_`.
- No project names go into `src/`, the runtime or the fixtures.
- A run-time refusal is `raise TypeError("crabpot: ... is outside the subset")`.
- Never raise a catchable error where Node answers.
- The VM loop never recurses per subject character (DR16).
- Do not read `node_modules`, `dist`, lock files or secrets. Do not spawn subagents. Do not change ex-workflow,
  ex-flow or exsorted.
- Leave `docs/compiler/subset.md` to T16. List in your report the subset text T16 should add.

**Report** `.shiftwork/dynre/reports/DR-T<n>.md`. Include:
- the SHA;
- the gate results, with passed and failed counts;
- the red-then-green test lines;
- any rulings, each as "Ruling: what — why — cost if wrong";
- the subset text.

---

## DR-T1: runtime parser, `u` mode, flags and table M [sonnet]
Serves: DR2, DR3, DR4 (property escapes, `v`, nesting cap).
Files: `python/crabpot/runtime.py`, `tests/dr_parser.rs`, `tests/dr_support/mod.rs`,
`tests/dr_support/exec_cases.py`, `tests/fixtures/dr/pin.mjs`, `tests/fixtures/dr/syntax_corpus.json` (+ `.node.jsonl`).

Build:
- `_js_regexp_flags(value) -> str` implements DR2. It takes `_JS_UNDEFINED` as `""` and any other value through
  `_js_str`. It raises `_JsRegExpSyntaxError` with `Invalid flags supplied to RegExp constructor '<given>'`.
- `_JsRegExpSyntaxError(_JsSyntaxError)` carries `reason`, `source` and `flags`. Its `message` is V8's sentence
  (spec DR3) when `reason` is in `_JS_RE_MESSAGES` (table M). Otherwise reading `message` or `str()` raises the
  crabpot refusal, as `_JsJsonParseError` does.
- `_js_regexp_parse(source, flags) -> _JsReNode` is a recursive-descent parser of the ES2025 Pattern grammar. Its
  depth is capped at 256 nested groups or classes, and past that it refuses. The AST node classes, all with
  `__slots__`, are: `_JsReDisj(alts)`, `_JsReAlt(terms)`, `_JsReChar(cp)`, `_JsReDot()`,
  `_JsReClass(negated, ranges, escapes)`, `_JsReEsc(kind)`, `_JsReAssert(kind)`,
  `_JsReGroup(index | None, name | None, body)`, `_JsReLook(behind, negate, body)`, `_JsReBackref(index | None,
  name | None)`, `_JsReQuant(min, max | None, greedy, body, cap_lo, cap_hi)` and `_JsReMods(add, remove, body)`.
  The pattern root records `ncaps` and `names` (name → list of indices).
- In `u` mode the parser is complete. In non-`u` mode it parses the main (non-Annex-B) grammar. Where only Annex B
  would accept the input, it raises `TypeError("crabpot: this non-u RegExp syntax (Annex B) is outside the subset")`
  until T9 replaces that with the Annex B grammar.
- Under `u`, `\p` or `\P` refuses (DR4). The flag `v` refuses after validation (DR4).
- Error order: one left-to-right pass. Named references are checked after the pass, as V8 does.

Tests (`tests/dr_parser.rs`): `flags_as_node`, `syntax_as_node`, `refusals`. The corpus file holds exactly these
cases. T9 and T13 extend it.
- Flags (op `new`, p `a`): `""`, `dgimsuy`, `yigsmd`, `gg`, `x`, `uv`, `G`, `" g"`, `gimsuyd` (expect: the flags
  string `.flags`. Use op `new`, which prints `{"flags": r.flags}` or the error).
- Accept in `u` mode:
  - X1–X4;
  - `a|b`, `(?:a)`, `(?<n>a)\k<n>`;
  - `\u{1F600}`, `\u{10FFFF}`, `[\u{1F600}-\u{1F64F}]`, `\uD83D\uDE00`, `[\uD83D\uDE00]`;
  - `\cJ`, `\0`, `[\0]`, `[\b]`, `[]`, `[^]`, `\/`, `[\-]`;
  - `(?<=a+)b`, `(?<!a)b`, `(?=a)`;
  - `a{2,3}?`, `a{99999999999}`;
  - `(?i:a)`, `(?-i:a)`, `(?i-ms:a)`;
  - `(?<a>x)|(?<a>y)`, `(?<𝒜>x)`, `(?<\u0061>x)`.
- Reject in `u` mode, with the message pinned:
  - `(`, `)`, `a**`, `(?<=a)?`, `(?=a)*`, `a{1`, `{`, `}`, `]`, `a{2,1}`;
  - `[b-a]`, `[a`, `[\d-a]`, `\-`, `\a`, `[\a]`, `\_`, `\xZ`, `\c`, `\01`, `\2(a)`;
  - `\u{110000}`, `\u{1F600`;
  - `(?<1>a)`, `(?<a`, `\k<a`, `\k`, `(?<n>a)(?<n>b)`, `(?<n>a)\k<m>`;
  - `(?`, `(?m`, `(?i)a`, `(?-:a)`, `(?ii:a)`, `(?i-i:a)`;
  - `\`, `$+`, `\b+`, `^*`, `\A`, `\Z`.
- Messages with odd sources: `a/(` and `"\n("`, both with flags `""`, and `(` with `ug`. Node prints `/(/gu`.
- Multi-error, flags `u`: `(?<n>a)(?<n>b)(`, `a**)`, `[b-a](`, `\k<x>(`, `(?<n>a)\k<m>)`, `\-(`, `{(`, `a{2,1}(`,
  `[a-\d](`, `(?ii:a)(`, `\u{110000}(`, `(?<1>a)(`, `\c(`, `)(`, `(?<=a)*(`.
- Accept in non-`u` mode (main grammar): `a|b`, `(a)\1`, `[a-z]+`, `(?<n>a)\k<n>`, `\cJ`, `(?<=a+)b`.
- `expect: refused`: `\p{L}` u, `\P{L}` u, `[\p{L}]` u, `\p{Foo}` u, flag `v` with p `a`, and 257 nested `(`
  groups closed, with flags `u`.

Red: the tests fail because `_js_regexp_parse` does not exist. Done when all three tests pass.

## DR-T2: fast translator, FP-U and AT1 [sonnet]
Serves: DR6, DR7.
Files: `python/crabpot/runtime.py`, `src/lib.rs` (a `#[doc(hidden)] pub fn regex_fast_translation`), `src/lower.rs`
(make `ascii_pattern` `pub(crate)` only if needed), `tests/dr_agreement_fast.rs`, `tests/dr_fast_path.rs`.

Build:
- `_js_regex_fast(source) -> str | None` is a line-for-line port of `translate_regex` and `regex_class`, including
  the `RegexWidth` least-width and empty-iteration rules and `JS_SPACE_CLASS`. It has no `REGEX_HOLE` handling.
  `None` means `translate_regex` would return `Err`.
- `_js_regex_ascii_pattern(source)` ports `ascii_pattern`.
- `_js_regexp_fast_plan(source, flags, ast) -> str | None` returns the `re` text when FP-0 or FP-U (spec DR6)
  holds, and `None` otherwise. For FP-U it walks the T1 AST to check the atom conditions and least width ≥ 1.
- `regex_fast_translation(pattern, flags)` in `src/lib.rs` returns `translate_regex` with the same flag rule as
  `Lowerer::regex`: `(?i)` prefix under `i` when `ascii_pattern` holds, and `None` on `Err` or on other flags.

Tests:
- `dr_agreement_fast.rs::fast_translator_agrees`. For each pattern, and for flags `""`, `g`, `i` and `gi`, the Rust
  and Python answers are equal. Python is called once with a JSON list through `dr_support::rt`. The corpus:
  - every regex string in `tests/refusals.rs` (`regex_python_cannot_compile`, `regex_range_out_of_order`, the `\B`
    case), `tests/j103_u6.rs` (lines 683–703), `tests/j103_ux3.rs` (`regex_*` tests) and the `regex_translation`
    unit test;
  - X1–X4;
  - 3,000 generated patterns. Use the LCG `x = x * 6364136223846793005 + 1442695040888963407` (wrapping u64),
    seed 48. Each pattern has 1–8 tokens; the token is `(x >> 33) % 44` into this list: `a b 0 9 _ - , : / ^ $ . |
    * + ? ( ) [ ] { } \d \w \s \D \W \S \b \B \n \x41 \u0041 (?: (?= (?! (?<= (?<! {2} {1,3} {2,} [a-c] [^0-9]
    \u00e9`.
- `dr_fast_path.rs::fp_rows`. `_js_regexp_fast_plan` is not `None` for X1–X4 with `u`, for `a+` with `""`, `g` and
  `i`, and for `\s+` with `u`. It is `None` for these, flags `u` unless noted:
  - `.`, `[^a]`, `\D`, `\W`, `\S`;
  - `a*`, the least width 0 case;
  - `\u{1F600}`, `\uD800`, `[\ud800-\udfff]`, `\uffff`;
  - `a` with `iu`, `mu`, `su`, `yu` and `du`;
  - `(?<n>a)`, which FP-0 refuses.

Red: the tests fail because `regex_fast_translation` is missing. Done when both tests pass.

## DR-T3: `_JsRegExp`, the constructor, `lastIndex`, `test` and `exec` [sonnet]
Serves: DR1 (runtime half), DR10, DR11 (`test`/`exec`).
Files: `python/crabpot/runtime.py`, `tests/dr_object.rs`, `tests/fixtures/dr/object_cases.json` (+ `.node.jsonl`).

Build:
- `_JsRegExpProgram` has `__slots__`: `source`, `flags`, `ast`, `ncaps`, `names`, `fast` (an `re.Pattern` or
  `None`) and `engine` (`None` until T6). `_js_regexp_program(source, flags, force_engine=False)` parses (T1) and
  plans (T2). The cache is a dict of at most 512 entries keyed by `(source, flags)`. At 512 it drops the oldest
  insertion. When neither path exists yet, it raises
  `TypeError("crabpot: this RegExp needs the ECMAScript engine, which is outside the subset")`. T6 removes that
  refusal.
- `_JsRegExp` has `__slots__` `program` and `last_index`. `_js_regexp_new(pattern, flags)` follows spec DR1. A
  pattern that is a `_JsRegExp` gives its source, and its flags too when `flags` is undefined. A B3 regex as the
  pattern refuses. `_js_regexp_fresh(program)` gives a new object.
- `_js_regexp_exec(r, text)` is RegExpBuiltinExec. It works on `_js_code_units(text)`. The `lastIndex` rules are
  spec DR10, including the `u` mid-pair rule. Under `u` the fast path searches with the `re` pattern over units. It
  builds a `_JsMatchArray` with `index`, `input` and `groups`, where `groups` is a `_JsObject`, or `_JS_UNDEFINED`
  when there are no names.
- `_js_m_exec` and `_js_m_test` gain a `_JsRegExp` branch first. Their existing `re.Pattern` branches are not
  touched.

Tests (`tests/dr_object.rs::last_index_as_node`, op `exec` run in sequence). A case with `"seq": [subjects...]`
runs `exec` on the same object for each subject and prints each line. `pin.mjs` supports `seq`. The cases:
- `a` with `y`, `li` 1, seq `["ba", "ba"]` (R15: match then `li` 2, then null and `li` 0). `y` is outside FP-0
  and FP-U, so this case is `expect: refused` until T6. T6 flips it.
- `a` with `g`, seq `["aa", "aa", "aa"]`.
- `a` with `gu`, `li` 5, seq `["aa"]`.
- X1–X4 with `u` against `"a"*40`, `"a"*41`, `"run-1"`, `"-x"`, `"a😀"`, `"sha256:" + "b"*64` and
  `"2026-12-18T00:10:00.000Z"`, plus the same date followed by `"\n"`.
- Empty pattern with `gu`, `li` 1, s `"😀"` (index 0, `li` 0). The fast path does not apply here, so this case is
  `expect: refused` until T6. T6 flips it to answer.
- `rt` checks: `_js_regexp_new(_JS_UNDEFINED, _JS_UNDEFINED).program.source == ""`. Two `_js_regexp_new("a", "g")`
  are distinct objects sharing one program. Passing `rt._js_re.compile("a")` as the pattern refuses.

Done when the test passes and the existing regex tests are unchanged and green.

## DR-T4: lower `new RegExp(p, f)` to `_js_regexp_new` [sonnet]
Serves: DR1, DR4 (spread, arity, `RegExp()` call).
Files: `src/lower.rs` (`dynamic_regex`), `tests/dr_dynamic.rs`, `tests/fixtures/dr/d01_dynamic.ts` (+ `.node.txt`).

Build:
- In `dynamic_regex`, a single template-literal argument keeps today's J86 path byte for byte. T12 adds the
  fallback for a template that J86 refuses.
- Every other shape emits `_js_regexp_new(<p>, <f>)`. That covers zero args (`_JS_UNDEFINED, _JS_UNDEFINED`), one
  non-template arg, and two args, the first possibly a template. Each argument is lowered with `self.expr`, in
  order.
- A spread argument, or more than two arguments, is refused: `new RegExp with a spread argument` /
  `new RegExp with more than two arguments`.
- The result `Py` carries no `is_regex` or `is_gregex` fact, so `.test` and `.exec` go to `_js_m_test` and
  `_js_m_exec`. Check that `new RegExp(p, "u").test(v)` lowers to `_js_m_test(_js_regexp_new(p, "u"), v)` or an
  equivalent runtime call.

Fixture `d01_dynamic.ts`. Each value comes from a function parameter so the pattern is dynamic. The probe returns
JSON of these results:
- X1–X4 through `new RegExp(p, "u").test(v)` for the X1–X4 values in T3;
- `new RegExp("a", "g")` with `.test` three times on `"aa"`, plus `lastIndex`. `lastIndex` stays in T11, so use
  only the `test` results here;
- `new RegExp("a").test("A")`;
- a `.exec` result's `[0]` and `.index`;
- `new RegExp(undefined).test("")`;
- `new RegExp("b", undefined).test("abc")`;
- `try { new RegExp("(", "u") } catch (e) { out.push(e instanceof SyntaxError, e.name) }`;
- `try { new RegExp("a", "gg") } catch (e) { out.push(e.name) }`.

Tests:
- `answers_as_node`.
- New file `tests/dr_refusals.rs`:
  - `spread_args`: `new RegExp(...[p])` and `new RegExp(p, f, x)` refuse at compile time with the messages above.
  - `regexp_call`: `RegExp(p)` refuses with the existing refusal.
  - `b3_regex_as_pattern`: `new RegExp(/a/)`, where `/a/` is a B3 literal, compiles. At run time it refuses with
    spec DR4's message.
  - `try_catch_does_not_catch`: `try { new RegExp(p, "u") } catch { return "caught" }`, with `p = "\\p{L}"` from a
    parameter. The Python run fails, stderr contains `crabpot:`, and stdout has no `caught`.

  Use `b3_support::try_run`, which returns `Err(stderr)` on failure.

Run the B3 closure parity (must pass). Done when green.

## DR-T5: R16 replay to 72/72 (early) [sonnet]
Serves: DR15.
Files: `docs/adlc/dr-r16.md` (new, committed). Edit the harness `.shiftwork/dynre/harness/py_driver.py`; it is
git-excluded and not committed.

Steps:
1. Port the `document` and `report` branches into `py_driver.py`, as the Node driver's `run()` has them.
   `load("schema.adlc")` gives `adlc_m`.
   ```python
   if k == "document":
       return adlc_m.read_contract_document(c["document"], b["dispatch"] if c["document"] == "DispatchEnvelope" else b["report"]), {}
   if k == "report":
       read = adlc_m.read_contract_document("ExecutionReport", b["report"])
       if not read["ok"]: return read, {}
       ctx = {"dispatch": b["dispatch"], "attempt": b["attempt"], **b["context"]}
       r = report_m.check_report(read["value"], ctx)
       return r, ({"state": r["value"]["state"]} if r["ok"] else {})
   ```
   Remove the `Refused` raise.
2. Stage ex-workflow at `4c787ac` with `git archive 4c787ac src test/fixtures | tar -x -C <scratch>/ew`.
3. Compile these, non-test: `src/schema/*.ts src/common/adlc/*.ts src/common/independence.ts src/core/errors.ts`.
   Use `target/debug/crabpot --out-dir <scratch>/out --runtime-module ._crabpot_runtime --package-root src
   --package ex-flow=$HOME/Documents/Projects/ex-flow/src --package exsorted=$HOME/Documents/Projects/exsorted/src
   --package exsorted/base=$HOME/Documents/Projects/exsorted/src/sorted/base --package
   exsorted/non-compare=$HOME/Documents/Projects/exsorted/src/sorted/non-compare`, from the staged root. It must
   print no refusal.
4. Copy the output to `<scratch>/pkg/ex_workflow`, write `_crabpot_runtime.py` with `--emit-runtime`, and add
   `__init__.py` files.
5. Run `node .shiftwork/dynre/harness/node_driver.mjs ../ex-workflow > node_out.jsonl`, then
   `python3.15 .shiftwork/dynre/harness/py_driver.py <scratch>/pkg <scratch>/ew > py_out.jsonl`, under
   `PYTHONHASHSEED` 0 and 4242.
6. Compare line by line, and run `import_scan.py` on `<scratch>/pkg/ex_workflow` excluding `_crabpot_runtime.py`.

`docs/adlc/dr-r16.md` records:
- the commands;
- the crabpot SHA and the ex-workflow SHA;
- the per-kind table (cases, matched, mismatched, refused), which must total 72 / 72 / 0 / 0;
- the fingerprint line;
- the import-scan result;
- the sha256 of `node_out.jsonl` and `py_out.jsonl`.

If any case differs, stop, record it, and report BLOCKED with the diff. Do not edit ex-workflow.

## DR-T6: engine VM core [sonnet]
Serves: DR5.1, DR5.2, DR5.3, DR16 (stack, no recursion).
Files: `python/crabpot/runtime.py`, `tests/dr_engine.rs`, `tests/fixtures/dr/engine_core.json` (+ `.node.jsonl`).

Build:
- `_js_re_compile(ast, flags) -> list` compiles the AST to instructions, and `_js_re_run(prog, units, start,
  sticky, unicode) -> captures | None` runs them. Captures are a flat list of `[start, end]` unit offsets.
- The VM has an explicit backtrack stack and an undo log for capture and counter writes. A greedy or lazy
  quantifier over a single-character atom with no captures (char, class, escape, dot) uses one stack entry holding
  the range of positions it can give back (DR16).
- RepeatMatcher: each iteration clears its captures (logged for undo), and an iteration that matched empty after
  `min` fails.
- Under `u` the VM reads code points: a surrogate pair is one step, a lone surrogate is one step. Without `u` it
  reads units.
- The backtrack stack is capped at 1,000,000 entries. Past that it refuses (DR4). *(Superseded by DR-T15: the cap is
  16,000,000 integers of stack plus undo log, 128 MB; spec DR16 and DR4 hold the current figure.)*
- Lookaround, backreferences and modifiers raise "not yet" (`TypeError("crabpot: ... is outside the subset")`)
  until T7. `i` raises until T8.
- `_js_regexp_program` sets `engine` when the fast plan is `None` and removes T3's interim refusal. The search loop
  is the spec's: advance one unit, or one code point under `u`.

Tests (`engine_core.json`, op exec unless noted; `classes_and_anchors`, `code_units`, `repeat_matcher` in
`tests/dr_engine.rs`):
- Matching basics: `a` / `bab`; `a|ab` / `abc`; `(a|ab)(c|bcd)(d*)` / `abcd`; `a[a-z]{2,4}` / `abcdefghi`;
  `a[a-z]{2,4}?` / `abcdefghi`; `(aa|aabaac|ba|b|c)*` / `aabaac`; `(z)((a+)?(b+)?(c))*` / `zaacbbbcac`.
- RepeatMatcher: `(a*)*` / `b`; `(a*)+` / `b`; `(a*)b\1+` / `baaaac` (backreference: mark `expect: refused` until
  T7); `(?:(a)|b)*` / `ab`; `x*` with `g`, seq `["abxd" × 4]`; `a+?` / `aaa`; `(?:ab)*c` / `ababc`; `a{3}` / `aa`;
  `a{2,}` / `aaaa`.
- Dot, anchors and line terminators: `^.$` / `😀` with flags `""` and `u`; `.` with `s` / `"\n"`; `.` /
  `"\u2028"`; `a$` / `"a\n"`; `a$` with `m` / `"a\nb"`; `^b` with `m` on `"a\rb"` and on `"a\u2028b"`.
- Word boundaries: `\bfoo\b` / `"a foo."`; `\B` / `""`; `\Bo` / `foo`.
- Classes: `[]` / `a`; `[^]` / `"\n"`; `\s+` / `"\ufeff\u00a0x"`; `\s` / `"\x1c"`; `\d` with `u` / `"\u0661"`; `\w`
  with `u` / `"é"`.
- Code units and code points: `[\uD83D\uDE00]` with `""` and `u` on `😀`; `\udE00` with `""` and `u` on `😀`;
  `\uD83D` with `u` on a lone `"\uD83D"`; `[^a]` with `u` on `😀`.
- Empty pattern with `gu`, `li` 1, on `😀`, and `a` with `y`, seq `["ba", "ba"]`. These are T3's cases, now
  answered.
- X1–X4 forced to the engine (`force_engine`) on T3's subjects.

`tests/dr_engine.rs::deep_input` runs `_js_regexp_exec` of `^a*$` with `s` over `"a" * 1_000_000` under
`sys.setrecursionlimit(200)` and gets a match.

Done when green, and T3's two cases are flipped to answer.

## DR-T7: backreferences, lookaround, named groups and modifiers [sonnet]
Serves: DR5.4, DR5.5, DR5.6, DR5.8.
Files: `python/crabpot/runtime.py`, `tests/dr_engine.rs`, `tests/fixtures/dr/engine_groups.json` (+ `.node.jsonl`).

Build:
- Backreferences by number and by name. A non-participating or forward reference matches empty. Inside a
  lookbehind, the reference compares backwards.
- Lookahead and lookbehind run as an atomic sub-run of the VM. Recursion is bounded by lookaround nesting.
  Lookbehind compiles its body in backward direction: each term matches leftwards, and terms run in reverse order.
- Modifier groups switch `i`, `m` and `s` for their body at compile time.
- `groups` keeps every name in source order. A duplicate name takes the group that participated.
- Remove T6's "not yet" refusals for these.

Tests (`backreferences`, `lookaround`, `modifiers`, `named_groups`):
- Backreferences: `(a)\1` / `aa`; `\1(a)` / `a`; `(?:(a)|b)\1` / `b`; `(a)|\1b` / `b`; `(a*)b\1+` / `baaaac` (flip
  T6's case); `(a)\1` with `i` / `aA`. The `i` case stays `expect: refused` until T8.
- Named groups: `(?<n>a)\k<n>` / `aa`; `(?:(?<a>x)|(?<a>y))\k<a>` / `yy`; `(?<a>x)|(?<a>y)` / `y`;
  `(?<b>.)(?<a>.)` / `xy`.
- Lookahead: `(?=(a+))a*b\1` / `baaabac`; `(?=(a+))` / `baaabac`; `(.*?)a(?!(a+)b\2c)\2(.*)` / `baaabaac`.
- Lookbehind: `(?<=\$)\d+(\.\d*)?` / `cost $10.53`; `(?<!\$)\d+` / `$10 20`; `(?<=(\d+)(\d+))$` / `1053`;
  `(?<=(\d)+)x` / `123x`; `(?<=\1(a))b` / `aab`; `(?<=a(?=b)b)c` / `abc`; `(?<!(a))b` / `ab`; `(?<=a+)b` / `aab`.
- Modifiers: `(?i:a)b` on `Ab` and on `AB`; `(?-i:a)b` with `i` / `aB`; `(?s:.)` / `"\n"`; `(?m:^)b` / `"a\nb"`;
  `(?i:[a-z])` / `Q`. The `i` cases stay `expect: refused` until T8. List them so T8 flips them.

Done when green.

## DR-T8: case-insensitive matching (both modes) and the fold check [sonnet]
Serves: DR5.7, DR4 (Unicode version guard).
Files: `python/crabpot/runtime.py`, `tests/dr_engine.rs`, `tests/fixtures/dr/engine_fold.json` (+ `.node.jsonl`),
`tests/dr_fold_check.rs`, `tests/fixtures/dr/pin_fold.mjs`, `tests/fixtures/dr/fold_table.node.txt`.

Build:
- Non-`u` Canonicalize: `u = ch.upper()`. If `len(u) != 1`, or `ch >= 128` and `ord(u) < 128`, keep `ch`. It works
  on single units, so surrogates stay.
- `u`-mode simple fold: `f = ch.casefold()`. If `len(f) == 1`, use `f`. Otherwise use `ch.lower()` when that is one
  character different from `ch`, else `ch`. Then apply `_JS_RE_FOLD_FIX`, a literal dict of at most 200 entries
  filled from the fold check's mismatches.
- `\w` and `\b` under `iu` include U+017F and U+212A.
- Classes and ranges compare canonicalised: a range matches if any member canonicalises to the canonical character.
  Precompute per class lazily, and only for non-ASCII members.
- A non-ASCII canonicalisation first checks `unicodedata.unidata_version == "17.0.0"` (cached), and refuses
  otherwise.
- Flip T7's `i` cases.

Tests:
- `canonicalize` over `engine_fold.json`:
  - non-`u` `i`: `\u212a` / `k`; `[a-z]` / `\u017f`; `\u017f` / `s`; `ß` / `SS`; `ß` / `ẞ`; `σ` / `Σ`; `σ` / `ς`;
    `é` / `É`; `\u0131` / `i`; `\u0130` / `i`; `[^a]` / `A`; `\w` / `\u017f`; `(a)\1` / `aA`;
  - `iu`: `\u212a` / `k`; `\u017f` / `s`; `[a-z]` / `\u017f`; `ß` / `SS`; `ß` / `ẞ`; `\w` / `\u017f`; `\b` /
    `\u017f`; `[^\W]` / `\u212a`; `\W` / `\u017f`; `Σ` / `ς`; `\u{10400}` / `\u{10428}`; `[\u{10400}-\u{10410}]` /
    `\u{10430}`; `ǅ` / `ǆ`; `ǆ` / `Ǆ`.
- `dr_fold_check.rs::full_range`. `pin_fold.mjs` prints these lines, which are committed:
  - non-`u`: for every BMP unit `c`, `c\tcanon(c)`, where Node's canonical is
    `String.fromCharCode(c).toUpperCase()` with the spec's length and ASCII rules. That is the exact spec
    definition, computed in JS;
  - `u`: for every code point `c` that is not a surrogate, whether `new RegExp("^\\u{" + hex(c) + "}$", "iu")`
    matches `String.fromCodePoint(pyfold(c))`. `pyfold` comes from a JSON the test writes from Python first. The
    test also checks, for every `c`, that it does not match the folds of `c ± 1` when those differ.

  The test requires 0 mismatches against the Python implementation. Record the run time. The table file may be
  large, so keep it compressed into ranges where consecutive lines map the same.
- `unicode_version_guard` (add to `tests/dr_refusals.rs`): monkeypatch the cached version to `"16.0.0"`
  and require `ß` / `ẞ` with `iu` to refuse.

Done when green.

## DR-T9: Annex B grammar (non-`u`) and the remaining messages [sonnet]
Serves: DR3, DR9 (Annex B share).
Files: `python/crabpot/runtime.py`, `tests/dr_parser.rs`, `tests/fixtures/dr/syntax_corpus.json` (+ `.node.jsonl`),
`tests/fixtures/dr/engine_annexb.json` (+ `.node.jsonl`).

Build: replace T1's Annex B refusal with ES2025 B.1.2 in non-`u` mode:
- ExtendedAtom and ExtendedPatternCharacter: lone `]`, `{` and `}`, and `{` not starting a valid quantifier.
- InvalidBracedQuantifier is an error.
- QuantifiableAssertion: lookahead may take a quantifier.
- Legacy octal escapes, and decimal escapes greater than the group count become octal or identity.
- `\c` without a control letter is a literal `\`. In a class, `\c` with a digit or `_` is ClassControlLetter.
- IdentityEscape is any character except `c`, and `k` when the pattern has named groups.
- `\u` and `\x` without their digits are identity.
- ClassAtomNoDash range rules with class escapes: `[\d-a]` is three members.
- Named groups in non-`u` mode: `\k` is identity unless the pattern has a group name.

Add each V8 reason you meet in non-`u` mode to table M only with a pinned case.

Tests:
- `syntax_as_node` gains at least 40 Annex B cases. Each runs with flags `""`, and the same pattern with `u` where
  it differs:
  - `]`, `{`, `}`, `a{,2}`, `a{1`, `x{1}{2}`, `{1}`;
  - `\8`, `\9`, `\07`, `\1(a)`, `\2(a)`, `(a)\2`;
  - `[\c_]`, `[\c1]`, `\c`, `\c1`, `\cJ`;
  - `(?=a)*`, `(?=a){2}`, `(?<=a)*`;
  - `[\d-a]`, `[a-\d]`, `[\d-\w]`;
  - `\a`, `\-`, `\_`, `\u{61}`, `\u12`, `\x1`;
  - `\k<n>`, `(?<n>a)\k`, `\p{L}`, `\A`, `\Z`, `[\A]`;
  - `a{2,1}`, `a|{`, `a{99999999999}`, `\u{1F600}`, `[\b-a]`, `[\0-\x01]`.
- `annexb_matching` (exec): `a{,2}` / `a{,2}`; `\8` / `8`; `\07` / `"\x07"`; `[\c_]` / `"\x1f"`; `\c` / `"\\c"`;
  `(?=a)*a` / `a`; `]` / `]`; `{` / `{`; `\u{61}` / `"u" * 61`; `(a)\2` / `"a\x02"`; `\A` / `A`; `\Z` / `Z`;
  `[\d-a]` / `-`.

Done when green.

## DR-T10: string methods and the `d` flag on `_JsRegExp` [sonnet]
Serves: DR11, DR10 (methods' `lastIndex` writes).
Files: `python/crabpot/runtime.py` (`_js_m_match`, `_js_m_matchAll`, `_js_m_replace`, `_js_split_regex` / `_js_m_split`,
`_js_regexp_exec`), `tests/dr_methods.rs`, `tests/fixtures/dr/m01_methods.ts` (+ `.node.txt`).

Build:
- Each method gains a `_JsRegExp` branch before the existing ones. It follows ECMA-262 `@@match`, `@@matchAll`,
  `@@replace` and `@@split` with the subset's existing argument rules (string replacement without `$`, no limit).
- `g` resets `lastIndex` to 0 first and leaves it at 0. An empty match advances by AdvanceStringIndex (a code point
  under `u`).
- `split` builds a splitter with `y` added, through `_js_regexp_program` on (source, flags + `y`). It shares the
  cache.
- `matchAll` without `g` throws JS's TypeError, the same sentence as the literal path.
- `d` adds `indices`, an array of `[s, e]` or `undefined`, with `indices.groups`, to `exec`, non-`g` `match` and
  `matchAll` results.

Fixture `m01_methods.ts`. All regexes are made with `new RegExp` from parameters. The probe returns each of these:
- `"a1b2".match(re("\\d", "g"))`;
- `"a1b2".match(re("(\\d)"))` (all of `[...]`, `index`, `input`);
- `"a1b2".match(re("x", "g"))`;
- `[..."a1b2".matchAll(re("(\\d)", "g"))]` mapped to `[m[0], m[1], m.index]`;
- `"a1b2".matchAll(re("\\d"))` caught, printing `e.name`;
- `"a-b-c".replace(re("-", "g"), "+")` and `"a-b-c".replace(re("-"), "+")`;
- `JSON.stringify("😀".replace(re("", "gu"), "-"))` and `JSON.stringify("😀".replace(re("", "g"), "-"))`;
- `"abxd".replace(re("x*", "g"), "-")`;
- `JSON.stringify("😀".split(re("", "u")))` and `JSON.stringify("😀".split(re("")))`;
- `"a,b;c".split(re("[,;]"))` and `"a1b".split(re("(\\d)"))`;
- `"aXbx".split(re("x", "i"))`;
- `"x2026-12".match(re("(?<y>\\d{4})-(?<m>\\d{2})", "d"))`: `[0]`, `index`, `groups`, `indices`, `indices.groups`;
- `"aaa".match(re("a", "gy"))` and `"baa".match(re("a", "gy"))`;
- a `g` regex: `lastIndex` set to 2 by `exec` twice, then `"aaa".replace(r, "b")`, then `r.exec("aaa").index`. The
  `lastIndex` write itself is T11, so drive the state with `exec` calls only.

Test `answers_as_node`. Done when green, with the B3 closure parity passing.

## DR-T11: properties, `lastIndex` writes and value kind [sonnet]
Serves: DR12, DR10 (`lastIndex` writes), DR4 (non-number `lastIndex`).
Files: `python/crabpot/runtime.py` (`_js_get`, property writes, `_js_str`, `_js_typeof`, `_js_json`, the
subset-value tuple near `_JsPrototype`, method-name lookup), `src/lower.rs` (only if a property write on an
unknown receiver does not reach the runtime setter), `tests/dr_props.rs`, `tests/fixtures/dr/p01_props.ts` (+ `.node.txt`).

Build:
- `_JsRegExp` answers `source` (EscapeRegExpPattern: `/` outside a class becomes `\/`, an already escaped `\/`
  stays, line terminators become `\n \r \u2028 \u2029`, and empty becomes `(?:)`). It also answers `flags`, the
  eight booleans and `lastIndex`. Its methods are `test`, `exec` and `toString`.
- Writing `lastIndex` with a number stores it, and ToLength runs at exec (`-1` → 0, `1.7` → 1). Writing any other
  value refuses.
- `_js_str` / `String(r)` / a template give `/source/flags`. `typeof` is `"object"`. `JSON.stringify(r)` is `{}`.
  A `_JsRegExp` is a subset value at the crossing.
- Reading other keys gives `undefined`, as for an object.
- B3 regex reads stay refused.

Fixture `p01_props.ts`:
- `source` of `"a/b"`, `"[/]"`, `"\\/"`, `"\n"`, `"\r\u2028\u2029"` and `""`;
- `String(new RegExp("a/b", "gu"))`, and `` `${new RegExp("x", "y")}` ``;
- `flags` of `new RegExp("a", "yigsmd")`, and the eight booleans of that regex and of `new RegExp("a")`;
- `lastIndex` as Node shows it in this sequence: `r = new RegExp("a", "g"); r.lastIndex = 5;
  "aaa".replace(r, "b"); r.lastIndex` → 0. Then `r.lastIndex = 2`, `"aaa".match(r)`, `r.lastIndex`. Then
  `r.lastIndex = 1`, `r.test("xa")`, `r.lastIndex`. Then `s = new RegExp("a"); s.lastIndex = 3; s.test("a");
  s.lastIndex` → 3. Then `t.lastIndex = 1.7` and `t.lastIndex = -1` with `exec` indices;
- `typeof`, `JSON.stringify(r)`, `JSON.stringify({ r })`, `r === r`;
- `new RegExp(r).source` and `.flags` for `r = new RegExp("x", "g")`; `new RegExp(r, "i").flags`;
- `new RegExp(null).source`, `new RegExp(12).source`, `new RegExp("x", null)` caught (message).

Tests:
- `answers_as_node`.
- `last_index_non_number`, in `tests/dr_refusals.rs`: `r.lastIndex = "1"` refuses.

Done when green, with the B3 closure parity passing.

## DR-T12: literal routing through oxc, compile-time refusals, J86 fallback [sonnet]
Serves: DR8, DR4 (literal `v` and `\p`), DR1 (template fallback).
Files: `src/lib.rs` (the `Parser::new` call in the compile path:
`.with_options(ParseOptions { parse_regular_expression: true, ..ParseOptions::default() })`), `src/lower.rs`
(`fn regex`, `dynamic_regex`, the hoisting of `_JS_REP_<n>` beside `_JS_RE_<n>`), `tests/dr_literal.rs`,
`tests/fixtures/dr/l01_literal.ts` (+ `.node.txt`), and the existing tests listed below.

Build:
- `fn regex`: when the flags are within {`g`, ASCII `i`} and `translate_regex` returns `Ok`, keep today's code
  path, byte for byte.
- Otherwise, if the flags contain `v`, or `u` with a `\p` or `\P` escape (scan escapes in the source, skipping
  `\\`), refuse with `regex flag v` / `regex property escape \p`.
- Otherwise emit the module constant `_JS_REP_<n> = _js_regexp_program_literal(<source>, <flags>)`, deduplicated
  like `regexes`. `_js_regexp_program_literal` turns a SyntaxError into the load-time refusal (DR8.2). The
  expression is `_js_regexp_fresh(_JS_REP_<n>)` and carries no `is_regex` fact.
- `regex_pattern` and `regex_consts` ignore the new literals. The runtime branch handles `replace`.
- `dynamic_regex`: a template that J86's `translate_regex` refuses falls back to the general path. The template is
  lowered as a string expression and passed to `_js_regexp_new(<template>, _JS_UNDEFINED)`.
- oxc's syntax errors for invalid literals now replace crabpot's own regex-syntax refusals.

Update these existing tests:
- `tests/refusals.rs` `regex_python_cannot_compile` and `regex_range_out_of_order`. A pattern Node accepts (`(?=a)*`,
  `[a-\d]`, `a{99999}`, `a{,2}`, `{`, `]`, `\B`) moves to an answers-as-Node case in `l01_literal.ts`. A pattern
  Node rejects (`a**`, `(`, `[z-a]`, `[😀-😂]`, `a{3,2}`) asserts the oxc syntax-error refusal, by line prefix and
  `syntax error`.
- `tests/g7_2.rs`: the `u` refusal assertion becomes a parity check of the same regex.
- `tests/j103_u6.rs` (lines ~683–703): non-ASCII `i`, `m` and `iu` literals now answer. Move them into
  `l01_literal.ts`. Keep a refusal test for `/a/v`.
- `tests/j103_ux3.rs`: the `regex_empty_iterations_and_repeated_captures_are_refused` cases now answer as Node, as
  literals and as templates. Rename the test `..._answer_as_node`, with pinned Node output.

Fixture `l01_literal.ts` uses `test` and `exec` on literals:
- `/\u{1F600}/u`, `/^.$/u` and `/^.$/` on `😀`;
- `/[😀]/u`, `/(?<y>\d{4})/d`, `/a/y` in a function called twice (fresh `lastIndex` per evaluation:
  `function f(s){ return /a/y.test(s) }`, `f("a")`, `f("a")` → both true);
- `/a$/m`, `/./s`, `/\B/` on `""`, `/[]/`, `/(?<n>a)\k<n>/`, `/(a*)*/`;
- `/\u017f/i` on `s`, `/\u212a/iu` on `k`;
- the cases moved in from the four updated tests.

Tests:
- `answers_as_node`.
- `fresh_per_evaluation`.
- `early_error_refused`: `/(/u` is refused at compile time.
- `literal_refusals`: `/a/v` and `/\p{L}/u` are refused with the messages above. `/\p{L}/` (non-`u`) answers as
  Node.

Run the B3 closure parity. Then compile the 83-file closure at this HEAD and at 00e5936, and `diff -r` the emitted
modules, runtime excluded. The diff must be empty. Done when green.

## DR-T13: AT2, syntax agreement between Node, the runtime parser and oxc [sonnet]
Serves: DR9, DR3.
Files: `tests/dr_agreement_syntax.rs`, `tests/fixtures/dr/syntax_corpus.json` (+ `.node.jsonl`), and
`src/lib.rs` (`#[doc(hidden)] pub fn regex_literal_verdict(pattern: &str, flags: &str) -> Result<(), String>`).
That function parses `/<pattern>/<flags>;` with oxc and `parse_regular_expression` on.

Build: grow the corpus to at least 300 cases:
- T1 and T9 cases;
- every R1–R22 pattern with its flags;
- X1–X4 with `""` and `u`;
- every table-M reason;
- at least 40 Annex B cases;
- 120 generated cases: the T2 generator, seed 4848, each under `""` and `u`.

Tests:
- `runtime_parser_agrees_with_node`: every case agrees, with spec DR9's rules.
- `oxc_agrees_with_node`: for every case whose pattern has no `/` or line terminator (so it can be written as a
  literal), oxc's accept or reject equals Node's. The known exceptions are a `const` list in the test, each with a
  one-line reason. Each exception's crabpot outcome must be loud: a compile refusal, or a load-time refusal.

Done when green. Report the exception list.

## DR-T14: parity scenarios and the R1–R22 rows [sonnet]
Serves: DR13, DR14, DR10 (fast equals engine).
Files: `tests/dr_parity.rs`, `tests/dr_rows.rs`, `tests/fixtures/dr/e01_invalid.ts`, `tests/fixtures/dr/x01_real.ts`,
`tests/fixtures/dr/f01_flags.ts`, `tests/fixtures/dr/rows.json` (+ pins), `tests/dr_fast_path.rs`.

Tests:
- `dr_parity.rs::flags_as_node`. `f01_flags.ts` builds `new RegExp(p, f)` from parameters for each flag alone (`d`,
  `g`, `i`, `m`, `s`, `u`, `y`) and for `gu gi gm gs gy gd iu mu su yu du gimsuy dgimsuy`. It runs each on these
  pattern and subject pairs:
  - `a.` on `"xA\nb"`;
  - `^b` on `"a\nb"`;
  - `(?<n>\w)` on `"é1"`;
  - the empty pattern on `"😀"`.

  For each it pushes `.flags` and the `exec` results, run twice: `index`, `[0]`, `groups` and `indices` where `d`.
  It also pushes `lastIndex` after each run.
- `dr_parity.rs::invalid_as_node`. `e01_invalid.ts` runs `new RegExp(p, f)` in `try`/`catch` for 30 invalid
  patterns taken from table M's corpus cases (patterns from parameters). It pushes `[e.name, e instanceof
  SyntaxError, e.message]`, and `String(e)` for 5 of them.
- `dr_parity.rs::real_patterns_as_node`. `x01_real.ts` runs X1–X4 × 10 subjects each: valid, invalid, astral
  (`"a😀"`, `"😀"`), lone surrogates (`"\ud800"`, `"a\udc00"`), the empty string, trailing `"\n"`, and uppercase
  hex. It uses `test`, `exec(...)?.[0]` and `match`.
- `dr_rows.rs::research_rows`. `rows.json` holds each research row's JS expressions as written in
  `docs/research/dependencies-and-regex.md` Appendix A, as dynamic `new RegExp` where the row uses a literal, plus
  the literal form. The verdicts are: answer for every row except R10, and R18's `v` half, which refuse.
- `dr_fast_path.rs::fast_equals_engine`. For X1–X4 × 40 subjects (generated: valid values with one unit mutated to
  each of `g`, `G`, `-`, `"\n"`, `"\ud800"` and `"😀"`, and truncations), the `exec` results and the `lastIndex`
  sequence with `gu` are equal between `force_engine=True` and the fast path.

Done when green.

## DR-T15: budgets [sonnet]
Serves: DR16.
Files: `tests/dr_budget.rs`, `scripts/dr-bench.py`.

Tests:
- `dr_budget.rs::runtime_size`: `crabpot::RUNTIME.len() <= 450_000`, and the shipped form is at most 290,000 bytes. *(Superseded by DR-T15: the shipped limit is 305,000 bytes, measured
  300,307, by owner ruling "ถ้าจำเป็นก็ขยับได้"; `crabpot::RUNTIME` stays at 450,000, measured 442,359 after the T15 trim
  from 446,960. The shipped size before the trim was not recorded.)*
  Use the same `shipped` call `--emit-runtime` makes.
- `dr_budget.rs::deep_input_no_recursion`: T6's case, kept here as the budget's proof.
- `dr_budget.rs::backtrack_cap` (also referenced by DR4): `(?:a|b)*c` with `s` on `"ab" * 600_000` with no `c`. It
  pushes more than the cap (1,000,000 entries here; 16,000,000 integers since DR-T15) and must refuse with the cap message, not raise `MemoryError` or
  `RecursionError`.

`scripts/dr-bench.py` (run by hand, `python3.15 scripts/dr-bench.py`) prints a median of 5 for each line of spec
DR16 and checks it against the budget:
- import time of the runtime, compared with an `--emit-runtime` of 00e5936 built in a scratch worktree;
- the fast-path X1–X4 `test` with a warm cache;
- the engine on X3;
- `^a*$` on 1,000,000 `a`;
- `(?:a|b)*c` on 100,000 units.

Record the transcript in the report. If a budget fails, report DONE_WITH_CONCERNS with the numbers. Do not loosen
the spec.

## DR-T16: documentation [sonnet]
Serves: DR18.
Files: `docs/compiler/subset.md`, `docs/research/dependencies-and-regex.md` (one line linking the spec under
"Recommendation"), `ROADMAP.md` (only if it lists regex limits).

Write:
- The subset rows from each task report's subset text.
- The regex literal row: B3 set unchanged, everything else `_JsRegExp`.
- A new `new RegExp(p, f)` row.
- An "Engine and fast path" paragraph quoting FP-0 and FP-U.
- The refusal list, quoted exactly as emitted.
- Remove the obsolete lines named in spec DR18.

Check: `grep -n` each quoted refusal string in `src/lower.rs` and `python/crabpot/runtime.py`. Each must exist.
Done when the docs diff is reviewed against the spec and the grep check passes. The gates must stay green.

## DR-T17: closing gates, B3 non-regression and R16 again [sonnet]
Serves: DR17, DR15, DR16 (transcript).
Files: `docs/adlc/dr-r16.md` (append the final run), `docs/adlc/b3-coverage.md` (re-recorded).

Steps (amended by DR-T12F1: byte-identity with 00e5936 is retired, because every regex literal now takes the
run-time path and DR changed the emitted regex form):
1. Gates.
2. B3 closure `parity`: 61/61, and `evidence`: PASS.
3. Re-record the B3 coverage (`docs/adlc/b3-coverage.md` and the sha256 values the closure script prints) at the
   final HEAD, with a one-line note that DR changed the emitted regex form.
4. R16 replay exactly as T5, appended to `docs/adlc/dr-r16.md`: 72/72, fingerprint, import scan.
5. `scripts/dr-bench.py` transcript.
6. `git status` is clean apart from the known untracked `out_*` directories.

Report every number. Done when all steps pass. The whole-issue review (opus) follows; it is not a task here.

---

## Task index

| id | title | files | requirements |
|---|---|---|---|
| DR-T1 | runtime parser (`u` mode), flags, table M | runtime.py, tests/dr_parser.rs, tests/dr_support/*, tests/fixtures/dr/{pin.mjs, syntax_corpus.json} | DR2, DR3, DR4 |
| DR-T2 | fast translator, FP-U, AT1 | runtime.py, src/lib.rs, tests/dr_agreement_fast.rs, tests/dr_fast_path.rs | DR6, DR7 |
| DR-T3 | `_JsRegExp`, constructor, `lastIndex`, test/exec | runtime.py, tests/dr_object.rs, fixtures/dr/object_cases.json | DR1, DR10, DR11 |
| DR-T4 | lower `new RegExp(p, f)` | src/lower.rs, tests/dr_dynamic.rs, tests/dr_refusals.rs, fixtures/dr/d01_dynamic.ts | DR1, DR4 |
| DR-T5 | R16 replay 72/72 (early) | docs/adlc/dr-r16.md (+ harness, uncommitted) | DR15 |
| DR-T6 | engine VM core | runtime.py, tests/dr_engine.rs, fixtures/dr/engine_core.json | DR5.1–5.3, DR16 |
| DR-T7 | backrefs, lookaround, named groups, modifiers | runtime.py, tests/dr_engine.rs, fixtures/dr/engine_groups.json | DR5.4–5.6, DR5.8 |
| DR-T8 | case folding (both modes), fold check | runtime.py, tests/dr_engine.rs, tests/dr_fold_check.rs, tests/dr_refusals.rs, fixtures/dr/{engine_fold.json, pin_fold.mjs} | DR5.7, DR4 |
| DR-T9 | Annex B grammar, remaining messages | runtime.py, tests/dr_parser.rs, fixtures/dr/{syntax_corpus, engine_annexb}.json | DR3, DR9 |
| DR-T10 | string methods and `d` on `_JsRegExp` | runtime.py, tests/dr_methods.rs, fixtures/dr/m01_methods.ts | DR11, DR10 |
| DR-T11 | properties, `lastIndex` writes, value kind | runtime.py, (src/lower.rs), tests/dr_props.rs, tests/dr_refusals.rs, fixtures/dr/p01_props.ts | DR12, DR10, DR4 |
| DR-T12 | literal routing via oxc, refusals, J86 fallback | src/lib.rs, src/lower.rs, tests/dr_literal.rs, fixtures/dr/l01_literal.ts, 4 updated tests | DR8, DR4, DR1 |
| DR-T13 | AT2 syntax agreement | tests/dr_agreement_syntax.rs, fixtures/dr/syntax_corpus.json, src/lib.rs | DR9, DR3 |
| DR-T14 | parity scenarios, R1–R22 rows, fast = engine | tests/dr_parity.rs, tests/dr_rows.rs, tests/dr_fast_path.rs, fixtures/dr/{e01_invalid, x01_real, f01_flags}.ts, rows.json | DR13, DR14, DR10 |
| DR-T15 | budgets | tests/dr_budget.rs, scripts/dr-bench.py | DR16, DR4 |
| DR-T16 | documentation | docs/compiler/subset.md, docs/research/dependencies-and-regex.md | DR18 |
| DR-T17 | closing gates, B3 non-regression, R16 again | docs/adlc/dr-r16.md | DR17, DR15, DR16 |

Coverage check: each of DR1 to DR18 appears in at least one row.
