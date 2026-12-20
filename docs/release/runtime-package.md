# The `crabpot-runtime` package

J105-HP1 (crabpot #4). The runtime support module that compiled code imports is also a Python distribution:

| | |
|---|---|
| PyPI name | `crabpot-runtime` (the owner reserves and publishes it; nothing here publishes) |
| import name | `crabpot_runtime` |
| version | crabpot's own, read from `Cargo.toml` (`tests/runtime_package.rs` asserts it) |
| contents | `crabpot_runtime/__init__.py`: `python/crabpot/runtime.py` byte for byte, then `__version__` and `RUNTIME_SHA256` (the sha256 of the source above them, which is `crabpot::RUNTIME`) |
| kind | pure Python wheel (`py3-none-any`) and sdist; no dependencies; `Requires-Python >=3.10` (the module imports on 3.10.20, 3.12.13 and 3.15.2) |

## Build (offline, standard library only)

```
SOURCE_DATE_EPOCH=<seconds> python3 scripts/build-runtime-package.py --outdir dist
```

The same code is the in-tree PEP 517 backend of `python/pyproject.toml` (`backend-path = ["."]`, no `requires`), so
`python -m build --no-isolation --outdir dist python/` works where `build` is installed. Nothing is downloaded and
nothing is installed. A release builds with `SOURCE_DATE_EPOCH` set to the release commit's committer time
(`git log -1 --format=%ct`).

## Reproducible

Entries are sorted, timestamps come from `SOURCE_DATE_EPOCH` (a zip stores two-second steps; 1980-01-01 when unset),
the modes are fixed and the compression level is 9. Two builds with the same epoch are byte for byte equal across
working directories, `PYTHONHASHSEED`, `TZ`, and CPython 3.12.13 and 3.15.2; a wheel built from the sdist equals the
wheel built from the tree (`tests/runtime_package.rs`).

## Recorded artifacts

Built with `SOURCE_DATE_EPOCH=1700000000` at the commit that last changed `python/crabpot/runtime.py`
(this table is that command's output, not edited by hand):

| file | bytes | sha256 |
|---|---|---|
| `crabpot_runtime-0.1.0-py3-none-any.whl` | 120787 | `3d9f6dbf9ff9c3c21f3cfcbf0717324bcde4dde4ea375249182479ae48627fa3` |
| `crabpot_runtime-0.1.0.tar.gz` | 122313 | `9ca0456a1d7c7f39596f79df14c4b97fa4bcca806d121847a03c4ff7ae63b684` |

## Package mode

`crabpot --runtime-module crabpot_runtime` makes each generated module import the installed package and stop at
import time when its version or `RUNTIME_SHA256` differs from what the compiler embedded: see
`docs/compiler/architecture.md` and `tests/runtime_package.rs`.
