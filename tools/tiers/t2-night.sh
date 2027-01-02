#!/bin/bash
# The nightly T2 run in parts (t2-names.py --parts), each a job of its own of at most 90 minutes with its own ticket for the
# host's slot, so that other jobs go in between. Run it in a checkout of the commit to test.
# Usage: tools/tiers/t2-night.sh <folder for the logs> [part...]
#   T2_SLOT   the command that waits for the host's turn (~/bin/slot where there is one; empty: none)
#   T2_LIMIT  the limit on a part, once it runs (90m)
# <folder>/status has a line per part, RED "not run" until it has its verdict, then the verdict and by name what failed or
# has no result: a run that is ended midway shows red. Exit 1 if any part is red.
cd "$(dirname "$0")/../.." || exit 1
out=${1:?a folder for the logs}; shift
mkdir -p "$out" && out=$(cd "$out" && pwd) || exit 1
# The Boolean tests over several corpora (brep_replay::) read these, where the host has them.
if [ -z "${NOSHAPE_BOOL_CORPORA:-}" ]; then
  for c in parity56 bool-corpus corpus5; do
    d=$HOME/agents/bool-corpora/$c; [ -d "$d" ] && NOSHAPE_BOOL_CORPORA=${NOSHAPE_BOOL_CORPORA:+$NOSHAPE_BOOL_CORPORA:}$d
  done
  export NOSHAPE_BOOL_CORPORA
fi
# (parity_assemblies reads live's documents by a name of its own.)
[ -z "${NOSHAPE_PARITY_MODELS:-}" ] || export NOSHAPE_PARITY_ASSEMBLIES="${NOSHAPE_PARITY_ASSEMBLIES:-$NOSHAPE_PARITY_MODELS}"
slot=${T2_SLOT-$([ -x "$HOME/bin/slot" ] && echo "$HOME/bin/slot")}
parts=("$@"); [ $# -gt 0 ] || parts=($(python3 tools/tiers/t2-names.py --parts)) || exit 1
sha=$(git rev-parse --short HEAD)
for p in "${parts[@]}"; do
  python3 tools/tiers/t2-names.py . "$p" > /dev/null || exit 1
  rm -f "$out/$p.log"; echo "RED $p: not run" > "$out/$p.verdict"
done
# (Written whole after each part: whoever reads it finds the parts still to come as red.)
status() { local p; { echo "T2 on $sha, $(date -u +%FT%H:%MZ): $1"; for p in "${parts[@]}"; do cat "$out/$p.verdict"; done; } > "$out/status.new" && mv "$out/status.new" "$out/status"; }
status running
for p in "${parts[@]}"; do
  echo "RED $p: begun, ended without a verdict" > "$out/$p.verdict"; status running
  SLOT_MIN_GB=${SLOT_MIN_GB:-12} $slot timeout -k 60 "${T2_LIMIT:-90m}" nice -n 10 tools/tiers/t2.sh --part "$p" > "$out/$p.log" 2>&1
  rc=$?
  python3 tools/tiers/t2-judge.py . "$p" "$out/$p.log" "$rc" > "$out/$p.verdict.new"
  [ -s "$out/$p.verdict.new" ] && mv "$out/$p.verdict.new" "$out/$p.verdict"
  status running
done
red=$(for p in "${parts[@]}"; do head -n 1 "$out/$p.verdict"; done | grep -vc "^GREEN")
if [ "$red" = 0 ]; then status GREEN; else status "RED, $red of ${#parts[@]} parts"; fi
head -n 1 "$out/status"; [ "$red" = 0 ]
