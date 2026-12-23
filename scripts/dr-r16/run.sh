#!/usr/bin/env bash
# One-command R16 replay (DR16 / DR-T17): compile the ex-workflow ADLC contract with crabpot and
# compare 72 fixture cases against Node, under two Python hash seeds.
#
#   scripts/dr-r16/run.sh [--ex-workflow DIR] [--ex-flow DIR] [--exsorted DIR] [--compiler BIN]
#                         [--rev SHA] [--scratch DIR]
#
# Paths are resolved against the current directory. Defaults: ../ex-workflow, ../ex-flow, ../exsorted,
# target/debug/crabpot, ex-workflow rev 4c787ac, a fresh mktemp scratch directory.
# Needs node (26.13.0), python3.15 (or $CRABPOT_PYTHON), git, tar. ex-workflow is only read (git archive).
set -euo pipefail
HERE=$(cd "$(dirname "$0")" && pwd)
abs() { (cd "$1" && pwd); }
EW=../ex-workflow; EF=../ex-flow; ES=../exsorted; C=target/debug/crabpot; REV=4c787ac; S=
while [ $# -gt 0 ]; do
  case $1 in
    --ex-workflow) EW=$2; shift 2;; --ex-flow) EF=$2; shift 2;; --exsorted) ES=$2; shift 2;;
    --compiler) C=$2; shift 2;; --rev) REV=$2; shift 2;; --scratch) S=$2; shift 2;;
    *) echo "unknown argument: $1" >&2; exit 2;;
  esac
done
PY=${CRABPOT_PYTHON:-python3.15}
# J105-HP1: CRABPOT_RUNTIME_PACKAGE=<dir holding an unpacked crabpot_runtime/> compiles in package mode
# (--runtime-module crabpot_runtime, no emitted runtime file) with that directory on PYTHONPATH.
# The import scan then allows the absolute runtime-package import (J105-HPX).
if [ -n "${CRABPOT_RUNTIME_PACKAGE:-}" ]; then RTMOD=crabpot_runtime; SCAN_ALLOW=(--allow crabpot_runtime); export PYTHONPATH="$CRABPOT_RUNTIME_PACKAGE"; else RTMOD=._crabpot_runtime; SCAN_ALLOW=(); fi
need() { [ -d "$2" ] || { echo "run.sh: $2 is not a directory; pass $1 DIR" >&2; exit 2; }; }
need --ex-workflow "$EW"; need --ex-flow "$EF"; need --exsorted "$ES"
EW=$(abs "$EW"); EF=$(abs "$EF"); ES=$(abs "$ES"); C=$(cd "$(dirname "$C")" && pwd)/$(basename "$C")
[ -n "$S" ] || S=$(mktemp -d)
mkdir -p "$S"; S=$(abs "$S")
rm -rf "$S/ew" "$S/out" "$S/pkg"; mkdir -p "$S/ew" "$S/out" "$S/pkg"
# J105-NG2X (NG2R m3): through a file, not a pipe: under `set -o pipefail` a tar that closed its input after the
# end-of-archive record killed `git archive` with SIGPIPE (rc 141, no output) about once in 50 runs.
echo "staging ex-workflow $REV"
git -C "$EW" archive -o "$S/ew.tar" "$REV" src test/fixtures
tar -x -C "$S/ew" -f "$S/ew.tar"
rm -f "$S/ew.tar"
echo "ex-workflow rev: $(git -C "$EW" rev-parse "$REV")"
cd "$S/ew"
FILES=()
while IFS= read -r f; do FILES+=("$f"); done < <(ls src/schema/*.ts src/common/adlc/*.ts | grep -v '\.test\.ts$')
FILES+=(src/common/independence.ts src/core/errors.ts)
"$C" --out-dir "$S/out" --runtime-module "$RTMOD" --package-root src \
  --package "ex-flow=$EF/src" --package "exsorted=$ES/src" \
  --package "exsorted/base=$ES/src/sorted/base" --package "exsorted/non-compare=$ES/src/sorted/non-compare" \
  "${FILES[@]}"
echo "compile: ok, ${#FILES[@]} inputs, $(find "$S/out" -name '*.py' | wc -l | tr -d ' ') modules, $(find "$S/out" -name '*.crabpot-src.json' | wc -l | tr -d ' ') sidecars"
cp -R "$S/out" "$S/pkg/ex_workflow"; [ -n "${CRABPOT_RUNTIME_PACKAGE:-}" ] || "$C" --emit-runtime "$S/pkg/ex_workflow/_crabpot_runtime.py"
find "$S/pkg" -type d -exec sh -c 'test -f "$1/__init__.py" || touch "$1/__init__.py"' _ {} \;
node "$HERE/node_driver.mjs" "$S/ew" > "$S/node_out.jsonl" 2> "$S/node.err"
for seed in 0 4242; do
  PYTHONHASHSEED=$seed "$PY" "$HERE/py_driver.py" "$S/pkg" "$S/ew" > "$S/py$seed.jsonl" 2> "$S/py$seed.err"
done
# J105-RTS (RFR m2): the runtime files are what this compiler's `--emit-runtime` writes, not a list kept by hand.
rm -rf "$S/scan" "$S/rtfiles"; cp -R "$S/pkg/ex_workflow" "$S/scan"; mkdir "$S/rtfiles"; "$C" --emit-runtime "$S/rtfiles/_crabpot_runtime.py"
# One `rm` for them all: a `basename` and an `rm` per file cost ~10 ms a file (J105-RTS perf).
RTF=("$S/rtfiles"/*.py); RTF=("${RTF[@]##*/}"); rm -f "${RTF[@]/#/$S/scan/}"; rm -rf "$S/rtfiles"
"$PY" -I "$HERE/import_scan.py" "$S/scan" ${SCAN_ALLOW[@]+"${SCAN_ALLOW[@]}"} | tee "$S/scan.txt"
grep FINGERPRINT "$S/node.err" "$S/py0.err" || true
"$PY" -I - "$S" <<'P'
import sys, json, hashlib, collections
S = sys.argv[1]
read = lambda n: open(f"{S}/{n}", "rb").read()
n, p0, p1 = read("node_out.jsonl"), read("py0.jsonl"), read("py4242.jsonl")
rows = [json.loads(x) for x in n.decode().splitlines()]
py = [json.loads(x) for x in p0.decode().splitlines()]
kinds = collections.OrderedDict()
refused = 0
for a, b in zip(rows, py):
    k = kinds.setdefault(a["check"], [0, 0, 0]); k[0] += 1
    if "refused" in b or "error" in b: refused += 1
    elif a == b: k[1] += 1
for kind, (t, m, _) in kinds.items(): print(f"{kind:14} cases={t} matched={m}")
tot = sum(v[0] for v in kinds.values()); mat = sum(v[1] for v in kinds.values())
print(f"TOTAL cases={tot} matched={mat} mismatched={tot-mat-refused} refused={refused}")
for name, b in (("node", n), ("py seed 0", p0), ("py seed 4242", p1)): print(f"sha256 {name}: {hashlib.sha256(b).hexdigest()}")
ok = n == p0 == p1 and mat == tot and tot == 72
print("R16", "PASS" if ok else "FAIL"); sys.exit(0 if ok else 1)
P
