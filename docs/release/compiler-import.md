# Compiler migration and provenance

Source: [Ink01101011/bantamkit release/1.0.0 at 7a760ea689482f8617cdd3a682abbf2ce8a418be](https://github.com/Ink01101011/bantamkit/tree/7a760ea689482f8617cdd3a682abbf2ce8a418be/tools/ts2py). The original detailed [rule ledger](https://github.com/Ink01101011/bantamkit/blob/7a760ea689482f8617cdd3a682abbf2ce8a418be/tools/ts2py/RULES.md) is preserved at that immutable source reference. The original MIT notice is stored in [LICENSES/upstream-MIT.txt](../../LICENSES/upstream-MIT.txt). The initial snapshot import is retained in Git history; the history of the compiler directory was not transplanted, a decision of the owner: it stays readable in the source repository at the reference above.

## 0.1.0 migration

| Former name | Standalone name |
|---|---|
| `prototype/Cargo.toml` | `Cargo.toml` |
| Rust crate, binary `ts2py` | `crabpot` |
| `python/ts2py/runtime.py` | `python/crabpot/runtime.py` |
| `ts2py.toml` convention | `crabpot.toml` |
| Default support modules `_ts2py_runtime`, `_ts2py_adapters` | `_crabpot_runtime`, `_crabpot_adapters` |
| Generator header and runtime/CLI prefix `ts2py:` | `crabpot:` |
| Test environment `TS2PY_PYTHON`, `TS2PY_MYPYC`, `TS2PY_REGEX_DUMP` | `CRABPOT_PYTHON`, `CRABPOT_MYPYC`, `CRABPOT_REGEX_DUMP` |

The former application-specific host crate and its CI checkout were removed. It remains available in the prior import commit and source repository. The generic adapter API and generic conformance fixtures remain in CrabPot. Regenerate outputs when migrating names; the changed generator/diagnostic strings intentionally differ while language semantics are preserved.

## Remaining evidence

The dependency licence inventory is in [dependency licences](dependency-licences.md), and the output comparison with the
originating project is below.

## The imported compiler writes the same bytes

Compared on 2026-12-26: the in-tree compiler of the source reference above, and the standalone compiler at commit `b295ef87` (0.1.0, the first under the new names), each over the whole module set of the originating project (the calls listed in its `runtime-py/tests/test_ts2py_fresh.py`), against the output committed there.

| Compiler | Files | Byte-equal | Equal after undoing the rename | Different |
|---|---|---|---|---|
| in-tree (`ts2py`) | 69 | 69 | 0 | 0 |
| standalone 0.1.0 | 69 | 68 | 1 (the runtime file) | 0 |

The standalone run used `--runtime-module ._ts2py_runtime --adapter-module ._ts2py_adapters`, so that the module names match. The rename undone is `crabpot` to `ts2py`. Later versions change the output on purpose.
