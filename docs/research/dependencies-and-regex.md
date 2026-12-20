# Dependencies and regex in cross-language compilers

Research for issue #48 (`new RegExp(expr, "u")` refused) and the owner's question "what is the standard?".
Date: 2026-12-19. Contract under test: every compiled program answers exactly as Node 26.13 does, or refuses loudly.
Owner principle (2026-12-19): the user cannot patch every package in a dependency chain, so the compiler must cover ordinary constructs.

Method: web search plus page fetches (links inline, one per claim). Anything I could not confirm from a fetched source is marked **UNVERIFIED**. Regex difference rows were run locally with Node v26.13.0 and Python 3.15.2 (raw transcripts in the appendix and in `docs/research/regex-rows/`).

## Q1 — Dependencies the user does not own

| Tool | What it does with a dependency using an unsupported feature | Source |
|---|---|---|
| Scala.js | Dependencies must be compiled by the same compiler. For the regex library: unsupported `java.util.regex` features throw `PatternSyntaxException` at `Pattern.compile()`; some `Matcher` methods "do not link" (link-time error). Pattern = ported semantics over JS `RegExp` (translated pattern), not passthrough. | [regex doc](https://www.scala-js.org/doc/regular-expressions.html) |
| Scala.js (cross-publishing of libraries) | UNVERIFIED (the interop page I fetched does not say). | [interop](https://www.scala-js.org/doc/interoperability/) |
| Kotlin/JS | JS libraries are consumed through `external` declarations (hand-written typed boundary). The `Regex` class sits on JS `RegExp` and syntax follows JS: Java-only syntax fails at run time on JS (community reports). Dependency compile model for Kotlin libraries: UNVERIFIED. | [interop](https://kotlinlang.org/docs/js-to-kotlin-interop.html), [Kotlin Slack summary via search](https://slack-chats.kotlinlang.org/t/12646580/how-can-i-make-this-regex-work-on-kotlin-js-the-same-way-it-) |
| ClojureScript | Consumes ClojureScript sources packaged in JARs; foreign JS is included "but not passed through advanced compilation" and needs externs/`:provides`. A JVM-only library has no route: the page does not say what happens (UNVERIFIED). Pattern: whole-program closure over cljs sources + foreign-lib escape hatch. | [dependencies](https://clojurescript.org/reference/dependencies) |
| GopherJS | Whole-program compile of Go source including stdlib; "mostly compatible", gaps in os, runtime, `unsafe`. Third-party behaviour: not documented on that page (UNVERIFIED). | [compatibility](https://github.com/gopherjs/gopherjs/blob/master/doc/compatibility.md) |
| TinyGo | Whole-program compile; a package cannot be imported if a dependency fails to compile (compile-time refusal); importable does not mean fully working; `regexp` imports but fails its tests. | [stdlib table](https://tinygo.org/docs/reference/lang-support/stdlib/) |
| Emscripten | Code not portable (e.g. architecture-specific inline asm) "would need to be re-written"; emulation is judged too slow. Runtime-library behaviour: UNVERIFIED from the page. | [portability](https://emscripten.org/docs/porting/guidelines/portability_guidelines.html) |
| Haxe | `EReg` is "available on all platforms" but "some more complex operations may yield different results" (accepted trade-off for performance). Per-target engine: UNVERIFIED. | [EReg](https://api.haxe.org/EReg.html) |
| Fable (F# to JS) | Supports "some classes of .NET BCL and most of FSharp.Core"; unsupported types/attributes are a compile error; `Regex` maps to JS `RegExp`, ignores options and behaves as `RegexOptions.ECMAScript` (so no lookbehind or named groups per that page). Python target regex: UNVERIFIED (page silent). | [JS compat](https://fable.io/docs/javascript/compatibility.html), [Python compat](https://fable.io/docs/python/compatibility.html) |
| Transcrypt (Python to JS) | Modules resolved at compile time, no runtime-conditional or cyclic imports; ships its own stdlib subset (`re` "almost complete", datetime, itertools, math...). Behaviour on unsupported features: page silent (UNVERIFIED). Escape hatch: `__pragma__('js', ...)`. | [special facilities](https://transcrypt.org/docs/html/special_facilities.html) |
| Brython | UNVERIFIED (docs page I tried returned 404). | — |
| Nuitka (Python to C) | Includes only what it can see; "if it doesn't see Python code, so dependencies are not analyzed, and it will not work" — user adds `--include-module`; plugins/package-configuration for data files and DLLs. Whether it links libpython: UNVERIFIED on the fetched page. | [manual](https://nuitka.net/user-documentation/user-manual.html) |
| Cython | Aims at full Python semantics; remaining deviations are listed (inspect, frames, identity of inferred literals). Runtime relationship: UNVERIFIED on the page. | [limitations](https://cython.readthedocs.io/en/latest/src/userguide/limitations.html) |
| PythonMonkey (JS in Python) | Not a translator: embeds SpiderMonkey in the Python process; JS runs in the original engine and values cross by wrapping. = FFI/interop boundary to the original runtime. | [README](https://github.com/Distributive-Network/PythonMonkey) |
| Js2Py (JS to Python) | Translator with documented gaps: strict mode ignored, no `with`, indirect `eval` treated as direct; ES6 via Babel pre-pass; RegExp mapping: UNVERIFIED (README silent, source file fetched did not show it). Silent deviation is the model to avoid. | [README](https://github.com/PiotrDabkowski/Js2Py) |
| Porffor (JS AOT) | "100% AOT compiled JS engine/runtime ... nothing interpreted or compiled just-in-time." No fallback interpreter. RegExp status: UNVERIFIED. | [README](https://github.com/CanadaHonk/porffor) |
| Static Hermes | Compile-time error for `with`/ES-module cases; but deviations can be silent (TDZ reads give `undefined` by default; `eval` local writes "fail silently"). Typed-vs-untyped boundary and npm dependencies: UNVERIFIED (not in the doc fetched). Search snippet only says typed code gets checked casts at the boundary ([search](https://raw.githubusercontent.com/meta/hermes/static_h/README.md)). | [Features.md](https://raw.githubusercontent.com/facebook/hermes/static_h/doc/Features.md) |
| AssemblyScript | Strict TS subset; no settled `RegExp` ("we haven't decided on an implementation yet", community `assemblyscript-regex`); unsupported: iterators/`for..of`, general union types, async; dynamic JS behaviour avoided by design; throwing aborts. Npm dependency handling: UNVERIFIED. Compiled dependencies must therefore be written/ported in the subset. | [status](https://www.assemblyscript.org/status.html) |

### Patterns

1. **Whole-program closure + runtime library.** Every dependency is compiled by the same compiler; stdlib is re-implemented or ported in the runtime. Scala.js, ClojureScript, GopherJS, TinyGo, Fable, Transcrypt, Nuitka. Failure mode: compile error (TinyGo, Fable) or exception at the first use (Scala.js `PatternSyntaxException`).
2. **Subset plus escape hatch.** A strict subset, with a typed foreign boundary: Kotlin `external`, ClojureScript externs/foreign-libs, Transcrypt `__pragma__`, AssemblyScript (no escape: ported replacements).
3. **Interop boundary to the original runtime.** The foreign code runs in its own engine: PythonMonkey. No parity risk inside the foreign code, but the engine must exist at run time.
4. **Best-effort translation, documented gaps.** Js2Py, Haxe `EReg`, Static Hermes defaults. Some deviations are silent.
5. **Port the library, not the call site.** The `java.util.regex` approach on Scala.js: write the source-language semantics (parser + translator to the target engine, throw on what cannot be matched). The user never edits the dependency.

Fit for a parity-or-refuse contract: pattern 1 (with refusal on unsupported constructs, at compile time or by an uncatchable stop) and pattern 5 are the only ones that keep both halves. Pattern 3 gives parity trivially but needs Node at run time (a different product). Pattern 4 is exactly the silent-wrong-answer risk. No surveyed tool asks the user to patch dependencies; those that cannot compile something refuse (TinyGo, Fable, Emscripten) or leave it to the user to port or include it (Nuitka, AssemblyScript), so "refuse loudly" is the common floor and "cover the construct" is the common remedy.

## Q2 — Regex in cross-language compilers

| Tool | Approach | Source |
|---|---|---|
| Scala.js | Translate Java pattern to JS pattern at compile/construct time, keep Java semantics where feasible; reject the rest with `PatternSyntaxException`; feature set depends on target ES version; known leftover difference for `(?m)` with `\r\n` and repeated-group captures. | [doc](https://www.scala-js.org/doc/regular-expressions.html) |
| Kotlin/JS | Passthrough to JS `RegExp` (built with `u`); JVM-only syntax errors at run time; docs warn behaviour may be aligned later. | [JS RegExp API via search](https://slack-chats.kotlinlang.org/t/12646580/how-can-i-make-this-regex-work-on-kotlin-js-the-same-way-it-) |
| Fable JS | Passthrough to JS `RegExp`, options ignored (`ECMAScript` mode). | [doc](https://fable.io/docs/javascript/compatibility.html) |
| Haxe | One API, differing native engines; differences accepted. | [EReg](https://api.haxe.org/EReg.html) |
| Transcrypt | Ships a Python `re` module for JS (almost complete) with a Python-to-JS pattern translator (file names seen in search results; content not read: UNVERIFIED). | [special facilities](https://transcrypt.org/docs/html/special_facilities.html), [re.translate.py](https://www.transcrypt.org/live/transcrypt/demos/pysteroids_demo/__target__/re.translate.py) |
| AssemblyScript | No stdlib implementation. | [status](https://www.assemblyscript.org/status.html) |
| Emscripten, Porffor, Brython, Js2Py, Static Hermes | UNVERIFIED. | — |

So the established precedents are: translate and throw on the rest (Scala.js), passthrough (same-engine targets), accept divergence (Haxe), or leave it out (AssemblyScript). Only Scala.js is both cross-engine and explicit about refusing.

### Existing JS-regex to Python translator

- [`js-regex`](https://github.com/Zac-HD/js-regex) (Zac-HD): rewrites JS syntax to Python `re` syntax (`$`, `\d \w \s`, `\cX`), errors on Python-only constructs. Archived 2020-08-26, last release 1.0.1; only `.search()`; `(?<name>)` not translated; relies on `re.compile` so some valid JS patterns still fail. Not usable as an oracle or a dependency for parity. This is the only Python-side JS-regex translator the search found (search result: [PyPI listing](https://pypi.org/project/js-regex/)); I found no maintained one. UNVERIFIED that none other exists.
- Corpus candidate: [test262 `test/built-ins/RegExp`](https://github.com/tc39/test262/tree/main/test/built-ins/RegExp) has sub-directories CharacterClassEscapes, dotall, lookBehind, match-indices, named-groups, property-escapes, prototype, regexp-modifiers, unicodeSets, escape, Symbol.species, buffer-boundaries (names from the directory listing; per-directory content is inferred from names). Usable as a parity oracle with the pass criterion "crabpot answers like Node or refuses". Note `property-escapes` tests are large and generated (UNVERIFIED: the page did not say).
- Also relevant: a mechanised semantics exists ([A Coq Mechanization of JavaScript Regular Expression Semantics](https://arxiv.org/html/2403.11919v3), seen in search results; contents not read).

### The third-party `regex` module

Installed locally into a scratch dir (`pip install --target`, regex 2026.12.19) and run with `docs/research/regex-rows/regex_module_rows.py`. Docs: [PyPI](https://pypi.org/project/regex/). Result per gap:

| Gap | `regex` closes it? | Run evidence |
|---|---|---|
| `\p{L}` | yes | `True` |
| variable-length lookbehind `(?<=a+)b` | yes | `True` |
| full case folding (`ß` vs `SS`) | yes under `V1`/`FULLCASE`, but JS `iu` does simple folding, so this goes the wrong way (JS: `false`) | `False` (V0), `True` (V1) |
| v-flag set subtraction | syntax available in `V1`, result matches JS (`false`) | `False` |
| `(?<n>)` / `\k<n>` | no (`bad escape \k`) | ERR |
| `\u{61}`, `\cJ`, `[]` | no | ERR |
| non-participating backreference (`(?:(a)\|b)\1` on `b`) | no (`None`; JS matches) | `None` |
| captures reset per iteration | no (`('a',)`; JS `undefined`) | `('a',)` |
| `\d` Unicode, `$` before final `\n`, `^` with `m` on `\r` | no (still Unicode digits, `$` matches, `\r` not a line start) | `True True False` |

Conclusion: `regex` closes some syntax gaps (`\p`, variable lookbehind, set ops) but not the semantic ones; it is also a non-stdlib dependency (not installed by default: `import regex` failed before I installed it).

### JS vs Python `re` difference table

Node = Node v26.13.0, Py = Python 3.15.2 `re`. Row ids refer to the transcript in the appendix (commands and output are verbatim there). "JS" column is what Node printed; "Py" is what `re` printed.

| # | Topic | Example | Node (JS) | Python `re` | Parity risk |
|---|---|---|---|---|---|
| R1 | `\d` under `u` | `/\d/u` vs `'\u0661'` (Arabic-Indic digit) | `false` | match (`True`) | silent wrong answer if translated verbatim |
| R2 | `\w` under `u` | `/\w/u` vs `'é'` | `false` | `True` | silent |
| R3 | `\s` | `/\s/u` vs U+FEFF, U+001C, U+0085 | `true false false` | `False True True` | silent |
| R4 | `\b` | `/\b/u` vs `'é'` | `false` | `True` | silent |
| R5 | `i` case-folding, no `u` / with `u` | `/[a-z]/i` vs `'ſ'` (U+017F) | `false` (no `u`), `true` (`iu`) | `True` | silent when no `u` |
| R13 | `i` folding | `/\u017f/i` vs `s`; `/\u017f/iu`; `/\u212a/iu` vs `k`; `/ß/iu` vs `SS` | `false true true false` | `True True False` | silent |
| R6 | `.` and line terminators | `/./` vs `\r`, U+2028, U+0085; `/./s` vs `\n` | `false false true true` | `True True True False` | silent |
| R7 | `$` before final `\n` | `/a$/` vs `'a\n'` | `false` | `True` | silent |
| R7b | `^` with `m` | `/^b/m` vs `'a\rb'`, `'a\u2028b'` | `true true` | `False False` | silent |
| R8 | named group | `/(?<n>a)\k<n>/` | `true` | `re.PatternError: unknown extension ?<n`; `(?P<n>a)(?P=n)` works | loud (translatable) |
| R9 | `\u{...}` | `/\u{61}/u` | `true` (`false` without `u`) | error `incomplete escape \u` | loud |
| R10 | `\p{L}` | `/\p{L}/u` | `true` | error `bad escape \p` | loud |
| R11 | lookbehind | `/(?<=a+)b/`, `/(?<=(\d+)(\d+))$/` on `1053` | `true`, `['1','053']` (JS matches backwards) | error `look-behind requires fixed-width pattern` | loud |
| R12 | backreference to non-participating group | `/(?:(a)\|b)\1/` on `b`; `/\1(a)/` on `a` | `true true` | `None`; error `invalid group reference 1` | silent for the first |
| R12b | captures reset per iteration | `/(?:(a)\|b)*/.exec('ab')` | group 1 `undefined` | group 1 `'a'` | silent |
| R14 | empty-match advance with `g`/`u` | `'😄'.replace(/(?:)/gu,'-')`; same without `u`; `'abxd'.replace(/x*/g,'-')` | `"-😄-"`, `"-\ud83d-\ude04-"`, `-a-b--d-` | `'-😄-'`, `-a-b--d-` (Python 3.7+ agrees on these two; the non-`u` UTF-16 split has no Python equivalent) | silent for non-`u` on astral |
| R19 | astral chars without `u` | `/^.$/` vs `😄`; with `u` | `false`, `true` (length 2) | `True` (length 1) | silent: Python strings are code points |
| R15 | sticky / `lastIndex` | `r=/a/y; r.lastIndex=1; r.test('ba')` twice | `true 2 false 0` | `match('ba',1)` works; no `lastIndex` attribute, failure reset to 0 must be emulated | runtime-state must be modelled by the compiler |
| R16 | empty class | `/[]/` and `/[^]/` | `false`, `true` | error `unterminated character set` | loud |
| R17 | `\A`, `\Z` without `u` | `/\A/` on `A`, `/\Z/` on `Z` | `true true` (literal letters) | anchors: `(0,0)` and span `(1,1)` | silent |
| R18 | `v` flag, `d` flag | `/[\p{L}--[a-z]]/v` on `a`; `/a(b)/d` | `false`; indices `[1,2]` | error `bad escape \p` | loud |
| R20 | `{,2}` quantifier | `/a{,2}/` vs literal `a{,2}` | `true` (literal) | `None`, and matches `aa` instead (quantifier) | silent |
| R21 | `\cJ`, `\0`, `[\b]` | `/\cJ/` | `true true true` | error `bad escape \c` | loud |
| R22 | inline flag groups | `(?i)a` vs `(?i:a)` | `SyntaxError`; `(?i:a)` `true` | both accepted | Python accepts what JS rejects: parity needs a JS-side syntax check |

Observations that matter for the owner's question: the *loud* rows are cheap (translation or refusal). The *silent* rows (R1–R7b, R12, R12b, R17, R19, R20) mean "feed the JS pattern straight to `re`" is not parity; any translation must rewrite these or the pattern must go to a ported ECMAScript engine. `lastIndex` for `g`/`y` is state on the RegExp object, which `re` does not have. Flags `g y` have no `re` flag; `v` and `d` have no `re` counterpart.

Not run: `Symbol.replace`/`split` special cases, the full `\p{...}` property universe (UNVERIFIED how many Unicode properties/script extensions `re` or `regex` cover vs ECMAScript's list).

## Recommendation for crabpot

Implemented by [the DR spec](../adlc/specs/DR-spec.md) (crabpot #48); the resulting subset is in [`docs/compiler/subset.md`](../compiler/subset.md), *Dynamic RegExp*.

1. Dependencies: whole-program closure. Compile every dependency's source with the same compiler; never ask the user to patch a package (matches the owner principle and Scala.js, TinyGo, Fable, GopherJS).
2. Where a dependency uses a construct the compiler does not cover, the fix is in the compiler/runtime, not in the dependency: close the gap in the runtime library (the Scala.js model of porting the library, not the call site).
3. A gap that is not closed refuses loudly: at compile time when the construct is static, with an uncatchable run-time stop when it is dynamic (a pattern string). Never a catchable error where Node answers (R8-R11, R16, R18, R21 are loud-in-Python, which would be a catchable `PatternError` if surfaced raw).
4. Do not add an interpreter or Node FFI fallback; that changes the product (PythonMonkey/Node model), and silent-deviation tools (Js2Py, Haxe `EReg`) are the anti-pattern.
5. Regex default: a runtime ECMAScript regex engine in the crabpot Python runtime (a port of the spec's backtracking matcher), covering flags `d g i m s u y` and `v`, with `lastIndex` on the RegExp object. This is the only option that makes R1–R22 hold by construction.
6. `re` as an optimisation only: translate a pattern to `re` just when a static analysis proves equivalence for the whole pattern+flags (no `\d \w \s \b` outside ASCII-safe uses, `$` rewritten to `(?![\s\S])`, `.` rewritten to a line-terminator class, `m` rewritten, no backreferences or captures inside quantifiers); otherwise use the engine. Do not use `js-regex` (archived, `.search()` only).
7. The `regex` module is not the answer (R12, R12b, `\d`, `$`, `m` still differ; it is a non-stdlib dependency).
8. Dynamic patterns (`new RegExp(expr, "u")`) are parsed at run time by the same parser that checks the static ones; a syntax the engine does not implement stops uncatchably.
9. Parity oracle: run test262 `built-ins/RegExp` (all sub-directories) against the engine and against Node; a test passes if crabpot equals Node or refuses.
10. Add a corpus test from the rows in this file (`docs/research/regex-rows/rows.sh`), pinned to Node 26.13.
11. Open decision for the owner: engine only, or engine plus the proven-subset `re` fast path (item 6); the fast path adds a proof obligation per rewrite.

## Appendix A — commands and output (verbatim)

`docs/research/regex-rows/rows.sh` defines two helpers, `n()` (runs `node -e`) and `p()` (runs `python3.15 -c "import re; ..."`) and was executed with `bash rows.sh`. The `$` lines below echo the command with one shell-quoting layer removed; the actual source is in the file. Output of `bash docs/research/regex-rows/rows.sh`:

```
## R1 \d
$ node -e 'console.log(/\d/u.test('\u0661'))'
false
$ python3.15 -c 'print(bool(re.search(r'\d','\u0661')))'
True
## R2 \w
$ node -e 'console.log(/\w/u.test('\u00e9'))'
false
$ python3.15 -c 'print(bool(re.search(r'\w','\u00e9')))'
True
## R3 \s
$ node -e 'console.log(/\s/u.test('\ufeff'), /\s/u.test('\x1c'), /\s/u.test('\x85'))'
true false false
$ python3.15 -c 'print(bool(re.search(r'\s','\ufeff')), bool(re.search(r'\s','\x1c')), bool(re.search(r'\s','\x85')))'
False True True
## R4 \b
$ node -e 'console.log(/\b/u.test('\u00e9'))'
false
$ python3.15 -c 'print(bool(re.search(r'\b','\u00e9')))'
True
## R5 [a-z]/i U+017F
$ node -e 'console.log(/[a-z]/i.test('\u017f'), /[a-z]/iu.test('\u017f'))'
false true
$ python3.15 -c 'print(bool(re.search(r'[a-z]','\u017f',re.I)))'
True
## R6 dot
$ node -e 'console.log(/./.test('\r'), /./.test('\u2028'), /./.test('\x85'), /./s.test('\n'))'
false false true true
$ python3.15 -c 'print(bool(re.search(r'.','\r')), bool(re.search(r'.','\u2028')), bool(re.search(r'.','\x85')), bool(re.search(r'.','\n')))'
True True True False
## R7 $
$ node -e 'console.log(/a$/.test('a\n'))'
false
$ python3.15 -c 'print(bool(re.search(r'a$','a\n')))'
True
## R7b ^ m
$ node -e 'console.log(/^b/m.test('a\rb'), /^b/m.test('a\u2028b'))'
true true
$ python3.15 -c 'print(bool(re.search(r'^b','a\rb',re.M)), bool(re.search(r'^b','a\u2028b',re.M)))'
False False
## R8 named
$ node -e 'console.log(/(?<n>a)\k<n>/.test('aa'))'
true
$ python3.15 -c 'print(bool(re.search(r'(?<n>a)\k<n>','aa')))'
                       len(char) + 2)
re.PatternError: unknown extension ?<n at position 1
$ python3.15 -c 'print(bool(re.search(r'(?P<n>a)(?P=n)','aa')))'
True
## R9 \u{}
$ node -e 'console.log(/\u{61}/u.test('a'), /\u{61}/.test('a'))'
true false
$ python3.15 -c 'print(bool(re.search(r'\u{61}','a')))'
    raise source.error("incomplete escape %s" % escape, len(escape))
re.PatternError: incomplete escape \u at position 0
## R10 \p
$ node -e 'console.log(/\p{L}/u.test('a'))'
true
$ python3.15 -c 'print(bool(re.search(r'\p{L}','a')))'
    raise source.error("bad escape %s" % escape, len(escape))
re.PatternError: bad escape \p at position 0
## R11 lookbehind
$ node -e 'console.log(/(?<=a+)b/.test('aab'), /(?<=(\d+)(\d+))$/.exec('1053').slice(1))'
true [ '1', '053' ]
$ python3.15 -c 'print(re.search(r'(?<=a+)b','aab'))'
    raise PatternError("look-behind requires fixed-width pattern")
re.PatternError: look-behind requires fixed-width pattern
## R12 backref
$ node -e 'console.log(/(?:(a)|b)\1/.test('b'), /\1(a)/.test('a'))'
true true
$ python3.15 -c 'print(re.search(r'(?:(a)|b)\1','b'))'
None
$ python3.15 -c 'print(re.search(r'\1(a)','a'))'
    raise source.error("invalid group reference %d" % group, len(escape) - 1)
re.PatternError: invalid group reference 1 at position 1
## R12b captures reset
$ node -e 'console.log(/(?:(a)|b)*/.exec('ab'))'
[ 'ab', undefined, index: 0, input: 'ab', groups: undefined ]
$ python3.15 -c 'print(re.search(r'(?:(a)|b)*','ab').groups())'
('a',)
## R13 case fold
$ node -e 'console.log(/\u017f/i.test('s'), /\u017f/iu.test('s'), /\u212a/iu.test('k'), /\u00df/iu.test('SS'))'
false true true false
$ python3.15 -c 'print(bool(re.search('\u017f','s',re.I)), bool(re.search('\u212a','k',re.I)), bool(re.search('\u00df','SS',re.I)))'
True True False
## R14 empty
$ node -e 'console.log(JSON.stringify('\ud83d\ude04'.replace(/(?:)/gu,'-')), JSON.stringify('\ud83d\ude04'.replace(/(?:)/g,'-')), 'abxd'.replace(/x*/g,'-'))'
"-😄-" "-\ud83d-\ude04-" -a-b--d-
$ python3.15 -c 'print(repr(re.sub('', '-', '\U0001F604')), re.sub('x*','-','abxd'))'
'-😄-' -a-b--d-
## R15 sticky
$ node -e 'const r=/a/y;r.lastIndex=1;console.log(r.test('ba'),r.lastIndex,r.test('ba'),r.lastIndex)'
true 2 false 0
$ python3.15 -c 'm=re.compile('a').match('ba',1);print(bool(m), m.end() if m else None, hasattr(re.compile('a'),'lastIndex'))'
True 2 False
## R16 empty class
$ node -e 'console.log(/[]/.test('a'), /[^]/.test('\n'))'
false true
$ python3.15 -c 'print(re.search(r'[]','a'))'
                       source.tell() - here)
re.PatternError: unterminated character set at position 0
## R17 \A \Z
$ node -e 'console.log(/\A/.test('A'), /\Z/.test('Z'))'
true true
$ python3.15 -c 'print(re.search(r'\A','A').span(), re.search(r'\Z','Z'))'
(0, 0) <re.Match object; span=(1, 1), match=''>
## R18 v flag / d flag
$ node -e 'console.log(/[\p{L}--[a-z]]/v.test('a'), /a(b)/d.exec('ab').indices[1])'
false [ 1, 2 ]
$ python3.15 -c 'print(re.search(r'[\p{L}--[a-z]]','a'))'
    raise source.error('bad escape %s' % escape, len(escape))
re.PatternError: bad escape \p at position 1
## R19 unicode no-u surrogate
$ node -e 'console.log('\ud83d\ude04'.length, /^.$/.test('\ud83d\ude04'), /^.$/u.test('\ud83d\ude04'))'
2 false true
$ python3.15 -c 'print(len('\U0001F604'), bool(re.search(r'^.$','\U0001F604')))'
1 True
## R20 \d{2,}? quirks: JS {,3} literal
$ node -e 'console.log(/a{,2}/.test('a{,2}'))'
true
$ python3.15 -c 'print(re.fullmatch(r'a{,2}','a{,2}'), bool(re.fullmatch(r'a{,2}','aa')))'
None True
## R21 \cJ \0 octal
$ node -e 'console.log(/\cJ/.test('\n'), /\0/.test('\0'), /[\b]/.test('\b'))'
true true true
$ python3.15 -c 'print(re.search(r'\cJ','\n'))'
    raise source.error("bad escape %s" % escape, len(escape))
re.PatternError: bad escape \c at position 0
## R22 inline flags
$ node -e 'try{new RegExp('(?i)a')}catch(e){console.log(e.name)}; console.log(/(?i:a)/.test('A'))'
SyntaxError
true
$ python3.15 -c 'print(bool(re.search('(?i)a','A')), bool(re.search('(?i:a)','A')))'
True True
```

## Appendix B — third-party `regex` module run

Command: `python3.15 -I regex_module_rows.py` (regex installed with `python3.15 -m pip install --target ./regexmod regex`, version below). Source: `docs/research/regex-rows/regex_module_rows.py`.

```
regex 2026.12.19
(?<n>a)\k<n> -> ERR error bad escape \k at position 9
\p{L} -> True
(?<=a+)b -> True
(?:(a)|b)\1 on 'b' (JS true) -> None
(?:(a)|b)* groups (JS undefined) -> ('a',)
\u{61} -> ERR error incomplete escape \u at position 2
[] -> ERR error unterminated character set at position 2
\d on U+0661 (JS false) -> True
a$ on 'a\n' (JS false) -> True
\u00df vs SS V0 (JS iu false) -> False
\u00df vs SS V1 FULLCASE -> True
[\p{L}--[a-z]] V1 on 'a' (JS v false) -> False
^b M on 'a\rb' (JS true) -> False
\1(a) forward ref (JS true) -> None
\cJ -> ERR error bad escape \c at position 2
sub '' on emoji V1 -> -😄-
```
