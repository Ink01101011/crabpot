# The `crabpot-runtime` package

J105-HP1 (crabpot #4). The runtime support module that compiled code imports is also a Python distribution:

| | |
|---|---|
| PyPI name | `crabpot-runtime` (the owner reserves and publishes it; nothing here publishes) |
| import name | `crabpot_runtime` |
| version | crabpot's own, read from `Cargo.toml` (`tests/runtime_package.rs` asserts it) |
| contents | `crabpot_runtime/__init__.py`: the core, `python/crabpot/runtime.py` byte for byte, then `__version__` and `RUNTIME_SHA256`; each runtime submodule (J105-HP3), `crabpot_runtime/_regex.py`, `crabpot_runtime/_unidata.py` (J105-PYX), `crabpot_runtime/_binary.py` (J105-VR3) `crabpot_runtime/_date.py` (J105-DT1), `crabpot_runtime/_url.py` (J105-NG2) and `crabpot_runtime/_async.py` (J105-AS1): `python/crabpot/_regex.py`, `_unidata.py`, `_binary.py`, `_date.py`, `_url.py` and `_async.py` with their import of the core as `from . import (`; `crabpot_runtime/py.typed` (PEP 561, J105-HP3) |
| `RUNTIME_SHA256` | the sha256 of the core's source followed by each submodule's source in index order (`crabpot::runtime_sha256`; with no submodule it was the core's alone, J105-HP1) |
| kind | pure Python wheel (`py3-none-any`) and sdist; no dependencies; `Requires-Python >=3.11` (J105-PY3, owner ruling 2026-12-21: raised from 3.10, on which the full suite had 38 loud failures; the module is checked on 3.11.15, 3.12.13 and 3.15.2) |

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

Built with `SOURCE_DATE_EPOCH=1700000000` at the commit that last changed the runtime (`python/crabpot/runtime.py` or a submodule)
(this table is that command's output, not edited by hand):

| file | bytes | sha256 |
|---|---|---|
| `crabpot_runtime-0.1.0-py3-none-any.whl` | 147459 | `4e41e8ffd3fc77aa1a950f7d1ee4608e8223256189e6fa32c089ebabb161d9d2` |
| `crabpot_runtime-0.1.0.tar.gz` | 148216 | `6dcf743c52ec1879118185eedff83ae623d8a3437c818d7c1fd79cd9e611a2bf` |

## Package mode

`crabpot --runtime-module crabpot_runtime` makes each generated module import the installed package and stop at
import time when its version or `RUNTIME_SHA256` differs from what the compiler embedded: see
`docs/compiler/architecture.md` and `tests/runtime_package.rs`.

## Offline wheelhouse recipe (Phase 2)

J105-HP2. bantamkit installs offline from `~/.cache/bantamkit-offline/wheelhouse/` (its `pip.conf` sets
`no-index = true` and `find-links` to that directory). Phase 2 adds `crabpot-runtime` to it in four steps. The owner
publishes to PyPI separately; nothing below needs the index.

```
# 1. build the wheel (stdlib only; epoch = the release commit's committer time)
SOURCE_DATE_EPOCH=$(git -C <crabpot> log -1 --format=%ct) \
  python3 <crabpot>/scripts/build-runtime-package.py --outdir dist

# 2. put the wheel in the wheelhouse (a unit works on a copy; the real directory is the owner's)
cp dist/crabpot_runtime-X.Y.Z-py3-none-any.whl ~/.cache/bantamkit-offline/wheelhouse/

# 3. the pin file, committed in the consumer repo (the file name is the consumer's choice)
printf 'crabpot-runtime==X.Y.Z \\\n    --hash=sha256:%s\n' \
  "$(shasum -a 256 dist/crabpot_runtime-X.Y.Z-py3-none-any.whl | cut -d' ' -f1)" > crabpot-runtime.pin.txt

# 4. install: no index, the wheelhouse only, every hash required
python -m pip install --no-index --find-links ~/.cache/bantamkit-offline/wheelhouse \
  --require-hashes -r crabpot-runtime.pin.txt
```

The pin's hash is that of the file in the wheelhouse, whichever epoch built it: two epochs are two files and two
hashes (the artifact table above uses epoch 1700000000; a build at the commit time of a later checkout differs, as it
should). The generated modules check `crabpot_runtime.__version__` and `RUNTIME_SHA256` at import, so a wheel of
another runtime fails loudly even if the hash check is bypassed.

Checked in a scratch directory on 2026-12-21 (CPython 3.12.13, pip from its `venv`, `PIP_CONFIG_FILE=/dev/null`, the
proxy variables pointing at a closed port, nothing under `~/.cache` touched). Script and output:
`J105-HP2-scripts/offline-recipe-demo.sh` and `recipe-demo.txt` in the bantamkit checkout's `.shiftwork/briefs-job105/`.

| case | result |
|---|---|
| the recipe above | `Successfully installed crabpot-runtime-0.1.0`; `import crabpot_runtime` gives `0.1.0` and `a0bb166c...` |
| the pin carries a wrong hash | `THESE PACKAGES DO NOT MATCH THE HASHES`, exit 1, nothing installed |
| the pin has no `--hash` | `Hashes are required in --require-hashes mode`, exit 1 |
| a generated module expects another runtime | `ImportError: crabpot: generated by crabpot 9.9.9 but crabpot_runtime 0.1.0 is installed` |

**One file per version, or every hash in the pin.** `pip` does not filter the wheelhouse by the pin's hashes. It picks
the most specific wheel for the interpreter and then checks the hash. With the pure wheel and a compiled `cp312`
wheel of the same version both in the wheelhouse, a pin with only the pure wheel's hash fails (`Expected sha256 ...
Got ...` of the compiled file). A pin listing both hashes installs the compiled wheel; a pin listing only the compiled
hash installs it too. So a wheelhouse that holds a compiled wheel needs a pin that lists the hash of every file of
that version, or the pure wheel must be the only one.

**Compiling a consumer with mypyc.** mypyc compiles generated modules whose base class comes from `crabpot_runtime`.
If mypy cannot see the package in the build environment (it is not installed there and `ignore_missing_imports` is
on), the base is `Any` and mypyc drops it: the compiled `Finding(_JsObject)` has the MRO `(Finding, object)`, and the
runtime's `isinstance(obj, _JS_OBJECT_CLASS)` is false (`TypeError: ... reading 'kind' of a Finding ... outside the
subset`). Measured in `J105-HP2-report.md` (F-HP2-1). Since J105-HP3 the wheel ships `py.typed`: install the
wheel in the build environment (for bantamkit, the venv of a `pip wheel --no-build-isolation` build, or the build
requirements of an isolated one) and mypy reads its types, with no `MYPYPATH`; `J105-HP3-report.md` has the build
that fails at 9c36d0e (no `py.typed`) and answers as the embedded build after. A package-mode consumer compiled with
mypyc compiles `crabpot_runtime` in its own group or not at all; compiling it, compile `__init__.py` and every
submodule (`_regex.py`) together.

**Phase 2 keeps two rules from J105-HP2.** The pin lists the sha256 of every wheel file of the version in the
wheelhouse (above), and the wheel is built with `SOURCE_DATE_EPOCH` fixed to the release commit's committer time, so
the pinned hash can be rebuilt.
