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

- Exact cross-consumer output comparison (accounting for branding), dependency license inventory, and final package/registry verification remain open.
- No new published version, tags, registry packages or changes to the originating project are authorized.
