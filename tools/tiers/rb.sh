#!/bin/bash
# rb.sh: run a build or test command on a build server (per tools/tiers/rb-hosts) instead of this machine,
# which agents' builds kept at 2-3x its cores (11-01: building agents spent ~80% of their day waiting on compiles).
# Syncs this worktree as it is (uncommitted changes included; not .git, not target dirs) to the host's ~/agents/<worktree>/src,
# runs the command there with that worktree's own target dir (~/agents/<worktree>/target, kept warm between runs) and
# streams its output; the exit code is the command's.
#   tools/tiers/rb.sh cargo test -p noshape-brep --lib
#   tools/tiers/rb.sh cargo test -p noshape-model --test all knurl -- --ignored
#   tools/tiers/rb.sh --get noshape cargo build -p noshape   # then copies target/debug/noshape back into
#                                                            # $CARGO_TARGET_DIR/debug/ to run the app here
# NOSHAPE_RB_HOST overrides the host; NOSHAPE_RB_LOCAL=1 (or neither the host nor vibe2 reachable) runs the command here instead.
# Without NOSHAPE_RB_HOST, a plain cargo run whose host (a Mac or spark) has runs waiting goes to the least busy of the three
# (`pick`). Timing, x86, private docs and scripts with a host's own paths stay: name their host with NOSHAPE_RB_HOST.
# NOSHAPE_RB_ONLY=1: on that host or not at all (exit 255 when it can't be reached).
set -uo pipefail
cd "$(git rev-parse --show-toplevel)"
name=$(basename "$PWD"); dir="agents/$name"
# The host: NOSHAPE_RB_HOST, else this worktree's line in tools/tiers/rb-hosts, else vibe2 (also when that one is down).
host=${NOSHAPE_RB_HOST:-}
if [ -z "$host" ]; then
  while read -r pat h; do
    case "$pat" in ''|'#'*) continue;; esac
    # shellcheck disable=SC2254
    case "$name" in $pat) host=$h; break;; esac
  done < tools/tiers/rb-hosts 2>/dev/null
fi
host=${host:-vibe2}
# How many runs a host has ahead of us (held slot + queue), plus one when this worktree has no warm target there.
ahead() {
  case "$1" in
    spark) ssh -o BatchMode=yes -o ConnectTimeout=5 spark "[ -e /run/noshape-hold ] && exit 1; n=\$(pgrep -u \$USER -fc '[l]ocal/bin/cargo'); [ -d ~/$dir/target ] || n=\$((n+1)); echo \$n";;
    *) ssh -o BatchMode=yes -o ConnectTimeout=5 "$1" "cd ~/noshape-host || exit 1; n=\$(ls slotq | wc -l); [ -d slot1.d ] && n=\$((n+1)); [ -d $dir/target ] || n=\$((n+1)); echo \$((n))";;
  esac 2>/dev/null
}
# A command any of the three can run: it calls cargo and names no path, slot or timing of one host (scripts are read too).
movable() {
  local text="$*" a
  for a in "$@"; do case "$a" in *.sh) [ -f "$a" ] && text+=$(<"$a");; esac; done
  [[ "$text" == *cargo* && ! "$text" =~ noshape-host|~/|HOME|/home/|/Users/|slot|tlock|NOSHAPE_PARITY|--release|--get ]]
}
pick() {
  local t h n best=$host own least; own=$(ahead "$host"); own=${own:-99}; least=$own
  [ "$own" -eq 0 ] && return
  t=$(mktemp -d); for h in ymini ymini2 spark; do [ "$h" = "$host" ] || ahead "$h" > "$t/$h" & done; wait
  for h in ymini ymini2 spark; do n=$(cat "$t/$h" 2>/dev/null); [ -n "$n" ] && [ "$n" -lt "$least" ] && { best=$h; least=$n; }; done
  rm -rf "$t"
  [ "$best" != "$host" ] && echo "== rb: $host has $own ahead, using $best ($least)" >&2
  host=$best
}
if [ -z "${NOSHAPE_RB_HOST:-}" ] && [ "${NOSHAPE_RB_LOCAL:-0}" != 1 ]; then
  case "$host" in ymini|ymini2|spark) movable "$@" && pick;; esac
fi
only=${NOSHAPE_RB_ONLY:-0} here=${NOSHAPE_RB_LOCAL:-0}
up() { ssh -o BatchMode=yes -o ConnectTimeout="$2" "$1" true 2>/dev/null; }
if [ "$only" = 1 ]; then
  here=0; up "$host" 20 || { echo "== rb: $host unreachable" >&2; exit 255; }
elif [ "$here" != 1 ] && ! up "$host" 5; then
  if [ "$host" != vibe2 ] && up vibe2 5; then echo "== rb: $host unreachable, using vibe2" >&2; host=vibe2; else here=1; fi
fi
# On the user's Mac everything of ours lives in ~/noshape-host (no links in its home folder).
env=noshape-env.sh; case "$host" in ymini|ymini2|mac) true;; *) false;; esac && { dir="noshape-host/$dir"; env=noshape-host/env.sh; }
get=()
while [ "${1:-}" = --get ]; do get+=("$2"); shift 2; done
[ $# -gt 0 ] || { echo "usage: rb.sh [--get <bin>]... <command...>"; exit 2; }
[ "$here" != 1 ] || { echo "== rb: here ($host and vibe2 unreachable, or NOSHAPE_RB_LOCAL=1)" >&2; exec "$@"; }
# Times (-t) kept so cargo rebuilds only what changed; deleted files go too (--delete).
# On the user's Mac transfers are capped so they never crowd out the user's own connection (user 11-22).
bw=(); case "$host" in ymini|ymini2|mac) true;; *) false;; esac && bw=(--bwlimit=6000)
# A worktree new to the host starts from its newest copy there, so only the differences cross the network (1.8 GB otherwise),
# without a build folder left in it (22 GB in every new copy on spark, 12-24).
ssh -o BatchMode=yes "$host" "[ -d ~/$dir/src ] || { mkdir -p ~/$dir; s=\$(ls -td ~/${dir%/*}/*/src 2>/dev/null | head -1); [ -n \"\$s\" ] && { cp -Rpc \"\$s\" ~/$dir/src.new 2>/dev/null || { rm -rf ~/$dir/src.new; cp -Rp \"\$s\" ~/$dir/src.new; }; } && { rm -rf ~/$dir/src.new/target; mv ~/$dir/src.new ~/$dir/src; }; }; mkdir -p ~/$dir/src" && rsync -a "${bw[@]}" --delete --exclude=.git --exclude=/target --exclude='/target-*' -e "ssh -o BatchMode=yes" ./ "$host:$dir/src/" \
  || { echo "== rb: sync to $host failed" >&2; [ "$only" = 1 ] && exit 255; exit 1; }
cmd=$(printf '%q ' "$@")
# The remote run stops when this ssh does (-tt gives it a terminal, so a killed rb.sh kills the build there too).
# On the user's Mac our runs take the lowest priority: the user's own apps (and Noshape itself) stay responsive.
nl=5; case "$host" in ymini|ymini2|mac) true;; *) false;; esac && nl=19
[ "$host" = spark ] && nl=15
ssh -q -tt -o BatchMode=yes "$host" ". ~/$env; export CARGO_TARGET_DIR=~/$dir/target; \
  T=\$(mktemp -d -t noshape-run-XXXXXX) && export TMPDIR=\$T NOSHAPE_RUN_TMP=\$T; \
  [ -n \"\${NOSHAPE_CONFIG_DIR:-}\" ] || export NOSHAPE_CONFIG_DIR=\$(mktemp -d -t noshape-config-XXXXXX); \
  cd ~/$dir/src && nice -n $nl $cmd; r=\$?; [ -z \"\$T\" ] || rm -rf \"\$T\"; exit \$r" 2>&1 | tr -d '\r'
rc=${PIPESTATUS[0]}
# A binary built there has that build's source paths compiled in (the app's icons and assets): make the same path
# here point at this worktree, so the copied app finds them (skasm 11-01).
if [ ${#get[@]} -gt 0 ]; then
  rhome=$(ssh -o BatchMode=yes "$host" 'echo $HOME'); mkdir -p "$rhome/$dir"; ln -sfn "$PWD" "$rhome/$dir/src"
fi
out="${CARGO_TARGET_DIR:-$PWD/target}/debug"
for b in "${get[@]}"; do
  mkdir -p "$out"
  rsync -a "${bw[@]}" -e "ssh -o BatchMode=yes" "$host:$dir/target/debug/$b" "$out/$b" && echo "== rb: copied $b to $out/$b" >&2
done
exit $rc
