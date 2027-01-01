#!/usr/bin/env bash
# The weekly knurl run (Sundays, unit bool-knurl-week; docs/TESTS.md): noshape's own Boolean on the corpus "kall", the last
# release against main, judged without OCCT by knurl-week.py. Runs on vibe2 in slot tickets of 40 minutes, each queued
# only while nobody else waits there, so release checks and gates go first.
#   knurl-week.sh                       the whole run; result in $out/<day>/result.txt, its last line in $out/status
#   knurl-week.sh --status              one line; red (exit 1) without a green run that ended in the last 8 days
# KNURL_REPO (the clone with the commits; else this tree), KNURL_HOST (vibe2), KNURL_OUT (/root/bool-scratch/knurl-week), KNURL_RELEASE, KNURL_MAIN (commits), KNURL_PATIENCE (hours
# to wait for the host in all: 36).
set -uo pipefail
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); tree=$(cd "$here/../.." && pwd); repo=${KNURL_REPO:-$tree}
host=${KNURL_HOST:-vibe2}; out=${KNURL_OUT:-/root/bool-scratch/knurl-week}; on=agents/bool-knurl
volumes=${KNURL_VOLUMES:-$here/knurl-volumes.txt}
mkdir -p "$out"

if [ "${1:-}" = --status ]; then
  line=$(tail -n 1 "$out/status" 2>/dev/null) || line=
  when=$(stat -c %Y "$out/status" 2>/dev/null || echo 0); age=$((($(date +%s) - when) / 86400))
  [ -n "$line" ] || { echo "RED: the weekly knurl run has never ended"; exit 1; }
  [ $age -lt 8 ] || { echo "RED: no weekly knurl run ended for $age days; the last one: $line"; exit 1; }
  echo "$line"; [[ $line == GREEN* ]]; exit
fi

day=$(date -u +%F); dir=$out/$day; log=$dir/log.txt; mkdir -p "$dir"
exec 8> "$out/lock"; flock -n 8 || { echo "a weekly run is going already"; exit 2; }
say() { echo "$(date -u +%T) $*" | tee -a "$log"; }
# (Until it ends well the run counts as red: a run stopped from outside leaves this line behind.)
echo "RED $day: started $(date -u +%H:%M), not ended" > "$out/status"
red() { say "RED: $*"; echo "RED $day: $* ($log)" > "$out/status"; exit 1; }
at() { ssh -o BatchMode=yes -o ConnectTimeout=20 -o ServerAliveInterval=30 "$host" "$@" < /dev/null; }

git -C "$repo" fetch -q origin --tags --force || red "git fetch failed"
tag=$(git -C "$repo" tag -l 'v[0-9]*.[0-9]*.[0-9]*' --sort=-v:refname | head -n 1)
release=$(git -C "$repo" rev-parse --verify -q "${KNURL_RELEASE:-$tag}^{commit}") || red "no release to compare with"
main=$(git -C "$repo" rev-parse --verify -q "${KNURL_MAIN:-last-green}^{commit}") || red "no green main"
say "release ${KNURL_RELEASE:-$tag} ${release:0:9}, main ${main:0:9}, on $host"

deadline=$(($(date +%s) + ${KNURL_PATIENCE:-36} * 3600))
# ticket <log> <command>: a slot ticket, queued once no other waits and nothing runs in the slot; ended from outside (or
# its 40 minutes over, exit 75) it runs again, up to $tries times.
tries=40
ticket() {
  local to=$1 cmd=$2 rc=1 try said=
  for try in $(seq $tries); do
    while :; do
      [ "$(date +%s)" -lt $deadline ] || { say "the host was never free in time"; return 124; }
      # (Another ticket, or a running one whose owner line isn't empty.)
      at '! ~/bin/slot --status | grep -q "^live" && ! [ -s ~/.suite-slot.owner ]' && break
      [ -z "$said" ] && say "waiting for $host's other tickets"; said=1
      sleep "${KNURL_PAUSE:-120}"
    done
    at "~/bin/slot nice -n 19 bash -c $(printf %q "$cmd")" >> "$to" 2>&1; rc=$?
    case $rc in 75|129|13[0-9]|143|255) sleep "${KNURL_PAUSE:-60}";; *) break;; esac
  done
  return $rc
}

# A program a commit: its kernel tests with this probe laid over (a release from before the probe doesn't have it).
probe=$tree/crates/kernel/tests/knurl_sums.rs
[ -f "$probe" ] || red "no probe $probe"
key=$(sha1sum "$probe" | cut -c1-8)
at "mkdir -p ~/$on/bin ~/$on/runs && chmod 700 ~/$on ~/$on/runs && [ -s ~/keep/bool/corpora/kall/$(grep -v '^ *#' "$volumes" | awk '$1 != "known" && NF {print $1; exit}').txt ]" || red "$host doesn't answer, or has no corpus"
scp -q -o BatchMode=yes "$here/knurl-week.py" "$host:$on/knurl-week.py" || red "$host doesn't answer"
clear() { at "python3 ~/$on/knurl-week.py clear --root ~/$on $*"; }
built=
for commit in $release $main; do
  bin=$on/bin/$commit-$key
  at "test -x ~/$bin" && continue
  say "building ${commit:0:9}"; built=1
  stage=$(mktemp -d "$dir/stage.XXXXXX") || red "no folder for the source"
  git -C "$repo" archive "$commit" -- .config Cargo.toml Cargo.lock crates patches tools vendor rust-toolchain.toml | tar -x -C "$stage" || red "no source of ${commit:0:9}"
  cp "$probe" "$stage/crates/kernel/tests/" && (cd "$stage" && python3 tools/tiers/merge-tests.py . > /dev/null) || red "the probe doesn't go into ${commit:0:9}"
  # (New times on every file: the second commit's build keeps the first one's dependencies, not its crates.)
  clear src && tar -c -C "$stage" . | gzip -1 | ssh -o BatchMode=yes "$host" "mkdir -p ~/$on/src && tar -xzm -C ~/$on/src" || red "no copy on $host"
  find "$stage" -delete
  ticket "$dir/build-${commit:0:9}.log" "cd ~/$on/src && . ~/noshape-env.sh && export CARGO_TARGET_DIR=~/$on/target CARGO_BUILD_JOBS=5 && cargo test --release -p noshape-kernel --test all --no-run 2>&1 | tee ~/$on/build.log | tail -n 30 && [ \${PIPESTATUS[0]} = 0 ] && p=\$(grep -oE 'target/release/deps/all-[0-9a-f]+|/[^ ()]*/release/deps/all-[0-9a-f]+' ~/$on/build.log | tail -n 1) && [ -n \"\$p\" ] && cp \"\$p\" ~/$bin.part && mv ~/$bin.part ~/$bin" ||
    red "${commit:0:9} doesn't build (exit $?): $(grep -aE '^error' "$dir/build-${commit:0:9}.log" | head -n 1 | cut -c1-120)"
done
# (5 GB nobody needs for a week; of the programs, this run's two stay.)
[ -n "$built" ] && clear target src
clear --bin-but "$release-$key" "$main-$key"

lost=
for side in release main; do
  commit=${!side}; runs=$on/runs/$commit-$key
  say "the cases in $side ${commit:0:9}"
  # (Main is measured anew each week; the release's answers stay until the next one.)
  [ "$side" = main ] && clear "runs/$commit-$key"
  ticket "$dir/run-$side.log" "cd ~ && export LD_LIBRARY_PATH=/opt/occt/lib && flock $on/lock python3 $on/knurl-week.py run --bin ~/$on/bin/$commit-$key --corpus ~/keep/bool/corpora/kall --out ~/$runs" || lost="$lost $side (exit $?)"
  mkdir -p "$dir/$side" && at "tar -cz -C ~/$runs ." | tar -xz -C "$dir/$side" || lost="$lost $side (no results)"
done

python3 "$here/knurl-week.py" judge --volumes "$volumes" --release "$dir/release" --main "$dir/main" > "$dir/result.txt" 2>&1; rc=$?
tail -n 40 "$dir/result.txt" | tee -a "$log"
end="$(grep '^measured' "$dir/result.txt" | tail -n 1); release ${release:0:9}, main ${main:0:9}"
[ -z "$lost" ] || red "not through:$lost; $end"
[ $rc = 0 ] && grep -q '^VERDICT GREEN' "$dir/result.txt" || red "$(grep -c '^RED' "$dir/result.txt") faults, $end"
echo "GREEN $day: $end" > "$out/status"; say "GREEN"
