#!/usr/bin/env bash
# G6b: bantamkit Node parity of a trial regeneration. NOT a per-PR row: run it at milestones (the 0.2.0 candidate, after
# job CP, when the compiler's output for bantamkit moves).
#
#   scripts/corpus/bantamkit_trial.sh --crabpot BIN --bantamkit CLONE --scratch DIR [--sha SHA] [--python PY]
#                                     [--overlay PATCH] [--dry-run]
#
# What it does (job103 COMMON sections 3 and 7, J105-S1 row 4):
#   1. a DETACHED worktree of CLONE at SHA (default: the pin of tests/corpus/members/bantamkit.toml) under DIR/bk;
#   2. its offline environment, with HOME under DIR: `.venv` (python -m venv, pip install -e "runtime-py[dev,mcp]" from
#      the wheelhouse), `runtime-ts` (npm ci, npm run build) from the npm cache copied into DIR;
#   3. `runtime-py/src/bantamkit/_generated/` regenerated with BIN: the five commands of members/bantamkit.toml (the
#      two module flags of J105-S1 row 4), 69 modules plus the `.crabpot-src.json` sidecars;
#   4. optionally `git apply --check` + `git apply` of --overlay PATCH (the bantamkit-side fixes a trial needs before
#      Python can import: store.py / refs.py read `.pattern`, the `_JsReadMap` adapter, ...). The overlay is NEVER committed;
#   5. six gates, one after another, each alone under its timeout, PID and exit code in DIR/pids.txt, a line per gate in
#      DIR/gates/summary.txt, DIR/gates/done when the last has ended:
#        g3  node tools/conformance/run.mjs --suite ts2py                                  (2400 s)
#        g4  node tools/conformance/run.mjs --all                                          (10800 s)
#        g5  .venv/bin/python -m pytest runtime-py tools -q -p no:cacheprovider --continue-on-collection-errors (5400 s)
#        g8  .venv/bin/python -m pytest runtime-py/tests/test_ts2py_fresh.py -q -p no:cacheprovider (1200 s)
#        g3self, g8self  g3 and g8 again with crabpot as the suites' OWN compiler (DIR/bin/cargo answers their
#             `cargo run .. tools/ts2py/Cargo.toml`), so `committed/*` compares crabpot with crabpot, not with ts2py.
#      The plain g3/g4/g5/g8 are EXPECTED to be red (the freshness tests compare the committed tree with ts2py's output):
#      a gate's own exit code is not the verdict, step 7 is.
#   6. the worktree is restored and removed WITHOUT --force. If anything of ours is left behind, it stays and the script says so.
#   7. the VERDICT (trial_verdict.py, also in DIR/gates/verdict.txt): every failing test name of every gate against
#      bantamkit-expected.toml. It prints class / count / reason, then:
#        UNLISTED <gate>: <name>  a failure nobody has explained: read DIR/gates/<gate>.log. Fix the compiler, or (with a
#                                 cause, and never for a compiler defect) add exactly that name to the list.
#        BROKEN ...               a gate gave no verdict (timeout, crash, cut log, counts that do not add up) or a
#                                 regenerate command reported refusals.
#        STALE <gate>: <name>     listed but no longer failing: take it off the list. It does not turn the verdict red.
#
# --dry-run prints the plan (every command and limit) and changes nothing. Offline: no network is used; the wheelhouse and
# npm cache come from ~/.cache/bantamkit-offline (read-only). Exit 0 = VERDICT: GREEN (no
# UNLISTED, no BROKEN), 1 = VERDICT: RED, 2 = setup error. RUSTUP_HOME and CARGO_HOME must be set when HOME is not
# enough to find the toolchain (the gates run with HOME under DIR, and g3 builds with cargo).
set -u
HERE=$(cd "$(dirname "$0")" && pwd)
ROOT=$(cd "$HERE/../.." && pwd)
CRABPOT=; CLONE=; SCRATCH=; SHA=; PY=${CRABPOT_PYTHON:-}; OVERLAY=; DRY=0
REALHOME=$(python3 -I -c "import os,pwd;print(pwd.getpwuid(os.getuid()).pw_dir)")  # HOME may point elsewhere
OFFLINE=${BANTAMKIT_OFFLINE:-$REALHOME/.cache/bantamkit-offline}
while [ $# -gt 0 ]; do
  case $1 in
    --crabpot) CRABPOT=$2; shift 2;; --bantamkit) CLONE=$2; shift 2;; --scratch) SCRATCH=$2; shift 2;;
    --sha) SHA=$2; shift 2;; --python) PY=$2; shift 2;; --overlay) OVERLAY=$2; shift 2;; --dry-run) DRY=1; shift;;
    -h|--help) sed -n '2,/^set -u/{/^#/p;}' "$0"; exit 0;; *) echo "bantamkit_trial.sh: unknown argument $1" >&2; exit 2;;
  esac
done
die() { echo "bantamkit_trial.sh: $*" >&2; exit 2; }
[ -n "$CRABPOT" ] && [ -n "$CLONE" ] && [ -n "$SCRATCH" ] || die "need --crabpot, --bantamkit and --scratch"
[ -n "$PY" ] || PY=python3
CRABPOT=$(cd "$(dirname "$CRABPOT")" 2>/dev/null && pwd)/$(basename "$CRABPOT")
[ -n "$SHA" ] || SHA=$(python3 -I -c 'import re,sys,tomllib;print(tomllib.load(open(sys.argv[1],"rb"))["repo"][0]["sha"])' "$ROOT/tests/corpus/members/bantamkit.toml")
WT=$SCRATCH/bk; G=$SCRATCH/gates; PIDS=$SCRATCH/pids.txt
SHIM=$SCRATCH/bin
SELF=$(printf 'PATH=%q:$PATH TS2PY_CARGO=%q' "$SHIM" "$SHIM/cargo")
GEN=runtime-py/src/bantamkit/_generated

# The five regenerate commands, expanded from the member file (one shell line each; {out} = the committed _generated dir).
commands() {
  python3 -I - "$ROOT/tests/corpus/members/bantamkit.toml" "$CRABPOT" "$GEN" <<'PY'
import shlex, sys, tomllib
spec = tomllib.load(open(sys.argv[1], "rb"))
for c in spec["command"]:
    args = [a.replace("{crabpot}", sys.argv[2]).replace("{out}", sys.argv[3]) for a in c["args"]]
    print(shlex.join(args))
PY
}
GATES=(
  "g3|2400|node tools/conformance/run.mjs --suite ts2py"
  "g4|10800|node tools/conformance/run.mjs --all"
  "g5|5400|.venv/bin/python -m pytest runtime-py tools -q -p no:cacheprovider --continue-on-collection-errors"
  "g8|1200|.venv/bin/python -m pytest runtime-py/tests/test_ts2py_fresh.py -q -p no:cacheprovider"
  "g3self|2400|$SELF node tools/conformance/run.mjs --suite ts2py"
  "g8self|1200|$SELF .venv/bin/python -m pytest runtime-py/tests/test_ts2py_fresh.py -q -p no:cacheprovider"
)

# The `cargo` of the self arm: the suites' compiler invocation goes to crabpot, with the module flag of
# members/bantamkit.toml that the pin's own command lacks; any other cargo call goes to the real cargo.
write_shim() {
  mkdir -p "$SHIM"
  { echo '#!/usr/bin/env bash'; printf 'REAL=%q\nCRABPOT=%q\n' "$(command -v cargo)" "$CRABPOT"; cat <<'SH'
case "$*" in run*tools/ts2py/Cargo.toml*) ;; *) exec "$REAL" "$@";; esac
while [ $# -gt 0 ] && [ "$1" != "--" ]; do shift; done; shift
has() { case " $all " in *" $1 "*) return 0;; esac; return 1; }
all="$*"
if has --emit-adapters; then has --runtime-module || set -- "$@" --runtime-module ._ts2py_runtime
elif has --runtime-module; then has --adapter-module || set -- "$@" --adapter-module ._ts2py_adapters; fi
exec "$CRABPOT" "$@"
SH
  } > "$SHIM/cargo"
  chmod +x "$SHIM/cargo"
}

if [ $DRY -eq 1 ]; then
  echo "G6b plan (dry run: nothing is created, run or changed)"
  echo "  crabpot : $CRABPOT"; echo "  clone   : $CLONE"; echo "  sha     : $SHA"; echo "  scratch : $SCRATCH"
  echo "  python  : $PY   overlay: ${OVERLAY:-none}   offline cache: $OFFLINE"
  echo "  1. git -C $CLONE worktree add --detach $WT $SHA"
  echo "  2. HOME=$SCRATCH/home; $PY -m venv .venv; .venv/bin/python -m pip install -e 'runtime-py[dev,mcp]' (wheelhouse, no index)"
  echo "     (cd runtime-ts && npm ci --no-audit --no-fund && npm run build)   (npm cache: copy of $OFFLINE/npmcache)"
  echo "  3. regenerate $GEN, from the worktree root:"
  commands | sed 's/^/       /' | cut -c1-200
  [ -n "$OVERLAY" ] && echo "  4. git apply --check $OVERLAY && git apply $OVERLAY   (in the worktree; never committed)"
  echo "     $SHIM/cargo: the g3self / g8self compiler (crabpot)"
  echo "  5. gates (each under timeout -k 30, PID in $PIDS, line in $G/summary.txt, sentinel $G/done):"
  for g in "${GATES[@]}"; do IFS='|' read -r n lim cmd <<<"$g"; echo "       $n  ${lim}s  $cmd"; done
  echo "  6. restore the tracked files, delete the files we generated, git worktree remove $WT (no --force)"
  echo "  7. verdict: trial_verdict.py --expected bantamkit-expected.toml --gates $G (exit 0 green, 1 red)"
  exit 0
fi

[ -f "$CRABPOT" ] || die "no compiler at $CRABPOT"
[ -d "$CLONE/.git" ] || [ -f "$CLONE/.git" ] || die "$CLONE is not a git checkout"
[ ! -e "$SCRATCH" ] || die "$SCRATCH exists; the trial needs a fresh scratch directory"
git -C "$CLONE" cat-file -e "$SHA^{commit}" 2>/dev/null || die "commit $SHA is not in $CLONE (fetch it there first)"
command -v cargo >/dev/null || die "no cargo on PATH (gates g3 and g3self build and replace it)"
[ -d "$OFFLINE/wheelhouse" ] && [ -d "$OFFLINE/npmcache" ] || die "offline cache $OFFLINE lacks wheelhouse or npmcache"
mkdir -p "$SCRATCH/home" "$G"; : > "$PIDS"
cp -R "$OFFLINE/npmcache" "$SCRATCH/npmcache"
write_shim

env_setup() {
  export HOME=$SCRATCH/home npm_config_cache=$SCRATCH/npmcache npm_config_logs_dir=$SCRATCH/home/.npm/_logs
  export NO_UPDATE_NOTIFIER=1 npm_config_update_notifier=false npm_config_registry=http://127.0.0.1:9/ npm_config_audit=false npm_config_fund=false npm_config_prefer_offline=true
  export HTTP_PROXY=http://127.0.0.1:9 HTTPS_PROXY=http://127.0.0.1:9 http_proxy=http://127.0.0.1:9 https_proxy=http://127.0.0.1:9 ALL_PROXY=http://127.0.0.1:9 NO_PROXY=127.0.0.1,localhost,::1 no_proxy=127.0.0.1,localhost,::1
  export PIP_CONFIG_FILE=$OFFLINE/pip.conf PIP_DISABLE_PIP_VERSION_CHECK=1 PIP_CACHE_DIR=$SCRATCH/pipcache
  export TS2PY_PYTHON=$WT/.venv/bin/python
}
env_setup
step() { echo "== $*"; }
step "worktree"; git -C "$CLONE" worktree add --detach "$WT" "$SHA" >/dev/null || die "worktree add failed"
cd "$WT" || exit 2
step "environment"
timeout -k 30 600 "$PY" -m venv .venv || die "venv failed"
timeout -k 30 1200 .venv/bin/python -m pip install -q -e "runtime-py[dev,mcp]" || die "pip install failed (offline wheelhouse incomplete?)"
(cd runtime-ts && timeout -k 30 1200 npm ci --no-audit --no-fund >/dev/null && timeout -k 30 1200 npm run build >/dev/null) || die "npm build failed"
step "regenerate $GEN with $CRABPOT"
RC=0; while IFS= read -r line; do eval "$line" || RC=1; done < <(commands)
[ $RC -eq 0 ] || echo "regeneration reported refusals or errors (exit != 0): the gates still run, on what was written"
if [ -n "$OVERLAY" ]; then
  git apply --check "$OVERLAY" && git apply "$OVERLAY" || die "overlay $OVERLAY does not apply"
fi
: > "$G/summary.txt"
for g in "${GATES[@]}"; do
  IFS='|' read -r n lim cmd <<<"$g"; t0=$(date +%s)
  step "gate $n"
  ( timeout -k 30 "$lim" bash -c "$cmd" ) > "$G/$n.log" 2>&1 &
  pid=$!; echo "$pid gate-$n $cmd" >> "$PIDS"; wait $pid; rc=$?
  echo "$n pid=$pid rc=$rc secs=$(( $(date +%s) - t0 )) :: $(grep -E '^(PASS|FAIL)|passed|failed|^# (pass|fail)' "$G/$n.log" | tail -3 | tr '\n' ' ')" >> "$G/summary.txt"
done
touch "$G/done"
step "restore and remove the worktree"
[ -n "$OVERLAY" ] && git apply -R "$OVERLAY"
git restore --worktree --source=HEAD -- . 2>/dev/null
# The worktree was fresh, so what is untracked under $GEN is what we wrote: the sidecars and the new submodules.
git ls-files -z --others --exclude-standard -- "$GEN" | xargs -0 rm -f --
LEFT=$(git status --porcelain --untracked-files=all)
cd "$ROOT" || exit 2
if [ -z "$LEFT" ] && git -C "$CLONE" worktree remove "$WT"; then echo "worktree removed (no --force)"
else echo "worktree $WT NOT removed; left over: ${LEFT:-(git refused)}"; fi
cat "$G/summary.txt"
step "verdict"
python3 -I "$HERE/trial_verdict.py" --expected "$HERE/bantamkit-expected.toml" --gates "$G" --regen-rc "$RC" | tee "$G/verdict.txt"
exit "${PIPESTATUS[0]}"
