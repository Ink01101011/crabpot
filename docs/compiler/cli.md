# CLI contract

```sh
crabpot --version
crabpot --help
crabpot examples/add.ts -o add.py
crabpot a.ts b.ts --out-dir existing-directory
crabpot --emit-runtime support.py
crabpot --emit-runtime rt.py --runtime-module rt
crabpot --emit-adapters adapters.py --config crabpot.toml
```

Single input uses `-o` / `--output`. Multiple inputs use `--out-dir` (create the directory first). One Python module is written per input stem. By default runtime helpers are embedded; `--runtime-module MODULE` imports an explicitly supplied module. `--emit-runtime FILE` writes the runtime's core to `FILE` and its submodules (`_regex.py`) beside it, importing the core as `.<FILE's stem>`; with an absolute `--runtime-module MODULE` (no leading dot, a top-level runtime) they import it as `MODULE`. `--adapter-module MODULE` customizes the generic adapter import. Optional `--config FILE` declares a generic host contract.

ADLC B3 (#27, owner ruling 2026-12-17): with `--out-dir`, the opt-in `--package-root DIR` writes a package layout instead of one flat module per stem. Every input must lie below `DIR` (compared as the inputs' printed paths are, relative to the enclosing Git checkout). A directory below it becomes a Python package under the output directory, `index.ts` that directory's `__init__.py`, and each path segment is spelled as a binding is (`mergeSort.ts` -> `merge_sort.py`, `function-type.ts` -> `function_type.py`). Imports between the inputs are relative across packages (`from ...utils.assertion import ...`), and a relative `--runtime-module` / `--adapter-module` (`._crabpot_runtime`) is read from the output directory at every depth. A directory without `index.ts` gets no `__init__.py`: Python imports it as a namespace package. A segment that is still not a Python identifier (`1st`, `class`), an input outside `DIR`, and two inputs that become one Python name (`a.ts` with `a/index.ts` or `a/b.ts`; `foo-bar.ts` with `foo_bar.ts`) are refused, nothing written. `-o` takes no `--package-root` (exit 2).

ADLC B3 (#27, owner ruling 2026-12-18): with `--package-root`, the opt-in `--package NAME=DIR` (repeatable) maps the package `NAME` for bare imports: the inputs below `DIR` are printed `NAME/<path below DIR>` and written to the Python package `NAME` under the output directory, and `import ... from 'NAME'` / `'NAME/sub'` names them. `--package NAME/SUB=PATH` (`PATH` a directory or `.ts` file below `NAME`'s `DIR`) adds an entry of the package's export map, restating its `package.json` `exports` (`--package exsorted/base=../exsorted/src/sorted/base`); once the map has an entry, only the subpaths it lists import. A `--package` without `--package-root`, a malformed or repeated name, an entry for an unmapped package, and an entry outside its package's directory are usage errors (exit 2).

`crabpot dict verify [--row ID]... [--core] [--names] [--record-node] [--node PATH] [--python PATH] [--jobs N] [--json FILE] [--dictionary DIR]` (J105-DX3a) proves the core dictionary's rows against live Node 26.13.0 ([dictionary.md](dictionary.md) section 5): per row, the hand-written cases of `dictionary/proofs/<id>.jsonl` and the generator's hard values run on Node and, compiled by this binary, on `CRABPOT_PYTHON` under two hash seeds; both print through the corpus harness's canonicaliser and the texts must be equal (a loud `outside the subset` refusal is allowed only for a generated case or one marked `"expect": "refused"`). One line per row (`ok <id> <n> cases (<m> match, <r> refused)`, or `FAIL <id> <case>: <reason>` with the two canonical answers), then `dict verify: <k> rows, <f> failed`. A full run (no `--row`), or `--names`, also checks the `[[names]]` lists against Node (5.6) and prints `dict verify: <n> names lists, <f> failed` first (J105-DX3b). It runs from a checkout (`dictionary/` below the current directory, or `--dictionary DIR`); the files must be the ones this binary embeds. `--node` / `CRABPOT_NODE` (default `node`) must be v26.13.0. `--record-node` rewrites `<id>.node.jsonl` from Node (never in CI). `--json FILE` writes the report as data. `--config FILE` (J105-DX4, [dictionary.md](dictionary.md) 5.4c) verifies the host file's rows instead: every verified `[[meaning]]` row (compiled over the host's effective dictionary) and every `[[adapter]]` row with a `proof` (hand-written cases only), proof paths relative to the file; `--row` names a meaning row's id or an adapter's label (`adapter <name> of <module>`, `adapter <name> (a global)`). Each row that passes gets its stamp `<proof>.verified`, each that fails loses it; no checkout is needed unless `--core` adds the core rows. Exit: `0` every selected row passes, `1` a row fails, `2` usage, I/O, a Node that is not 26.13.0, a Python that cannot run, or a checkout that does not match the binary. It is a separate command: the compile exit codes below do not apply to it.

| Exit | Meaning |
|---|---|
| 0 | success |
| 1 | unsupported construct or syntax error |
| 2 | invalid invocation, configuration or I/O error |

Compiler diagnostics use `<path>:<line>:<col>: unsupported <construct>: <snippet>` on stderr (syntax errors report the parser message). Source line and column are one-based. Generated modules include a generator header and input SHA-256. Compiling the same input and options in the same checkout is deterministic. Unsupported constructs do not silently generate best-effort output.

A compile failure emits no compiled modules; explicit runtime/adapter emission is a separate requested output and may happen before compilation. Output paths must be writable. See [supported subset](subset.md).
