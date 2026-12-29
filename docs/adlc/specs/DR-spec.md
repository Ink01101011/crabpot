# DR spec: dynamic RegExp and the `u` flag

Issue: [crabpot #48](https://github.com/Ink01101011/crabpot/issues/48). Branch: `feat/dynamic-regexp` (off
`experimental/adlc`). Research: [`docs/research/dependencies-and-regex.md`](../../research/dependencies-and-regex.md)
(rows R1–R22 below are that document's rows). Plan: [`docs/adlc/plans/DR-plan.md`](../plans/DR-plan.md).

This spec is binding for every DR task. Each task names the requirements it serves. #48 is done only when every
requirement below has passing proof. DR19–DR21 were added by DR-SP2 for the owner's
rulings of 2026-12-20.

## Contract

- **Answers as Node.** The generated Python, run on CPython 3.15, gives byte-identical output to Node 26.13.0
  running the same TypeScript. Node 26.13.0 uses ICU 78.3 and Unicode 17.0. Python 3.15.2's `unicodedata` is also
  at Unicode 17.0.0.
- **Refusal.** A construct crabpot cannot answer as Node is refused. A static construct (a regex literal, a call
  shape) is refused at compile time, with the compiler's usual `unsupported ...` line. A dynamic one (a pattern or
  flag string known only at run time) is refused at run time by `raise TypeError("crabpot: ... is outside the
  subset")`. This is the mechanism the `localeCompare` non-ASCII refusal uses (`_js_m_localeCompare` in
  `python/crabpot/runtime.py`). `_js_catch` re-raises it, so a generated `catch` never sees it. The refusal is
  therefore uncatchable and stops the program.
- **Never** a silent wrong answer. **Never** a catchable error where Node answers. Where Node throws, crabpot throws
  the same catchable error or refuses.
- **Owner principle (2026-12-19).** crabpot never asks for a change to the compiled source or to its dependencies. An
  ordinary construct is covered by the compiler and runtime. No project names go into `src/` or the runtime.

## Plan-time measurement (crabpot 00e5936, ex-workflow 4c787ac)

I staged ex-workflow `src/` with `git archive 4c787ac` and replaced only `validate.ts:132`'s
`new RegExp(schema.pattern, "u")` with a literal. The R16 set (`src/schema/*.ts`, `src/common/adlc/*.ts`,
`src/common/independence.ts`, `src/core/errors.ts`, non-test) then compiles with **0 refusals**. Next, I
hand-patched the emitted `validate.py` to match the four schema patterns correctly. With that patch, the R16 replay
(`.shiftwork/dynre/harness/`, with the `document`/`report` branches ported) printed **72/72** lines identical to
Node. So the dynamic `u` regex is the only thing between crabpot and R16 72/72. These are the four real patterns:

| # | Pattern (`new RegExp(p, "u")`) |
|---|---|
| X1 | `^([0-9a-f]{40}\|[0-9a-f]{64})$` |
| X2 | `^[A-Za-z0-9][A-Za-z0-9._-]*$` |
| X3 | `^sha256:[0-9a-f]{64}$` |
| X4 | `^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}\.\d{3}Z$` |

## Architecture (binding)

The controller's ruling is **engine plus a proven fast path**.

1. **Two representations.**
   - *Amended by DR-T12F1 (controller ruling).* Every regex literal is a `_JsRegExp`: the old `_JS_RE_<n>` shared
     `re` objects are retired, because a shared object gave a silent wrong identity (`===`, `Set`, `Map`,
     `includes`, loops, class fields, exports) and refused everyday code (`/x/g.test(s)`, the `exec` loop). The
     compile-time `translate_regex` stays only as the fast path's own translation, behind a fresh object. The J86
     `new RegExp(`template`)` form that `translate_regex` accepts is unchanged (`_js_regexp_dynamic`).
   - *Every other regex is a `_JsRegExp`.* This covers every `new RegExp(...)` outside J86 and every literal outside
     the B3 set. A `_JsRegExp` is a runtime object. It holds an immutable compiled *program* (source, flags, parsed
     pattern, and the chosen matcher) and its own `lastIndex`.
2. **One decider.** For every `_JsRegExp`, the Python runtime parses the pattern, validates it, decides between the
   fast path and the engine, and compiles it. One function does this: `_js_regexp_program(source, flags)`. Dynamic
   patterns and literals call the same function. A literal calls it once, at module import, for a hoisted program
   constant. The Rust compiler decides nothing about `_JsRegExp` matching. For literals it only (a) rejects early
   errors and (b) refuses the deferred features (DR8).
3. **Fast path.** It uses `re` over UTF-16 code units, compiled with `re.ASCII`, and is chosen only under DR6.
   Otherwise the **engine** runs: a port of ECMA-262 §22.2.2 backtracking semantics in pure-stdlib Python, run as
   a VM with an explicit backtrack stack.
4. **Agreement tests** keep the parts in step. AT1 checks that the runtime fast translator agrees with Rust
   `translate_regex` (DR7). AT2 checks that the runtime parser agrees with Node and with oxc on syntax (DR9). DR10
   checks that the fast path agrees with the engine on the same inputs.

## Scope edge

### Covered by this issue

- **Flags:** `d g i m s u y`, in any combination except `u` with `v`.
- **Syntax:** the full ES2025 Pattern grammar in `u` mode, and the Annex B grammar (B.1.2) in non-`u` mode. This
  includes:
  - alternatives, assertions `^ $ \b \B`, lookahead, and variable-length lookbehind;
  - greedy and lazy quantifiers, including `{n}`, `{n,}` and `{n,m}` up to 2^53;
  - capture groups, non-capture groups, named groups, ES2025 duplicate named groups, and modifier groups
    `(?ims-ims:...)`;
  - decimal and named backreferences;
  - classes with ranges and class escapes, `[]`, `[^]`;
  - escapes `\d \D \w \W \s \S \f \n \r \t \v \cX \0 \xHH \uHHHH`, plus `\u{...}` and surrogate-pair `\uHHHH\uHHHH`
    under `u`;
  - identity escapes, and Annex B legacy octal, `\8`, `\9`, lone `{ } ]`, and quantified lookahead.
- **Case-insensitive matching**, both modes: non-`u` Canonicalize (toUppercase) and `u` simple case folding.
- **Object behaviour:** `lastIndex` state, and `test`, `exec`, `String.prototype.match`, `matchAll`, `replace` and
  `split`. These work on a `_JsRegExp` wherever the subset already accepts them on a literal regex (DR11).
- **Properties:** `source`, `flags`, the eight flag booleans, `lastIndex`, `toString`, and string conversion (DR12).

### Refused (deferred, explicit)

| Construct | Literal | Dynamic | Why |
|---|---|---|---|
| flag `v` (R18 first half) | compile-time refusal `regex flag v` | run-time refusal `crabpot: the RegExp flag v is outside the subset` (after the flag string validates) | set notation and string properties need Unicode property tables |
| `\p{...}` / `\P{...}` under `u` (R10), valid or not | compile-time refusal `regex property escape \p` | run-time refusal `crabpot: a RegExp property escape \p{...} is outside the subset` | no property tables ship. Refusing an invalid name, where Node throws, is allowed |
| `RegExp(...)` called without `new` | compile-time refusal (unchanged) | n/a | a separate call shape. Follow-up |
| *(retired by DR-T12F1)* `new RegExp(r)` / `new RegExp(r, f)` where `r` is a regex literal | n/a | answers as Node: every literal is a `_JsRegExp` that keeps its source | the `crabpot: new RegExp of a regex compiled to re ...` refusal no longer exists |
| a modifier group that changes `i` around anything but bare literal characters (DR5.6) | run-time refusal where the literal is evaluated | run-time refusal at construction | V8's tiers answer it differently |
| `new RegExp(...)` with a spread argument or more than two arguments | compile-time refusal | n/a | rare. Arity edge |
| `.test` / `.exec` / `lastIndex` on a `g` literal | answers as Node (amended by DR-T12F1: every literal is a `_JsRegExp`) | n/a | the J91-3 refusal is retired |
| a match whose backtrack stack and undo log would pass 16,000,000 integers (128 MB; was 1,000,000 entries before DR-T15) | n/a | run-time refusal `crabpot: a RegExp that backtracks this deep is outside the subset` | V8's limit is different and unknown. Never hang the stack |
| pattern nesting deeper than 256 groups/classes | compile-time refusal (literal) | run-time refusal | parser recursion bound |
| a non-ASCII case-insensitive comparison when `unicodedata.unidata_version != "17.0.0"` | n/a | answers as Node (J105-PY1: the fold is a Unicode 17.0 table, not the running Python's) | the refusal is retired |
| `$` substitutions or a function replacement in `replace`; `replaceAll` of a regex; `split` with a limit; `search` if the subset refuses it for literals | unchanged | unchanged | existing subset rules. Not widened here |
| `lastIndex` written with a value that is not a number | n/a | run-time refusal at the write | ToLength of an object needs valueOf |
| a non-sticky `u` pattern anchored at the end and not at the start, with a bracket class that can match an astral character, on a subject with a surrogate | n/a | answers as Node: V8 starts the search at the length less its count of the longest match (a bracket class counts one unit) when that count is below 1024 and the source has no unit above U+00FF; the runtime copies it (J105-RXX, `_js_re_v8_from_end`, `tests/dr_regex_end_start.rs`) | was a run-time refusal until J105-RXX |
| `\k<name>` of a duplicated name written inside one of the groups it names | n/a | run-time refusal `crabpot: a RegExp backreference to a name from inside one of its groups is outside the subset` | listed in `subset.md` (DR18) |
| a pattern character beyond the code units that the matcher cannot take | n/a | run-time refusal `crabpot: a RegExp pattern character beyond the code units is outside the subset` | listed in `subset.md` (DR18) |
| any other construct the matcher does not take | n/a | run-time refusal `crabpot: this RegExp syntax is outside the subset` | catch-all; listed in `subset.md` (DR18) |
| lookarounds nested too deeply for the matcher | n/a | run-time refusal `crabpot: a RegExp with lookarounds nested this deeply is outside the subset` | recursion bound; listed in `subset.md` (DR18) |
| *(DR19)* catastrophic backtracking without backreferences or lookaround | n/a (speed only) | answered, memoized (DR19) | Node is exponential there; crabpot is linear on the engine (a pattern on the fast path keeps Python `re`'s cost, DR6 routing). Answers unchanged. *Amended by DR-T17.* |
| *(DR20)* a function or class turned into a string whose source text the sidecar does not identify (a nested function or lambda under mypyc, a qualname collision, a stale or missing sidecar, TypeScript syntax outside the strip corpus, a class with a static `toString`/`valueOf`) | n/a | run-time refusal `crabpot: String() of a function whose source text is not known is outside the subset` | the text cannot be told soundly. Everything else answers as Node (DR20) |
| *(DR20, unchanged)* a method read as a value, `.bind`, a built-in function as a value | compile-time refusal (unchanged) | n/a | not in the subset. A bound function would print `function () { [native code] }` once `.bind` is added |

### R1–R22 mapping

| Row | Status | Requirement |
|---|---|---|
| R1 `\d` u, R2 `\w` u, R3 `\s`, R4 `\b` | covered (ASCII `\d \w`, JS `\s` set, `\b` over `\w`) | DR5 |
| R5, R13 case folding | covered (both modes, version guard) | DR5.7 |
| R6 `.` / `s`, R7 `$`, R7b `^` with `m` | covered | DR5 |
| R8 named groups | covered | DR3, DR5 |
| R9 `\u{...}` | covered under `u`. Without `u`, `\u{61}` is `u` repeated 61 times (Annex B) | DR3 |
| R10 `\p{L}` | **refused** | DR4 |
| R11 variable lookbehind, backward captures | covered | DR5.5 |
| R12 non-participating backreference, forward reference | covered | DR5.4 |
| R12b captures reset per iteration | covered | DR5.3 |
| R14 empty-match advance with `g`/`u` | covered | DR10, DR11 |
| R15 sticky / `lastIndex` | covered | DR10 |
| R16 `[]`, `[^]` | covered | DR5 |
| R17 `\A`, `\Z` | covered (identity escapes without `u`; SyntaxError with `u`) | DR3 |
| R18 | `d` covered (DR11), `v` **refused** (DR4) | DR4, DR11 |
| R19 astral without `u` | covered (code units) | DR5.1 |
| R20 `{,2}` literal | covered (Annex B) | DR3 |
| R21 `\cJ`, `\0`, `[\b]` | covered | DR3, DR5 |
| R22 `(?i)a` SyntaxError, `(?i:a)` | covered (modifiers) | DR3, DR5.6 |

"R16" means the research row only in this table. Everywhere else in this spec and the plan, **R16** means the
ex-workflow B2 R16 replay (DR15).

## Requirements

Each requirement has one proof: a named cargo test, or a named script run whose transcript the task records.
"Pinned" means the expected value is Node 26.13.0's output, committed beside the test and produced by a committed
`node` script. Nobody types expected values in by hand.

### DR1: Dynamic construction
`new RegExp()`, `new RegExp(p)` and `new RegExp(p, f)` with any expressions compile to `_js_regexp_new(p, f)`.
Absent arguments are `_JS_UNDEFINED`. A pattern `undefined` is the empty pattern. Its `source` is `(?:)`. A
`_JsRegExp` pattern gives its source, and its flags too when `f` is `undefined`. Any other value goes through
`_js_str`. Flags `undefined` are `""`, and any other value goes through `_js_str`. Each call answers a fresh
`_JsRegExp` with `lastIndex` 0. The program is shared through a bounded cache of 512 entries keyed by
`(source, flags)`. When the cache is full, the oldest entry is dropped. A J86 template with no flags argument keeps
its J86 emission. A template that J86 refuses, or one with a flags argument, takes the general path.
Proof: `tests/dr_dynamic.rs` (`answers_as_node` over `tests/fixtures/dr/d01_dynamic.ts`, pinned).

### DR2: Flags
The flag string validates as ECMA-262 does: every character is in `dgimsuvy`, there are no repeats, and not both `u`
and `v`. Otherwise crabpot throws a catchable `SyntaxError` with V8's message
`Invalid flags supplied to RegExp constructor '<flags as given>'`. `.flags` lists the flags in the order `dgimsuvy`.
Proof: `tests/dr_parser.rs` (`flags_as_node`, pinned cases in `tests/fixtures/dr/syntax_corpus.json`).

### DR3: Pattern syntax and early errors
The runtime parser accepts exactly the patterns Node accepts, in each mode. An invalid pattern throws a catchable
`_JsRegExpSyntaxError`. It is a subclass of `_JsSyntaxError`, so `e.name === "SyntaxError"` and
`e instanceof SyntaxError` hold. Its `message` is V8's
`Invalid regular expression: /<source as given>/<flags in dgimsuvy order>: <reason>`. `<reason>` comes from table M
below. Every entry in M is pinned by at least one corpus case. An error the parser detects with a reason that is not
in M still throws the SyntaxError, but reading its `message` (or converting it to a string) is refused, as
`_JsJsonParseError` does.

Table M. Each reason was checked against Node 26.13.0 at plan time:
`Unterminated group`, `Unmatched ')'`, `Nothing to repeat`, `Invalid quantifier`, `Incomplete quantifier`,
`numbers out of order in {} quantifier`, `Lone quantifier brackets`, `Range out of order in character class`,
`Unterminated character class`, `Invalid character class`, `Invalid escape`, `Invalid Unicode escape`,
`Invalid decimal escape`, `Invalid capture group name`, `Duplicate capture group name`, `Invalid named reference`,
`Invalid named capture referenced`, `Invalid group`, `Invalid flag group`, `Repeated flag in flag group`,
`\ at end of pattern`.

When a pattern has more than one error, the parser reports the error V8 reports. It follows V8's order: one
left-to-right pass, with the named-reference check after the pass. The corpus holds at least 15 patterns with two
errors each.
Proof: `tests/dr_parser.rs` (`syntax_as_node`) over `tests/fixtures/dr/syntax_corpus.json` (at least 300 cases, each
with Node's verdict pinned).

### DR4: Deferred features and resource limits refuse loudly
Each row marked refused in the scope edge refuses as stated: at compile time for a literal, and with the uncatchable
run-time refusal for a dynamic pattern. A JS `try { ... } catch {}` around the construction does not stop the
refusal. The process exits non-zero with `crabpot:` on stderr.
Proof: one test per row.
- Dynamic `v`, `\p` and nesting: `tests/dr_parser.rs::refusals`.
- `regexp_call`, `spread_args`, `b3_regex_as_pattern` and `try_catch_does_not_catch`: in `tests/dr_refusals.rs`.
- `unicode_version_guard` and `last_index_non_number`: also in `tests/dr_refusals.rs`.
- `backtrack_cap`: in `tests/dr_budget.rs`.
- Literal `v` and `\p`: `tests/dr_literal.rs::literal_refusals`.

### DR5: Engine semantics
The engine implements ECMA-262 2025 §22.2.2 for every covered construct. These points are named because Python's
`re` differs on them:
1. Without `u`, matching runs over UTF-16 code units: astral characters are two units, and lone surrogates are
   matched as written. With `u`, it runs over code points. A surrogate pair is one character, and a lone surrogate
   is a character (R19, R9).
2. `\d \w` are ASCII. `\s` is the JS set (`JS_SPACE_CLASS`). `\b \B` use `\w`, extended under `iu` to characters
   whose simple case fold is in `\w` (`/\w/iu` matches U+017F and U+212A). `.` excludes `\n \r U+2028 U+2029`
   unless `s` is set. `$` is end of input unless `m` is set. `^`/`$` with `m` treat all four line terminators as
   line ends (R1–R4, R6, R7, R7b).
3. RepeatMatcher: each iteration clears the captures inside the quantified atom. An iteration that matched the empty
   string after the minimum is met fails (R12b, `(a*)*` on `b` → `["", undefined]`, `(a*)+` on `b` → `["", ""]`).
4. A backreference to a group that did not participate, or that has not closed yet (a forward reference), matches
   empty (R12). Under `i` the backreference compares canonicalised characters.
5. Lookahead and lookbehind are atomic. Lookbehind matches backwards, so captures inside take the rightmost-first
   split (R11: `(?<=(\d+)(\d+))$` on `1053` → `["", "1", "053"]`). Captures from a positive lookaround persist.
   Captures from a negative one do not.
6. Modifier groups change `i`, `m` and `s` only inside the group (R22).
   *Amended by DR-T14, DR-T14F1 and DR-T16.* A modifier group that changes `i` (`(?i:` while `i` is off, `(?-i:`
   while `i` is on) is refused at construction (run time for a dynamic pattern, where the literal is evaluated for a
   literal) with `crabpot: a RegExp modifier group that changes the flag i around anything but literal characters
   (V8's regexp tiers answer it differently) is outside the subset`. The one exception is a body made only of bare
   literal characters, unquantified, not inside a capture group, a lookaround or a quantified group, and with no
   nested group. In a `u` pattern a bracket class, `\w` or `\W` written after such a group is refused too. The
   reason: V8 answers these patterns differently per regexp tier and as the process ages, for example
   `/(?i:\b)(.)\1/u.exec("aA")` is `null` by default and `["aA","a"]` unoptimized. The evidence is empirical (250 of
   190,080 nested grid cases disagree; the earlier "8.3M clean" claim is withdrawn). The test
   `v8_tiers_still_disagree_on_those_patterns` (`tests/dr_test262.rs`) fails on purpose once V8 fixes this, which
   says the refusal may be lifted. Groups that change only `m` or `s` are unaffected.
7. Canonicalize, non-`u`: `ch.upper()` when the result is one code unit and does not map a non-ASCII unit to ASCII.
   Otherwise `ch` (R5: `/[a-z]/i` does not match U+017F). Canonicalize, `u`: simple case folding (CaseFolding.txt
   `C` and `S`). crabpot derives it from Python's `str.casefold()`/`str.lower()`, with a fixed exception table of
   at most 200 entries (R13: `/\u212a/iu` matches `k`, and `/ß/iu` does not match `SS`). J105-PY1: the answers are
   tables of Python 3.15.2's (Unicode 17.0) made by `scripts/gen-unidata.py`, so every Python answers alike; the
   DR4 version refusal is retired.
8. Named groups: `groups` is an object with every group name in source order, and `undefined` for a group that did
   not participate. With duplicate names, the name takes the participating group's value.
Proof: `tests/dr_engine.rs`, one test per point (`code_units`, `classes_and_anchors`, `repeat_matcher`,
`backreferences`, `lookaround`, `modifiers`, `fold_nonu`, `fold_u`, `fold_modifiers`, `named_groups`; DR5.7 canonicalisation is the three `fold_*` tests), each over a pinned case file
`tests/fixtures/dr/engine_*.json`. A case is `[pattern, flags, subject, lastIndex]`, and its expected value is
Node's `exec` result serialised by `tests/fixtures/dr/pin.mjs`. Plus `tests/dr_fold_check.rs`: the full-range fold
check (DR5.7) reads a pinned table from `tests/fixtures/dr/pin_fold.mjs`.

### DR6: The fast path, and its proof per row
`_js_regexp_program` chooses the fast path, `re` over code units with `re.ASCII`, only when one of these rows holds.
Otherwise it chooses the engine. Proof obligations are stated per row. A row may widen only by a spec change that
states its proof and a test that pins it.

- **FP-0 (B3 subset).** Flags ⊆ {`g`, `i`}. `i` only when `ascii_pattern(source)` holds. The runtime fast translator
  accepts the pattern, and it accepts exactly what `translate_regex` accepts (DR7). Proof of equivalence: B3's
  existing proofs. This is the rule literals have used since J86 and J103-U6. The text is `translate_regex`'s
  output, prefixed with `(?i)` under `i`.
- **FP-U (`u`, widening).** Flags are `u`, or `u` with `g`. There is no `i`, `m`, `s`, `y` or `d`. The pattern
  passes the `u`-mode parser. Its non-`u` translation passes FP-0. Its least width is at least 1. Every atom's match
  set contains no surrogate (U+D800–U+DFFF) and no astral code point. That means no `.`, no negated class, no
  `\D \W \S`, and no literal, escape or class member at or above U+D800. `\s` is allowed: its set is BMP and has no
  surrogates.
  *Proof.* Under these conditions every atom matches only one non-surrogate BMP code unit, which is the same
  character in both views. So the `u` and non-`u` meanings agree at every position that is not inside a surrogate
  pair. A match of least width ≥ 1 starts at a unit its first atom matched, which is not a surrogate. So no match
  starts inside a pair. That holds for the search loop, for `lastIndex`, and for the `u` rule that moves a mid-pair
  `lastIndex` back to the pair start (the pair is astral, so no atom matches there either). Lookarounds and `\b`
  see a surrogate unit (non-`u`) where `u` sees an astral code point. No atom or word test matches either, so the
  answers agree. `u`'s stricter syntax is checked by the parser before translation. So `u` changes nothing but the
  syntax. X1–X4 all satisfy FP-U.
- Introspection: tests read `r.program.fast` (not `None` on the fast path) and `r.program.engine` (not `None` on the engine). The runtime has no `_js_regexp_path` function.
Proof: `tests/dr_fast_path.rs` (`fp_rows`) asserts the chosen path for a listed corpus (X1–X4 → fast, and each
excluded condition → engine). DR10 proves the fast path and the engine agree.

### DR7: AT1, the fast translator agrees with `translate_regex`
The runtime fast translator `_js_regex_fast(source)` returns the same text as Rust `translate_regex(source)`, or
refuses where it errs. It is compared on the union of these:
- every pattern literal in `tests/refusals.rs`, `tests/j103_u6.rs`, `tests/j103_ux3.rs`, `tests/g7_2.rs` and
  `src/lower.rs`'s `regex_translation`;
- X1–X4;
- 3,000 patterns from a seeded generator (fixed seed, alphabet in the plan).
The ASCII-`i` rule (`ascii_pattern`) is compared the same way. Rust exposes both through
`#[doc(hidden)] pub fn regex_fast_translation(pattern: &str, flags: &str) -> Option<String>` in `src/lib.rs`.
Proof: `tests/dr_agreement_fast.rs` (`fast_translator_agrees`).

### DR8: Literals
1. *(Amended by DR-T12F1.)* No literal keeps the old hoisted `re` object. Every literal, B3 set included, is
   emitted as DR8.2 says. The B3 closure's emitted regex form therefore changes; its non-regression proof is DR17's
   (parity 61/61, `evidence` PASS, the coverage record re-recorded).
2. Every other literal is emitted as a module-level program constant,
   `_JS_REP_<n> = _js_regexp_program_literal(<source>, <flags>)`, which wraps `_js_regexp_program`. Each evaluation of the literal answers a fresh object,
   `_js_regexp_fresh(_JS_REP_<n>)`, as JS makes a new RegExp object per evaluation. A program constant that raises
   a SyntaxError at import is turned into a refusal, `crabpot: regex literal ... rejected` (since 1.1.0 at the literal's first use, `_js_regexp_waits`). AT2 makes this
   unreachable.
3. crabpot parses literals with oxc (`ParseOptions { parse_regular_expression: true }`). A literal Node rejects is
   refused at compile time as a syntax error.
4. The flag `v`, and `\p`/`\P` under `u`, are compile-time refusals (DR4).
5. Literal refusals that only existed because `re` differs (`\B`, named groups, `[]`, repeated captures, non-ASCII
   `i`, flags `m s y d u`, Annex B forms) are lifted: those literals now take the engine.
Proof: `tests/dr_literal.rs` (`answers_as_node` over `tests/fixtures/dr/l01_literal.ts`, pinned; `fresh_per_evaluation`;
`early_error_refused`), plus the updated `tests/refusals.rs`, `tests/g7_2.rs`, `tests/j103_u6.rs` and
`tests/j103_ux3.rs`.

### DR9: AT2, syntax agreement (Node, runtime parser, oxc)
For every `(pattern, flags)` in `tests/fixtures/dr/syntax_corpus.json` (DR3's corpus), three checks hold:
- The runtime parser's verdict equals Node's: accept, or SyntaxError with the same message where the reason is in M.
  A deferred feature may refuse instead.
- oxc's accept/reject verdict, for the corpus cases whose flags a literal can carry, equals Node's. The only
  exceptions are listed in the test with a one-line reason each. Every listed exception is loud: either a
  compile-time refusal of a pattern Node accepts, or a load-time refusal of a literal Node rejects.
- The corpus includes every R1–R22 pattern, X1–X4, every table-M reason, and at least 40 Annex B cases.
Proof: `tests/dr_agreement_syntax.rs` (`runtime_parser_agrees_with_node`, `oxc_agrees_with_node`).

### DR10: RegExp object state, and fast/engine agreement
`lastIndex` follows RegExpBuiltinExec:
- It is read only when `g` or `y` is set.
- The search starts there. `y` anchors the match there.
- Under `u`, a `lastIndex` inside a surrogate pair matches from the pair's start (Node: `new RegExp("","gu")` with
  `lastIndex` 1 on `"😀"` gives index 0, `lastIndex` 0).
- A failure sets it to 0. A success under `g`/`y` sets it to the match end.
- A `lastIndex` past the length fails.
Writes of a number go through ToLength at the next exec. Other writes are refused (DR4).

On a corpus where the fast path applies, a test forces the engine (`_js_regexp_program(..., force_engine=True)`,
test-only) and requires the same `exec` results and `lastIndex` sequence as the fast path.
Proof: `tests/dr_object.rs` (`last_index_as_node`, pinned; R15 row) and `tests/dr_fast_path.rs`
(`fast_equals_engine`, X1–X4 × 40 subjects each, including astral and lone-surrogate subjects).

### DR11: Methods on a `_JsRegExp`
`re.test(s)` and `re.exec(s)` work on a `_JsRegExp`. `exec` returns `index`, `input` and `groups`, plus `indices`
(with `groups`) under `d`. `s.match(re)`, `s.matchAll(re)` (a `g` regex; otherwise JS's TypeError), `s.replace(re,
str)` and `s.split(re)` work too. Each answers as Node with the replacement-string and limit rules the subset
already has. Global iteration steps by AdvanceStringIndex: one code point under `u` and `v`, one unit otherwise
(R14: `"😀".split(new RegExp("","u"))` → `["😀"]`; without `u` → `["\ud83d","\ude00"]`). `split` uses the
splitter with `y` added, as ECMA-262 does.
Proof: `tests/dr_methods.rs` (`answers_as_node` over `tests/fixtures/dr/m01_methods.ts`, pinned).

### DR12: Properties and conversion
`source` is EscapeRegExpPattern as V8 prints it: `/` becomes `\/`, line terminators become `\n \r \u2028 \u2029`,
and empty becomes `(?:)`. `flags` and `global ignoreCase multiline dotAll unicode unicodeSets sticky hasIndices`
are answered. So is `lastIndex`, read and write. `toString()`, `String(r)` and template interpolation give
`/<source>/<flags>`. `typeof` is `"object"`. `JSON.stringify(r)` is `{}`. A `_JsRegExp` is a subset value at the
host crossing. Reading the same properties of a B3 regex stays refused (unchanged).
Proof: `tests/dr_props.rs` (`answers_as_node` over `tests/fixtures/dr/p01_props.ts`, pinned).

### DR13: Parity scenarios (Node 26.13)
These fixture probes, each with Node's pinned answer, pass. Every fixture is generic, with no project names.
- `l01_literal`: literal `u` and the other new flags.
- `d01_dynamic`: the basic dynamic constructions (DR1).
- `f01_flags`: valid dynamic patterns with every flag in scope, singly and in the combinations `gu gi gm gs gy gd
  iu mu su yu du gimsuy dgimsuy`.
- `e01_invalid`: invalid dynamic patterns caught, printing `name`, `message` and `instanceof SyntaxError`.
- `m01_methods`.
- `p01_props`.
- `x01_real`: X1–X4 against valid values, invalid values, astral values and lone-surrogate values, 10 each.

A refused dynamic pattern inside `try/catch` is a separate refusal test (DR4).
Proof: the cargo tests named in DR1, DR8, DR11 and DR12, plus `tests/dr_parity.rs` (`flags_as_node`,
`invalid_as_node`, `real_patterns_as_node`).

### DR14: R1–R22 corpus
Every row in the research table is a case in `tests/fixtures/dr/rows.json`: the JS expression, its pinned Node
output, and the expected crabpot verdict (answer, or refusal for R10 and R18 `v`). The compiled program answers
each "answer" case byte-identically and refuses each "refusal" case.
Proof: `tests/dr_rows.rs` (`research_rows`).

### DR15: ex-workflow R16 replay, 72/72
The B2 R16 replay at ex-workflow `4c787ac` (staged with `git archive`) gives **72 of 72** lines byte-identical to
Node, with 0 refused and 0 errors. It is compiled with the closure script's flags plus the R16 set above. The
drivers are `.shiftwork/dynre/harness/`, with `py_driver.py`'s `document` and `report` branches calling the compiled
`read_contract_document` and `check_report`. The schema fingerprint stays
`f27a5f160a54e0a2566f939ea1267a90fde892b86a26d56046df0105f810c390`. The import scan reports 0 violations.
Proof: script transcript in `docs/adlc/dr-r16.md` (commands, SHAs, counts, and the sha256 of both output files),
recorded twice: at the R16 task and at the final task.

### DR16: Budgets (size and speed)
Measured on the dev machine with Python 3.15.2, best of 5, by the committed `scripts/dr-bench.py`, and checked by
`tests/dr_budget.rs` where noted:
- `crabpot::RUNTIME` ≤ 455,000 bytes (00e5936: 323,941). The shipped form (`shipped`) is ≤ 309,000 bytes
  (00e5936: 207,833; raised from 290,000 to 305,000 by owner ruling in DR-T15 ("ถ้าจำเป็นก็ขยับได้"), measured 300,307:
  meeting 290,000 needed a rewrite of the fast translator, which the exact agreement with the compiler's
  `translate_regex` forbids). The cargo test asserts both.
  *DR-T22 raise* (the owner's ruling "ถ้าจำเป็นก็ขยับได้" applied to DR19 and DR20 by the controller): `RUNTIME` from
  450,000 to 455,000 and the shipped form from 305,000 to 309,000. Measured after DR-T22: RUNTIME 452,216 and shipped
  306,984. Reason: DR20's reader (`_js_function_source`, `_js_function_table`: the sidecar load, the identity check,
  the static-member refusal) is about 3,000 B of source and 2,350 B shipped, against 804 B and 360 B of headroom
  left by DR19; the reader cannot be shorter without dropping a check that keeps a wrong text from being answered.
- Runtime import time grows ≤ 5 ms over 00e5936. No table is built at import. The fold exception table is a literal
  dict, and any derived data is lazy.
- A fast-path call `new RegExp(X, "u").test(s)` with a warm cache takes ≤ 10 µs median for X1–X4 on valid values.
- The engine (forced) on X3 with a valid 71-unit subject takes ≤ 400 µs median.
- `/^a*$/` (engine, `s` flag forces it) on 1,000,000 `a` answers `true` in ≤ 3 s with no refusal: a quantifier over
  a single-character atom with no captures pushes one backtrack entry, not one per iteration.
- `/(?:a|b)*c/s` on 100,000 alternating `ab` then `c` answers in ≤ 5 s with no refusal.
- No Python recursion grows with the subject length. Recursion grows only with pattern nesting (≤ 256) or
  lookaround nesting.
Proof: `tests/dr_budget.rs` (sizes; `deep_input_no_recursion` runs the 1,000,000 case under
`sys.setrecursionlimit(200)`). The timings are in the `scripts/dr-bench.py` transcript recorded in the final
report.

### DR17: Non-regression
- The gates are green: `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets --all-features -- -D
  warnings`, and `CRABPOT_PYTHON=python3.15 cargo test --locked --all-features`.
- The compiled (mypyc) legs pass: the full suite with `CRABPOT_MYPYC` set is green (no mypy errors in the runtime).
- The B3 closure is green: `python3.15 scripts/adlc-b3-closure.py --ex-workflow ../ex-workflow --ex-flow
  $HOME/Documents/Projects/ex-flow --exsorted $HOME/Documents/Projects/exsorted --compiler target/debug/crabpot
  parity` passes.
- *(Amended by DR-T12F1; byte-identity with 00e5936 is retired, because DR changed the emitted regex form.)* The
  B3 closure `evidence` subcommand prints `"result": "PASS"`, and `docs/adlc/b3-coverage.md` (and every sha256 the
  closure script pins) is re-recorded at the DR HEAD, with a one-line note that DR changed the emitted regex form.
Proof: the final task's transcript (parity 61/61, `evidence` PASS, the re-recorded coverage).

### DR18: Documentation
`docs/compiler/subset.md` gains rows for these:
- `new RegExp(p, f)`;
- `_JsRegExp`;
- the new literal routing;
- the engine and fast path, with FP-0 and FP-U stated;
- every refusal in the scope edge, quoted exactly.

The obsolete refusal lines are removed: `regex flags other than g`, the non-ASCII `i` refusal for engine-routed
literals, and the `new RegExp` template-only line.
Proof: review of the docs diff in the final task, and `grep` for each quoted refusal string in `src/` and the
runtime.

### DR19: Memoization of failed states (owner ruling 2026-12-20, item 1)
*Added by DR-SP2.* DR-T15 left the catastrophic set 25–45x slower than Node, with no cap (`(a*)*b`, `(a+)+b`,
`(a|aa)+$`). The owner ruled: add memoization to the engine, after Davis et al., "Using Selective Memoization to
Defeat Regular Expression Denial of Service (ReDoS)" (IEEE S&P 2021), and Ruby 3.2's Onigmo cache (Feature #19104).
The engine records each state that has already failed and fails at once when it reaches that state again. It is a
speed change only. **No answer changes**: the same match, the same captures, the same `lastIndex`, the same
SyntaxError and the same refusals, except that a match which hit the DR4 ceiling before may now answer (DR19.7).

Terms. A *memo point* is an instruction of the compiled program (`_js_re_compile`). Its *state* is
`(pc, pos, ctl)`, where `ctl` is the control part of `mem`: the slots the VM reads to choose its path, as DR19.3
defines (amended by DR-T19: the loop counters). A *mark* is a backtrack-stack entry that records a visit to a memo point.

Requirements.
1. **Scope.** Memoization applies only to a program with no BACKREF (op 19), no LOOK (op 13) and no backward
   instruction (ops 15, 16, 18). Without these, the success of a run from a state depends only on `(pc, pos, ctl)`:
   captures and group openings are written, never read. Any other program runs exactly as it does at 393e503.
   `_js_regexp_memo(r)` answers `"on"` or `"off"` for tests; it does not run a match.
2. **Memo points (selective).** These are the memo points, and no others:
   (a) every LOOP (op 10), the head of each quantifier that is not a single-character REPEAT1;
   (b) the instruction after a REPEAT1 (op 8) whose count can vary (`min != max`): every backtrack into the
   REPEAT1 resumes there. A memo point is entered when the VM reaches its pc, by falling through, by a jump, or by a
   backtrack that resumes there.
3. **The state key.** `ctl` holds every slot that a later instruction compares:
   (a) each loop counter, saturated at the largest bound its LOOP and ENDITER compare it with (`max` when bounded,
   else `min`). Values above that bound take the same paths;
   (b) *(amended by DR-T19; the first text added, for each iteration-start slot that ENDITER reads, the bit
   `pos == mem[slot]`)* no iteration-start bit. The bit is redundant. Let A and B be two states at the same memo
   point, `pos` and counters, A with the bit set for a loop X (A's iteration of X began at `pos`) and B with it
   clear (B's began below `pos`). Only X's ENDITER can tell them apart, and only on a path that consumes nothing
   more before it: A's empty-iteration check then ends the path (the counter is at its minimum or above; below it
   the empty iteration is counted and A goes on as B does), while B goes to the loop head at `pos`, counter + 1.
   Suppose A is recorded failed and B is reached later. B is not in the subtree of A's own loop-head state
   `L(pos, c)`, because B's iteration of X began below `pos` and a path through `L(pos, c)` would have begun it at
   `pos`. So `L(pos, c)` was left before B, and it failed. `L(pos, c + 1)` can do nothing `L(pos, c)` cannot: the
   same exit, the same non-empty iterations, with a counter that reaches its maximum no later, and past the
   minimum a saturated counter is the same state. So it fails too, and B fails as A did. If B is recorded and A is
   reached, A's futures are among B's. Evidence: `tests/dr_memo.rs::start_bit_is_redundant` (42,588 runs of
   nested empty-capable loops, with and without the memo) and the differential of E19.1.
   An implementation may include more of `mem` (for example every counter of the program, not only the
   enclosing ones). That is sound and only costs hits. It may never include less.
4. **Recording.** At a memo point not yet recorded, the VM pushes a mark (stack tag 3, the kind the decoder does not
   use yet) and goes on. When backtracking pops a mark, the state's whole subtree has failed. The state is then
   recorded and backtracking goes on. At a memo point already recorded, the instruction fails at once, as a failed
   CHAR does. Reaching MATCH returns as today, so a mark is never popped on success. Recorded states live for one
   `_js_re_run` call, over all its start positions: `template` resets captures and counters per attempt, and `ctl`
   holds the counters, so a state that failed from one start fails from any other.
5. **Activation.** Memoization starts in a run only after the run has popped more than `4 · (n + 1) + 64`
   backtrack entries (`n` the subject length in units), so a match with little backtracking pays nothing. The
   entries are counted over every start position of the run (a failed attempt's pops count); a mark is pushed
   only from then on, at a memo point reached once the count is above the threshold. The threshold is a function
   of `n` and nothing else. A test-only switch
   `_JS_RE_MEMO_MODE` (a one-element list: 0 off, 1 auto, 2 always; the default is 1) forces it either way.
6. **Bounds.** Memo storage grows with the states recorded, not with `n`: no array of size `n` is allocated per
   run, so a `g` loop or `split` over a long subject with many matches stays linear. At most 2,000,000 states are
   recorded per run. Past that, no new marks are pushed, the recorded ones still fail at once, and the run goes on
   unmemoized. Memoization never refuses.
7. **Answers and the DR4 ceiling.** The memoized run visits, in the same depth-first order, a subset of the states
   the unmemoized run visits. It skips only subtrees that are known to fail. At every state it visits, the stack
   (marks excluded) and the undo log equal the unmemoized run's at that state. So:
   (a) the first match, its captures and the `lastIndex` that follows are the same;
   (b) the ceiling compares the same quantity as before: stack integers *excluding marks*, plus the undo log. Marks
   are counted separately and bounded by DR19.6;
   (c) a run that answered without memo never refuses with memo;
   (d) a run that refused on the ceiling without memo may answer with memo. That answer is the ECMA-262 answer,
   and it is pinned against Node where Node finishes.
8. **Linearity.** For a program in scope, with its counters saturated as in DR19.3, the work of one `_js_re_run` is
   O(f(pattern) · n). Each state is expanded at most once, and the work between two memo points is bounded by the
   pattern. Patterns out of scope (backreferences, lookaround) keep their present cost, as in Node.
   *(Amended by DR-T19.)* A greedy single-character REPEAT1 (op 8, flat or a one-unit atom, and followed by its memo
   point) is not bounded by the pattern on its own: entered at each position of a run, it scans the run and gives
   back each position, `n` steps each time, although every state it gives back to is recorded. Two pieces of
   state keep it bounded, both kept in the run's record and both used only once memoization has started:
   (a) *the fail floor*: for each memo point that follows a REPEAT1 and each `ctl`, one stretch `[low, high]` of
   positions whose states are all recorded failed. It starts when a state is recorded outside the stretch,
   and grows downward (`low - 1` recorded) through states already recorded. A REPEAT1 whose run end lies in
   the stretch gives back only the positions below `low`, down to its minimum count. The skipped positions are
   exactly those whose memo state would have failed at once, so no answer and no state the unmemoized run
   visits (mark excluded) changes;
   (b) *the kept run*: for each unbounded REPEAT1, the `(start, end)` of the run it last scanned. The end is the
   same from any position inside it, and a scan that starts below it stops where the run starts.
   A lazy REPEAT1 and one over a subject with a surrogate pair under `u` keep the scan and the give-back they
   have today, and so their cost of `n` per entry (answers unchanged).

Budgets, measured by `scripts/dr-bench.py` (median of 5, Python 3.15.2, the dev machine):
- **B19.1** Each line of the DR-T15 catastrophic set (`(a*)*b`, `(a|a)*b`, `(a+)+b` on 20 `a` + `cb`, and
  `(a|aa)+$` on 24 `a` + `b`) takes no longer than Node on the same input (ratio ≤ 1.0x; it was 25–45x).
- **B19.2** The scaling set, each with `n = 50,000` and `n = 100,000` (`a` repeated `n` times plus the tail
  shown, where DR-T19 reads `c` as `cb` for the patterns that end in `b`, so that the required literal is in the
  subject and the literal check cannot answer; on the engine, forced for every pattern): `(a*)*b` + `c`, `(a+)+b` + `c`, `(a|aa)+$` + `b`, `(a|a)*b` + `c`, `^(\w+\s?)*$` on `"ab "` words plus
  `!`, and `a*a*a*[bc]` + `d`. Each answers in ≤ 2.0 s at 100,000, and the time at 100,000 is ≤ 2.5x the time at
  50,000. Node cannot run most of these, because they are exponential in V8.
- **B19.3** Peak memory (`tracemalloc`) of the run at `n = 100,000` stays ≤ 128 MB for each scaling line (a
  separate process per line). DR-T19 measured 21–44 MB.
- **B19.4** No regression: every DR16 line still meets its budget. The engine lines (X3 forced, `^a*$` on 10^6,
  `(?:a|b)*c` on 10^5, `[^x]+y` on 6,000) are each ≤ 1.25x their time on the base runtime, both measured in the same
  run (`--baseline-runtime`).
- **B19.5** `crabpot::RUNTIME` and the shipped form stay inside DR16's limits (455,000 and 309,000 bytes, as raised by DR-T22).
  DR19 and DR20 code counts against them. If they cannot fit, the task stops with the numbers. It does not loosen
  the limit; that is an owner decision. *(Applied at DR-T22: the owner's "ถ้าจำเป็นก็ขยับได้" covers DR19 and DR20, so
  after trimming the task raised the limits and recorded old, new, measured and reason in DR16.)*

Evidence:
- **E19.1** `tests/dr_memo.rs::memo_never_changes_answers`. Every case of `tests/fixtures/dr/engine_*.json`, the
  answer cases of `syntax_corpus.json` that compile under the engine, `rows.json`, and 2,000 cases of the committed seeded
  generator `tests/fixtures/dr/gen_fuzz.py` at seed 1919 (pattern, flags and subject) run with `_JS_RE_MEMO_MODE` 0,
  then 1 and 2. The output lines are byte-identical. Out-of-scope programs are counted and reported, not skipped silently.
- **E19.2** `tests/dr_memo.rs::catastrophic_as_node`. A pinned file `tests/fixtures/dr/memo_cases.json` holds the
  B19.1 inputs and the B19.2 inputs at `n` ≤ 24, pinned from Node. Mode 1 answers them all equal to Node in ≤ 1 s
  total. For each B19.2 pattern at `n = 100,000`, the expected `test()` value is pinned from Node running a listed
  equivalent linear pattern (for example `a*b` for `(a*)*b`; `tests/fixtures/dr/memo_equiv.json`, whose `for` is the
  pattern under test), and mode 1 answers it. `gen_memo.py` writes both files; a case may give its subject as
  `"rep": [unit, count, tail]`.
- **E19.3** `tests/dr_memo.rs::scope_and_points`. `_js_regexp_memo` is `"off"` for patterns with a backreference,
  a lookahead or a lookbehind, and `"on"` for each B19.2 pattern.
- **E19.4** `tests/dr_memo.rs::ceiling_unchanged`. The existing `dr_budget::backtrack_cap`,
  `counts_node_cannot_run_are_refused` and `huge_counts_cost_nothing` cases give the same verdicts under modes 0 and
  2. A case just under the ceiling that answers in mode 0 answers in mode 2.
- **E19.5** `tests/dr_memo.rs::g_loop_linear`. `matchAll` with `(a|b)+?c` (`g`) over 200,000 units holding 50,000
  matches is ≤ 1.5x mode 0's time and equals mode 0's output (DR19.6).
- **E19.7** *(DR-T19)* `tests/dr_memo.rs::memo_starts_late` (DR19.5: no state is recorded in mode 1 before the
  threshold; one is recorded after it), `giveback_floor_is_linear` (DR19.8: the entries popped and the reads of the
  subject stay under 24 · n at n of 500, 1,000 and 2,000, for the patterns that go quadratic without the floor or the
  kept run) and `start_bit_is_redundant` (DR19.3b).
- **E19.6** The `scripts/dr-bench.py --extras` transcript (B19.1–B19.4), recorded in the task report and again at
  T17.

### DR20: Function to string, through a source sidecar (owner ruling 2026-12-20, item 4)
*Added by DR-SP2.* It supersedes DR-T13's ruling that a function under `+` or `String()` stays refused. JS answers
`Function.prototype.toString`, the function's source text. The compiled Python does not keep that text, and the
emitted module code must not change. So the compiler writes the text to a **sidecar** file beside each module, and
the runtime reads it lazily, only when a function is turned into a string.

Plan-time facts (Node 26.13.0 and mypyc 2.5.0 on Python 3.15.2, probed by DR-SP2):
- Node runs `.ts` with type stripping, so the text is the TypeScript source with every type-only range blanked.
  For `function g<T>(a: T, b?: "é😀"): T { return (a as T)!; }`, the generic, the annotations, `as T` and `!`
  all become whitespace. Each blanked character becomes whitespace of the same UTF-8 length. Observed: U+0020 for
  1 byte, U+00A0 for 2, U+2002 for 3, and a U+0020/U+FEFF pair for 4 (the exact order is pinned by E20.1). Line
  terminators, CRLF included, are kept. `implements I`, `private`, `readonly`, a definite `!` and a whole
  `declare x: T;` member are blanked inside a class.
- The text starts at `function`, at `async`, or at the arrow's parameters. `export` is not part of it. A class
  starts at `class`.
- Pure Python: a `def` has `__module__`, `__qualname__` and `__code__.co_firstlineno`. A class has `__module__`,
  `__qualname__` and (3.13+) `__firstlineno__`.
- mypyc: a module-level `def` is a `builtin_function_or_method` with `__module__` and `__qualname__`, and a class
  keeps both. A **nested** `def` or a `lambda` becomes an instance of a generated class (`_js_fn0_probe_obj`,
  `__mypyc_lambda__0_outer_obj`) with **no** `__qualname__` and no `__code__`. A method has `__qualname__` but
  `__module__` None. (The controller's note that mypyc keeps `__module__` and `__qualname__` holds only for
  module-level functions and classes.)
- crabpot lowers an arrow or function expression inside a function to a nested `def _js_fn<k>` with a fresh `k`. So
  pure-Python qualnames such as `probe.<locals>._js_fn0` are distinct today. A module-level `const f = (...) => ...`
  is `def _f`.
- Reachable today: `String(f)`, `` `${f}` ``, `"" + f`, `1 + f`, `[f].join()` and `f.toString()` for a declared
  function, a function-valued `const`, a nested arrow, and a class `C`. These are refused at compile time and stay
  so: a method read as a value (`o.m`, `C.s`), `.bind`, and built-in function values (`Number`, `parseInt`,
  `Math.max`).

Requirements.
1. **Conversions.** ToString of a function value (`_js_str`, and so `String()`, templates, `+` through
   `_js_to_primitive`, and `join`) and `f.toString()` answer the function's text (DR20.2) when the sidecar
   identifies it (DR20.4). Otherwise they refuse, uncatchably, with
   `crabpot: String() of a function whose source text is not known is outside the subset`. A class with an own
   static `toString`, `valueOf` or `[Symbol.toPrimitive]` refuses with the same message. JS would call that member,
   which is a separate feature.
2. **The text.** The text is the source slice of the function or class node (span rules above), with each
   TypeScript-only range replaced as Node 26.13's type stripper replaces it (the UTF-8-length whitespace rule), and
   nothing else changed: comments, spacing and line terminators are kept. In the runtime it is a JS string in the
   runtime's UTF-16 unit form (as `py_str_utf16` spells a literal), so `.length` and indexing agree with Node. A
   function whose span holds TypeScript syntax outside the pinned strip corpus (E20.1) gets no sidecar entry. It
   refuses; it is never guessed.
3. **Sidecar file.** It is written beside each emitted module that defines at least one entry, as
   `<stem>.crabpot-src.json`, where `<stem>` is the module file's name up to its first `.` (so `__init__` for a
   package's `index.ts`). It is UTF-8 JSON:
   `{"crabpot_function_sources": 1, "source_sha256": "<the module header's source-sha256>", "functions":
   [{"qualname": "...", "line": N, "text": "..."}]}`, with entries in source order. `-o out.py` writes
   `out.crabpot-src.json`. `--out-dir` and the package layout write it beside each `.py`. `--emit-runtime` and
   `--emit-adapters` write none. `crabpot::Compiled` gains `sidecar: Option<String>` and `sidecar_file: String`, so
   library users (and `b3_support`) write it the same way.
4. **Identification (sound, or refuse).**
   (a) The compiler records, while lowering, the Python qualname of the `def` or `class` it emits for each
   function value and class (the value name, not a `__typed` twin). After emission it scans the final module text,
   indentation-scoped, for every `def`, `async def`, `class` and `lambda` token, giving qualnames and header lines.
   The scan over-approximates: a token inside a string counts too. An entry is written only when its qualname occurs
   **exactly once** in the scan. Its `line` is that header's line as CPython numbers it: the first decorator's line
   for a decorated `def` or class.
   (b) The runtime finds the entry for `(f.__module__, f.__qualname__)`, or for a bound method of a compiled class,
   from the owner's module. When the object has `__code__`, it also requires `co_firstlineno == line`, or for a
   class with `__firstlineno__`, that value. Any mismatch refuses.
   (c) An object without `__qualname__` (mypyc's nested functions and lambdas) refuses. Nothing that mypyc
   generates is parsed or guessed.
   J105-MYC1: such an object answers by the code object of its function in the module's `.py` beside the extension, and
   refuses without that file or where mypyc's name fits functions that take other parameters.
   (d) A runtime helper, a wrapper (`_js_loosen`, a by-name lambda) or any callable whose module has no sidecar
   refuses.
5. **Loading.** The first conversion of a function from module `M` reads `sys.modules[M].__file__`, then the
   sidecar beside it, through `json` imported lazily. It caches the table per module (a failed load is cached as
   absent). The runtime then checks the sidecar's `source_sha256` against the `# source-sha256:` header of the
   `<stem>.py` beside it. A missing `.py`, a missing header (the runtime looks for it in the first 2,000 bytes) or a different sha makes every function of `M` refuse.
   Importing the runtime or a module does no new work: no file is opened until a function is converted.
6. **Emitted code unchanged.** Every emitted `.py` is byte-identical to the base compiler's (393e503) for the same
   input. In the B3 closure the `.py` sha256 values are unchanged, and the only new outputs are sidecars. The
   closure script's emitted-set check accepts a sidecar beside a module only when its `source_sha256` equals that
   module's header.
7. **mypyc legs.** With `CRABPOT_MYPYC` set, module-level functions and classes answer as in pure Python. Nested
   functions and lambdas answer too (J105-MYC1); without the module's `.py` they refuse (DR20.4c). Tests pin each leg's verdict separately.

Budgets:
- **B20.1** The runtime size counts against DR16 together with DR19 (B19.5).
- **B20.2** Import time of the runtime and of a compiled module does not grow measurably: within DR16's
  `≤ 5 ms over 00e5936`, and no sidecar is opened at import.
- **B20.3** The first conversion from a module with a 1 MB sidecar takes ≤ 50 ms. Later ones are a dict lookup.

Evidence:
- **E20.1** `tests/dr_fn_source.rs::strip_as_node`: a pinned probe `tests/fixtures/dr/s01_strip.ts` with at least
  40 function and class forms. It covers parameter and return types, optional `?`, generics on functions, classes
  and calls, `as`, `satisfies`, `!`, `implements`, accessibility and `readonly` modifiers, `declare` fields, field
  types, overload-free `abstract` (if Node runs it), multi-line annotations, CRLF, comments inside types, and types
  holding 2-, 3- and 4-byte UTF-8 characters, plus `async`, arrows with and without parentheses, and
  `export`/`export default`. The sidecar text equals Node's `String(f)` for each, compared from the JSON without the
  runtime.
  *Amended by DR-T23:* `export default function`, `declare` (functions and fields), `abstract` classes and async
  functions or arrows used as values are compile-time refusals (DR-T20, DR-T22 reports), so the pinned probe cannot
  hold them and the sidecar never meets them; `export default name;` of a declared function is covered.
- **E20.2** `tests/dr_fn_source.rs::conversions_as_node`: a pinned probe `tests/fixtures/dr/s02_convert.ts` runs
  every DR20.1 conversion on each reachable kind (declared, `const` arrow, nested arrow in two `if` branches, class,
  a function imported from a second module). It answers equal to Node.
- **E20.3** `tests/dr_fn_source.rs::layouts`: `-o`, `--out-dir`, the package layout (`index.ts` →
  `__init__.crabpot-src.json`) and `--runtime-module` each give the sidecar the runtime finds. A module with no
  entry writes no sidecar.
- **E20.4** `tests/dr_fn_source.rs::refusals`: a stale sidecar (an edited `source_sha256`, or a moved `line`), a
  deleted sidecar, a deleted `.py` beside it, a qualname collision (two `def`s the scan sees with one qualname), a
  class with a static `toString`, and a wrapper value. Each refuses uncatchably, also inside `try/catch`.
- **E20.5** `tests/dr_fn_source.rs::scan_matches_python`: for every module the DR20 tests compile and every B3
  closure module, Python compiles the emitted text and walks its code objects. Each sidecar entry has exactly one
  code object with that `co_qualname`, and its `co_firstlineno` is the entry's `line`.
- **E20.6** `tests/dr_fn_source.rs::compiled_leg` (with `CRABPOT_MYPYC`): E20.2's probe is built with mypyc. The
  module-level and class cases equal Node, and the nested cases refuse.
- **E20.7** B3 closure `parity` 61/61, `evidence` PASS, and the per-`.py` sha256 list equal to 393e503's (DR20.6),
  recorded in the task report.

### DR21: Rulings kept (owner ruling 2026-12-20, items 2 and 3)
*Added by DR-SP2.* No code changes. Each item restates a rule that stays binding.
1. **Huge counts over a body that can match empty but not only empty** (`(|a){99999999999}`, `(a?){4294967295}`,
   `(?:a|){4294967295}b`): crabpot keeps the loud refusal
   `crabpot: a RegExp that backtracks this deep is outside the subset`, where Node throws a catchable RangeError at
   a depth that is not one fixed number. Lifting it would require stating V8's limit exactly, which is not
   possible. Proof: `tests/dr_budget.rs::counts_node_cannot_run_are_refused` (unchanged). DR19 must not change this
   verdict (E19.4).
2. **Modifier groups that change `i`** where V8's tiers disagree (DR5.6): the refusal and the sentinel test
   `tests/dr_test262.rs::v8_tiers_still_disagree_on_those_patterns` stay as they are. The controller files the V8
   bug report separately; that is not a crabpot task. The refusal may be lifted only after the pinned Node carries a
   V8 fix and the sentinel fails.
3. **mypyc** (item 5) was handled by DR-TM1 (DR17's compiled legs). It is not restated here.

## Rulings

Each ruling is written as: what — why — cost if wrong.

- Ruling (amended by DR-T12F1: literals are all `_JsRegExp`; only the J86 `{n}` template keeps `re`) — this was
  "two representations (B3 `re` objects unchanged; `_JsRegExp` for everything new)", which kept B3's
  parity path byte-identical and fast, per the controller ruling — every consumer of a regex needs a third branch,
  and a branch forgotten in one method is a refusal or a Python error, not silence. DR11/DR12 tests cover each
  method.
- Ruling: Python is the single decider for every `_JsRegExp`. Literals get a program constant built at import, and
  Rust only rejects early errors and deferred features — this gives one parser and one fast/engine rule, as the
  controller requires ("the same parser, the same decision") — a literal's program is built at import, not at
  compile time. That costs import time per literal (bounded by DR16) and moves an oxc/runtime disagreement to a
  load-time refusal (made unreachable by AT2).
- Ruling: early errors in literals come from oxc (`parse_regular_expression: true`), not a second Rust parser — oxc
  is already in the build at the same pinned version, and it tracks test262 — oxc may disagree with V8 on an edge
  pattern. AT2 lists every such case, and each stays loud.
- Ruling: the fast path is FP-0 plus FP-U only — FP-U is what X1–X4 need for speed, and its proof is short (no
  atom can see a surrogate) — a wrong proof would be a silent mismatch. DR10's forced-engine comparison over
  astral and lone-surrogate subjects is the guard.
- Ruling: defer `v` and `\p{...}`, refusing them — both need Unicode property tables (sizeable, and versioned)
  that do not fit DR16, and neither appears in the R16 closure — a dependency that uses `\p{L}` is refused loudly.
  Follow-up: ship General_Category from `unicodedata` (both sides are on Unicode 17.0).
- Ruling: SyntaxError messages are V8's text for table M, and reading the message of any other detected error is
  refused — `name` and `instanceof` are what code branches on, and table M covers the reasons a parser hits in
  practice. The JSON.parse precedent shows how — if the error precedence differs on a multi-error pattern, the
  message is silently different. The multi-error corpus (DR3) is the guard.
- Ruling: Annex B is implemented, not refused, for non-`u` patterns — Node accepts those patterns, and a
  dependency's legacy pattern (`]`, `{`, `\8`, `a{,2}`) is ordinary JS — this needs more parser surface. AT2's 40
  Annex B cases guard it.
- Ruling (amended by DR-T15: entries are packed into `array('q')`, so the ceiling is 16,000,000 integers of stack plus undo log, about 3.5 million iterations of `(?:a|b)*`, V8 gives out at 3-6 million): a backtrack cap, with a run-time refusal past it, and single-character loops
  compressed to one entry — this avoids unbounded memory and Python stack use. V8's own limit is not observable —
  a program that Node answers with a deep backtrack is refused loudly, never answered wrongly.
- Ruling: Unicode data comes from Python's `unicodedata` with a version guard of 17.0.0 — that is stdlib only, and
  both runtimes are on Unicode 17.0 today — a Python upgrade to a newer Unicode makes non-ASCII `i` matching
  refuse until the pin moves. (Superseded by J105-PY1, owner ruling 3 of 2026-12-20: the gate Python is 3.12.13 and
  the runtime then supported 3.10+ (the floor is 3.11 since J105-PY3), so the data is Unicode 17.0 tables generated under Python 3.15.2 and carried in
  `_regex.py` (J105-PYX moved them to the lazily loaded `_unidata.py`); the guard and its refusal are gone, and the tables move only with Node's Unicode version.)
- Ruling (superseded by DR-T12F1): the B3 `g`-literal `.test`/`.exec` refusal (J91-3) was kept; it is retired now,
  `/x/g.test(s)` answers as Node.
- Ruling: test262 is not run in this issue. AT2's corpus and the R1–R22 rows are the oracle — test262 is network
  input with its own license and size, so vendoring it is a separate decision — gaps outside the corpus are found
  later. The parser and engine follow the spec text, so the residual risk is in edge semantics, not in coverage.
- Ruling (DR-SP2, owner item 1): memoize failed states only at loop heads and after variable REPEAT1s, only in
  programs without backreferences or lookaround, and only after `4 · (n + 1) + 64` backtracks — this is the
  selective variant Davis et al. prove linear and Ruby 3.2 ships, and the late start keeps the fast cases free — a
  wrong state key would be a silent wrong answer. E19.1's mode-0/mode-2 differential over every engine corpus is the
  guard, and DR19.3 allows a larger key, never a smaller one.
- Ruling (DR-T19): the key drops the iteration-start bit (DR19.3b), and a fail floor and a kept run bound a greedy
  REPEAT1 (DR19.8) — T18 showed the REPEAT1 give-back and scan were O(n) per entry, so `(a*)*b`, `(a+)+b` and
  `a*a*a*[bc]` were quadratic, and the bit was in no test and in no wrong answer in 18,000 fuzz cases — a wrong
  floor would skip a position that can match; it is read only from states already recorded failed, in the same
  run, with the same counters, and `giveback_floor_is_linear`, E19.1 and the fuzz are the guard.
- Ruling (DR-SP2): marks do not count against the DR4 ceiling — with marks counted, a memoized run could refuse
  where the unmemoized one answered, which would change an answer — the marks have their own bound (DR19.6) and
  memoization simply stops past it.
- Ruling (DR-SP2, owner item 4): function source text goes to a sidecar keyed by `(module, qualname)`, written only
  when the qualname is unique in an over-approximating scan of the emitted text, and checked against
  `co_firstlineno` wherever the object has one — the emitted module stays byte-identical, and a key that cannot be
  shown unique is never used — some functions that Node prints refuse (lambdas, collisions, and every nested
  function under mypyc).
- Ruling (DR-SP2): under mypyc, nested functions and lambdas refuse, rather than matching mypyc's generated class
  names (`_js_fn0_probe_obj`) — those names are a mypyc implementation detail with no unique mapping back to a
  qualname, so a version change could give another function's text silently — the compiled leg prints fewer
  functions than the pure one. Follow-up: if the owner allows one emitted change later, a `__js_src__` key per
  `def` would close this.
- Ruling (DR-SP2): the sidecar is checked against the `.py` header's `source-sha256`, and a missing `.py` refuses —
  a stale or foreign sidecar would otherwise give another program's text silently — a mypyc install that ships only
  the `.so` refuses every function conversion.
- Ruling (DR-SP2, owner items 2 and 3): `(|a){huge}` keeps its loud refusal, and the i-changing modifier refusal
  and its sentinel stay (DR21) — no exact V8 limit exists to match, and V8's tiers disagree — no new cost.
