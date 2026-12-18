#!/bin/bash
# gate.sh <branch|commit> [--jobs N] [--threads T] [--no-suite] [--no-speed] [--host H]: the Boolean's land gate in one
# command, one verdict line at the end (VERDICT PASS / CHECK / FAIL: why). Against main where the branch leaves it
# (its merge base with origin/main), on the build host:
#  - every Boolean corpus, parity56, shfall, the knurls and gears replayed (docs/handoff/bool.md's gate), each
#    distinct case once, in shards over the host's cores;
#  - the model suite, its documents in shards;
#  - our time on k25-15, k25-25 and cf-spur-gear, main's binary and the branch's alternating (best of 5; slower beyond
#    main's own round-to-round spread is CHECK);
#  - the branch's kernel, model and model-core tests (FAIL on any).
# Main's results are cached on the host by what they are built from (the crates' git trees, Cargo.lock, the OCCT
# libraries, the corpora, the models), so a gate usually replays the branch alone; the branch's are kept too (once it
# lands they are main's). FAIL: a case that differs from OCCT or fails where main's doesn't, a crash, a document
# matching fewer features. CHECK: a case main takes declined, a document's outcome changed, a timing case >5 % slower.
# The full output: /root/<caller>-scratch/gate-<sha>.log. One gate at a time per host (a lock); builds through rb.sh.
# On the host each replay group, each side's suite, and the shells with the timing take their own slot ticket.
# gate.sh --main: main's results (replay, suite) worked out and cached ahead of the next gate, nothing done when they
# are (an hourly cron: main's kernel moves several times a day, and the first gate after each paid main's side).
# gate.sh --nightly-kall: kall's knurls (45-50 GB a process, not in the per-change gate) replayed on main alone, one
# case at a time, against the night before: bool2's cron at 04:30 UTC (lead 11-12). Its verdict line goes to
# /tmp/lead/kall-status and /root/<caller>-scratch/kall-nightly.log, a FAIL also to /root/bool-scratch/KALL-FAIL.
set -uo pipefail
# (Run from a copy: bash reads a script as it goes, and an edit to the checkout mid-gate broke one run.)
if [ -z "${GATE_HERE:-}" ]; then
  GATE_HERE=$(cd "$(dirname "$0")" && pwd); export GATE_HERE
  copy=$(mktemp /tmp/bool-gate-XXXXXX.sh); cp "$0" "$copy"; exec bash "$copy" "$@"
fi
rm -f "$0"
here=$GATE_HERE
repo=$(git -C "$here" rev-parse --show-toplevel)
caller=$(basename "$repo")
[ $# -ge 1 ] || { sed -n '2,13p' "$0"; exit 2; }
target=$1; shift
# (vibe4 left 11-12 19:55; the land queue and the gates moved to vibe5.)
# Cargo's jobs on the shared host (lead 11-12: 6); main's and the branch's builds at once take half each.
cj=${NOSHAPE_GATE_BUILD_JOBS:-6}
# Builds straight through rb.sh, its cargo wrapper capping the jobs; only the replay and suites take the host's
# ~/bin/slot (lead 11-29, DECISIONS 11-28: crate builds don't queue behind suites).
bslot=
jobs=8; threads=2; suite=1; spd=1; host=${NOSHAPE_GATE_HOST:-${NOSHAPE_RB_HOST:-vibe2}}; nightly=0; mainonly=0
[ "$target" = --nightly-kall ] && { nightly=1; target=origin/main; suite=0; spd=0; }
[ "$target" = --main ] && { mainonly=1; target=origin/main; spd=0; }
while [ $# -gt 0 ]; do
  case $1 in
    --jobs) jobs=$2; shift;; --threads) threads=$2; shift;; --host) host=$2; shift;;
    --no-suite) suite=0;; --no-speed) spd=0;;
    *) echo "gate: unknown option $1"; exit 2;;
  esac
  shift
done
git -C "$repo" fetch -q origin || { echo "VERDICT FAIL: git fetch failed"; exit 1; }
new=$(git -C "$repo" rev-parse --verify -q "$target^{commit}") || { echo "VERDICT FAIL: no commit $target"; exit 1; }
base=$(git -C "$repo" merge-base "$new" origin/main)
scratch=/root/$caller-scratch; mkdir -p "$scratch"
log=$scratch/gate-${new:0:9}.log
t0=$(date +%s)
say() { echo "== gate $(date -u +%H:%M:%S): $*" | tee -a "$log" >&2; }
: > "$log"
say "branch ${new:0:9} ($target) against main ${base:0:9} on $host, $jobs jobs x $threads threads"

# What each test binary is built from: the crates it compiles (path dependencies, followed), the lock file, the
# toolchain, the OCCT patches. A commit that changes none of these gives the same results.
keys() {
  python3 - "$repo" "$1" <<'EOF'
import hashlib, re, subprocess, sys
repo, commit = sys.argv[1], sys.argv[2]
def show(p):
    r = subprocess.run(["git", "-C", repo, "show", f"{commit}:{p}"], capture_output=True, text=True)
    return r.stdout if r.returncode == 0 else ""
def tree(p):
    r = subprocess.run(["git", "-C", repo, "rev-parse", f"{commit}:{p}"], capture_output=True, text=True)
    return r.stdout.strip() if r.returncode == 0 else "none"
paths = dict(re.findall(r'^(noshape-[\w-]+)\s*=\s*\{\s*path\s*=\s*"([^"]+)"', show("Cargo.toml"), re.M))
def closure(crate):
    seen, todo = set(), [crate]
    while todo:
        c = todo.pop()
        if c in seen or c not in paths:
            continue
        seen.add(c)
        todo += re.findall(r'^(noshape-[\w-]+)', show(paths[c] + "/Cargo.toml"), re.M)
    return sorted(paths[c] for c in seen)
common = ["Cargo.lock", "Cargo.toml", "rust-toolchain.toml", ".cargo", "patches/occt", "crates/workspace-hack"]
# (OCCT's side of a replay: the kernel and the parts of crates/brep it calls with noshape's Boolean off (the mesher
# op_boolean's grouping meshes with), not the Boolean.)
occt = ["crates/kernel/src", "crates/kernel/cpp", "crates/kernel/build.rs", "crates/kernel/Cargo.toml", "crates/brep/Cargo.toml", "crates/brep/src/lib.rs", "crates/brep/src/nurbs.rs", "crates/brep/src/mesh"]
for paths in [closure("noshape-kernel") + common, closure("noshape-ops") + common + ["tests/parity-models"], occt + common]:
    parts = [f"{p} {tree(p)}" for p in paths]
    print(hashlib.sha1("\n".join(parts).encode()).hexdigest()[:16], end=" ")
print()
EOF
}
read -r base_rk base_sk base_ok < <(keys "$base")
read -r new_rk new_sk new_ok < <(keys "$new")
# The model corpus as it is now, hard links (the 10-min sync replaces files, so the snapshot keeps the old data), for
# both sides and the cache keys; deleted at the end (DECISIONS 11-16: a refs.jsonl rewritten mid-run failed a gate).
snap="tmp/bool-gate/models-$caller-${new:0:9}-$$"
ssh -o BatchMode=yes "$host" "mkdir -p ~/tmp/bool-gate && cp -al ~/parity/models ~/$snap" || { say "no snapshot of the models on $host"; echo "VERDICT FAIL: $host unreachable"; exit 1; }
trap 'ssh -o BatchMode=yes "$host" "rm -rf ~/$snap" 2>/dev/null' EXIT
models="NOSHAPE_GATE_MODELS=\$HOME/$snap"
hostfp=$(ssh -o BatchMode=yes "$host" "NOSHAPE_GATE_MODELS=~/$snap python3 - fp" < "$here/gate-host.py") || { say "no fingerprint from $host"; echo "VERDICT FAIL: $host unreachable"; exit 1; }
rfp=$(echo "$hostfp" | python3 -c 'import json,sys; print(json.load(sys.stdin)["replay"][:12])')
sfp=$(echo "$hostfp" | python3 -c 'import json,sys; print(json.load(sys.stdin)["suite"][:12])')
key() { echo "$1-$2"; }
bkey_r=$(key "$base_rk" "$rfp"); nkey_r=$(key "$new_rk" "$rfp")
bkey_s=$(key "$base_sk" "$sfp"); nkey_s=$(key "$new_sk" "$sfp")
bkey_o=$(key "$base_ok" "$rfp"); nkey_o=$(key "$new_ok" "$rfp")
cached() { ssh -o BatchMode=yes "$host" "test -s ~/agents/bool-gate/cache/$1-$2.tsv"; }
# (Main's suite keeps the documents it translates there; each side regenerates them as saved: gate-host.py SAVED.)
hassaved() { ssh -o BatchMode=yes "$host" "test -d ~/agents/bool-gate/saved/$1"; }
# The run in parts, each its own slot ticket (lead 12-10: none over 90 min, so others' runs go between): each replay
# group and the suite a side, the shells and the timing; the verdict from their results, outside the slot.
# part <worktree> <part> <gate-host.py run's options>
part() {
  local wt=$1 p=$2; shift 2
  local slot="\$([ -x bin/slot ] && echo bin/slot)"; [ "$p" = verdict ] && slot=
  (cd "$wt" && NOSHAPE_RB_HOST=$host tools/tiers/rb.sh bash -c "cd ~ && $models $slot python3 agents/bool-gate/bin/gate-host.py run --part $p $(printf '%q ' "$@")") 2>&1 | tee -a "$log" | grep -E '^(gate-host|VERDICT|replay|model suite|speed|tolerance retries|shells)' >&2
}
# sides <worktree> <out> <role>...: each role's replay groups and suite not cached yet (role NAME:RKEY:SKEY:...:OBIN)
sides() {
  local wt=$1 o=$2 r g; shift 2
  local groups; groups=$(ssh -o BatchMode=yes "$host" "$models python3 agents/bool-gate/bin/gate-host.py groups")
  for r in "$@"; do
    IFS=: read -r rn rk sk _ _ ob <<< "$r"
    for g in $groups; do
      cached "$rk" replay || cached "$rk" "replay-$g" || part "$wt" "$g" --out "$o" --jobs "$jobs" --threads "$threads" --role "$r"
    done
    [ "$ob" = - ] || { cached "$sk" suite && { [ "$rn" != base ] || hassaved "$sk"; }; } || part "$wt" suite --out "$o" --jobs "$jobs" --threads "$threads" --role "$r"
  done
}

# One gate per host at a time: its worktrees, target dirs and cores. (By the host's own name: two ssh names for one
# host (vibe6, vibex6) are one lock.)
hname=$(ssh -o BatchMode=yes -o ConnectTimeout=20 "$host" hostname -s) || { say "$host doesn't answer"; exit 1; }
lock=/root/projects/noshape-wt/.bool-gate-$hname.lock
exec 9> "$lock"
flock -n 9 || { say "waiting for another gate on $host"; flock 9; }
# The gate's target dirs on the host kept fresh while it runs: the lead's stale-targets.sh deletes a target untouched
# for 24 h, and a cached main builds nothing (12-09: main's binary went from under the 1703 gate's speed step).
keep_targets() { ssh -o BatchMode=yes "$host" "for t in ~/agents/bool-gate-base/target ~/agents/$caller-gate/target; do [ -d \$t ] && touch \$t; done" 2>/dev/null; }
keep_targets
( exec 9>&-; while sleep 600 && kill -0 $$ 2>/dev/null; do keep_targets; done ) & keeper=$!
trap 'kill $keeper 2>/dev/null; ssh -o BatchMode=yes "$host" "rm -rf ~/$snap" 2>/dev/null' EXIT

# Main alone, cached ahead of gates.
if [ $mainonly = 1 ]; then
  if cached "$bkey_r" replay && cached "$bkey_s" suite && hassaved "$bkey_s" && cached "$bkey_s-on-$bkey_s" saved; then say "main ${base:0:9}: already cached"; exit 0; fi
  wt_base=/root/projects/noshape-wt/bool-gate-base
  [ -d "$wt_base" ] || git -C "$repo" worktree add -q --detach "$wt_base" origin/main >> "$log" 2>&1
  git -C "$wt_base" checkout -q -f --detach "$base" && git -C "$wt_base" clean -fdq
  ops=0; cached "$bkey_s" suite && hassaved "$bkey_s" && cached "$bkey_s-on-$bkey_s" saved || ops=1
  cmd="export CARGO_BUILD_JOBS=$cj; cargo test --release -p noshape-kernel --test all --no-run"; [ $ops = 1 ] && cmd="$cmd && cargo test --release -p noshape-ops --test all --no-run"
  (cd "$wt_base" && NOSHAPE_RB_HOST=$host tools/tiers/rb.sh bash -c "$bslot bash -c '$cmd'" > "$scratch/gate-build-base.log" 2>&1) || { say "main doesn't build"; exit 1; }
  bins=$(grep -E 'Executable tests/all.rs' "$scratch/gate-build-base.log" | sed -n 's|.*(\(.*\)).*|\1|p')
  bk=$(echo "$bins" | sed -n 1p); bo=-; [ $ops = 1 ] && bo=$(echo "$bins" | sed -n 2p)
  ssh -o BatchMode=yes "$host" "mkdir -p ~/agents/bool-gate/bin ~/agents/bool-gate/runs" && scp -q "$here/gate-host.py" "$host:agents/bool-gate/bin/gate-host.py"
  sides "$wt_base" "agents/bool-gate/runs/main-${base:0:9}" "base:$bkey_r:$bkey_s:$bkey_o:$bk:$bo" 2> /dev/null
  [ "$bo" = - ] || part "$wt_base" saved --out "agents/bool-gate/runs/main-${base:0:9}" --jobs "$jobs" --threads "$threads" --role "base:$bkey_r:$bkey_s:$bkey_o:$bk:$bo" 2> /dev/null
  part "$wt_base" verdict --out "agents/bool-gate/runs/main-${base:0:9}" --cmp base base --role "base:$bkey_r:$bkey_s:$bkey_o:$bk:$bo" > /dev/null 2>&1
  say "main ${base:0:9}: replay $(cached "$bkey_r" replay && echo cached || echo 'not cached (a shard without results)'), suite $(cached "$bkey_s" suite && echo cached || echo 'not cached'), $(( ($(date +%s) - t0) / 60 )) min"
  exit 0
fi

# The nightly kall run: main's kernel tests built in main's worktree, kall replayed alone, compared with the night before.
if [ $nightly = 1 ]; then
  wt_base=/root/projects/noshape-wt/bool-gate-base
  [ -d "$wt_base" ] || git -C "$repo" worktree add -q --detach "$wt_base" origin/main >> "$log" 2>&1
  git -C "$wt_base" checkout -q -f --detach "$base" && git -C "$wt_base" clean -fdq
  build() { (cd "$1" && NOSHAPE_RB_HOST=$host tools/tiers/rb.sh bash -c "$bslot bash -c 'export CARGO_BUILD_JOBS=$cj; cargo test --release -p noshape-kernel --test all --no-run'" > "$2" 2>&1); }
  build "$wt_base" "$scratch/gate-build-base.log" || { echo "VERDICT FAIL: main ${base:0:9} doesn't build" | tee -a "$scratch/kall-nightly.log"; exit 1; }
  bk=$(grep -E 'Executable tests/all.rs' "$scratch/gate-build-base.log" | sed -n 's|.*(\(.*\)).*|\1|p' | head -1)
  ssh -o BatchMode=yes "$host" "mkdir -p ~/agents/bool-gate/bin ~/agents/bool-gate/runs ~/agents/bool-gate/nightly" && scp -q "$here/gate-host.py" "$host:agents/bool-gate/bin/gate-host.py"
  night=$(date -u +%m%d); corp=${NOSHAPE_NIGHTLY_CORPORA:-kall}  # (another corpus: to try the run)
  out="agents/bool-gate/runs/kall-$night"
  (cd "$wt_base" && NOSHAPE_RB_HOST=$host tools/tiers/rb.sh bash -c "cd ~ && $models \$([ -x bin/slot ] && echo bin/slot) python3 agents/bool-gate/bin/gate-host.py run --out $out --jobs 1 --threads 8 --corpora $corp --role main:kall-$night-${base:0:9}:-:$bkey_o:$bk:- && cp $out/kall-$night-${base:0:9}-replay.tsv agents/bool-gate/nightly/kall-$night.tsv && prev=\$(ls agents/bool-gate/nightly/kall-*.tsv | grep -v kall-$night.tsv | tail -1) && if [ -n \"\$prev\" ]; then python3 agents/bool-gate/bin/gate-host.py cmpfiles \$prev agents/bool-gate/nightly/kall-$night.tsv; else echo \"VERDICT PASS: the first night, nothing to compare: \$(cut -f4 agents/bool-gate/nightly/kall-$night.tsv | sort | uniq -c | tr -s ' ' | paste -sd, -)\"; fi") >> "$log" 2>&1
  v=$(grep '^VERDICT' "$log" | tail -1); [ -n "$v" ] || v="VERDICT FAIL: the nightly kall run gave no verdict ($log)"
  line="$(date -u +%m-%d) kall on main ${base:0:9}: $v"
  echo "$line" | tee -a "$scratch/kall-nightly.log"; mkdir -p /tmp/lead; echo "$line" > /tmp/lead/kall-status
  case $v in "VERDICT PASS"*) exit 0;; "VERDICT CHECK"*) exit 3;; *) echo "$line" >> /root/bool-scratch/KALL-FAIL; exit 1;; esac
fi

# The two worktrees (warm target dirs on the host): main's shared, the branch's per caller.
wt_base=/root/projects/noshape-wt/bool-gate-base
wt_new=/root/projects/noshape-wt/$caller-gate
for wt in "$wt_base" "$wt_new"; do
  [ -d "$wt" ] || git -C "$repo" worktree add -q --detach "$wt" origin/main >> "$log" 2>&1
done
git -C "$wt_base" checkout -q -f --detach "$base" && git -C "$wt_base" clean -fdq
git -C "$wt_new" checkout -q -f --detach "$new" && git -C "$wt_new" clean -fdq

# Builds: the kernel's tests always (the timing rounds run main's and the branch's), the ops tests when a suite
# result is missing. Main's and the branch's at once.
build() { # <worktree> <with ops 0/1> <out file>
  local cmd="export CARGO_BUILD_JOBS=$(( (cj + 1) / 2 )); cargo test --release -p noshape-kernel --test all --no-run"
  [ "$2" = 1 ] && cmd="$cmd && cargo test --release -p noshape-ops --test all --no-run"
  (cd "$1" && NOSHAPE_RB_HOST=$host tools/tiers/rb.sh bash -c "$bslot bash -c '$cmd'" > "$3" 2>&1)
}
# (The build's test binaries in its order: the kernel's first, the ops' second.)
exe() { grep -E 'Executable tests/all.rs' "$1" | sed -n 's|.*(\(.*\)).*|\1|p' | sed -n "$2p"; }
need_bs=0; need_ns=0
if [ $suite = 1 ]; then
  cached "$bkey_s" suite && hassaved "$bkey_s" && cached "$bkey_s-on-$bkey_s" saved || need_bs=1
  cached "$nkey_s" suite && { [ "$nkey_s" = "$bkey_s" ] || cached "$nkey_s-on-$bkey_s" saved; } || need_ns=1
fi
say "cache: main replay $(cached "$bkey_r" replay && echo hit || echo miss), suite $([ $suite = 0 ] && echo off || { [ $need_bs = 0 ] && echo hit || echo miss; }); branch replay $(cached "$nkey_r" replay && echo hit || echo miss), suite $([ $suite = 0 ] && echo off || { [ $need_ns = 0 ] && echo hit || echo miss; })"
build "$wt_base" $need_bs "$scratch/gate-build-base.log" & pb=$!
build "$wt_new" $need_ns "$scratch/gate-build-new.log" & pn=$!
wait $pb; rb=$?; wait $pn; rn=$?
cat "$scratch/gate-build-base.log" "$scratch/gate-build-new.log" >> "$log"
[ $rn = 0 ] || { say "the branch doesn't build (tail of $scratch/gate-build-new.log):"; tail -20 "$scratch/gate-build-new.log" >&2; echo "VERDICT FAIL: the branch doesn't build"; exit 1; }
[ $rb = 0 ] || { say "main doesn't build: $scratch/gate-build-base.log"; echo "VERDICT FAIL: main ${base:0:9} doesn't build here"; exit 1; }
bk=$(exe "$scratch/gate-build-base.log" 1); nk=$(exe "$scratch/gate-build-new.log" 1)
bo=-; no=-
[ $need_bs = 1 ] && bo=$(exe "$scratch/gate-build-base.log" 2)
[ $need_ns = 1 ] && no=$(exe "$scratch/gate-build-new.log" 2)
[ -n "$bk" ] && [ -n "$nk" ] || { echo "VERDICT FAIL: no test binary in the build output ($scratch/gate-build-*.log)"; exit 1; }
say "built in $(( $(date +%s) - t0 )) s; running"

# The branch's own tests of the crates the Boolean reaches, as the land queue runs them (a model test catches what no
# corpus has: a round's torus split at its seam, 11-12): the kernel's, the model's, model-core's. Also the T2 that keeps
# the 96-slab Shell's work well inside its bound (an OCCT patch that adds steps fails here, not in a user's Shell).
tests="export CARGO_BUILD_JOBS=$cj; cargo test --release -p noshape-kernel --test all && cargo test --release -p noshape-kernel --test all shell::a_96_slab_fuzz_shell_stays_well_inside_the_slab_work_bound -- --ignored --exact && cargo test --release -p noshape-model --test all && cargo test --release -p noshape-model-core --lib"
# (Beside the run, not before it: 11 min of a 40-min warm gate.)
(cd "$wt_new" && NOSHAPE_RB_HOST=$host tools/tiers/rb.sh bash -c "$tests" > "$scratch/gate-tests.log" 2>&1) & ptests=$!

# The run: the gate's host script (this checkout's) from the branch's worktree.
ssh -o BatchMode=yes "$host" "mkdir -p ~/agents/bool-gate/bin ~/agents/bool-gate/runs" && scp -q "$here/gate-host.py" "$host:agents/bool-gate/bin/gate-host.py"
out="agents/bool-gate/runs/$caller-${new:0:9}-$(date -u +%m%d-%H%M%S)"
roles=(--role "base:$bkey_r:$bkey_s:$bkey_o:$bk:$bo" --role "new:$nkey_r:$nkey_s:$nkey_o:$nk:$no")
sides "$wt_new" "$out" "base:$bkey_r:$bkey_s:$bkey_o:$bk:$bo" "new:$nkey_r:$nkey_s:$nkey_o:$nk:$no"
args=(--out "$out" --jobs "$jobs" --threads "$threads" "${roles[@]}" --shells "$bk" "$nk")
# (A branch that leaves the kernel's crates alone times the same as main.)
[ $spd = 1 ] && [ "$base_rk" != "$new_rk" ] && args+=(--speed "$bk" "$nk")
# (Main's saved documents regenerated by each side; only when the two sides' suites are different builds.)
[ "$nkey_s" = "$bkey_s" ] || [ "$bo$no" = -- ] || part "$wt_new" saved "${args[@]}"
part "$wt_new" shells "${args[@]}"
part "$wt_new" verdict "${args[@]}" --cmp base new
wait $ptests; rt=$?
grep -E '^test result|FAILED$' "$scratch/gate-tests.log" >> "$log"
failed=$(grep -E '^test .* FAILED$' "$scratch/gate-tests.log" | sed 's/^test //; s/ \.\.\. FAILED$//' | head -3 | paste -sd, -)
say "crate tests: $([ $rt = 0 ] && echo pass || echo "fail ${failed:-(build or run; $scratch/gate-tests.log)}")"
ssh -o BatchMode=yes "$host" "find ~/agents/bool-gate/runs -mindepth 1 -maxdepth 1 -mtime +2 -exec rm -rf {} +" 2>/dev/null
v=$(grep '^VERDICT' "$log" | tail -1)
[ -n "$v" ] || v="VERDICT FAIL: the run gave no verdict (see $log)"
[ $rt = 0 ] || v="VERDICT FAIL: crate tests: ${failed:-see $scratch/gate-tests.log} (the run: ${v#VERDICT })"
echo "$v (branch ${new:0:9} vs main ${base:0:9}, $(( ($(date +%s) - t0) / 60 )) min; $log)"
case $v in "VERDICT PASS"*) exit 0;; "VERDICT CHECK"*) exit 3;; *) exit 1;; esac
