#!/bin/bash
# T2 deep (docs/TESTS.md): the tests marked #[ignore = "T2..."]: oracles vs live, kernel robustness, big models,
# long round trips. Nightly on Linux, weekly on macOS/Windows, on demand. Never blocks main or a release:
# each failure becomes a ticket in docs/TICKETS.md for its owner.
# Usage: tools/tiers/t2.sh [--part <name>] [extra cargo args]   (the parts: t2-names.py --parts; the night runs them one by
# one, each as its own job: t2-night.sh)
set -o pipefail
part=
[ "$1" = --part ] && { part=${2:?a part}; shift 2; }
cd "$(dirname "$0")/../.."
export OCCT_ROOT=${OCCT_ROOT:-/root/occt}
# The app reads and writes its settings (toolbars, graphics, shortcuts, recent files) in NOSHAPE_CONFIG_DIR, else
# ~/.config/noshape: a fresh dir per run, so parallel runs (the watcher, two land checks on vibe3) never share them (10-29).
. tools/tiers/run-tmp.sh
[ -n "${NOSHAPE_CONFIG_DIR:-}" ] || { NOSHAPE_CONFIG_DIR=$(mktemp -d -t noshape-config-XXXXXX); export NOSHAPE_CONFIG_DIR; }
PY=$(command -v python3 || command -v python)
# macOS runs bash 3.2, which has no mapfile (its T2 run died on it and printed "no T2 tests").
list=$("$PY" tools/tiers/t2-names.py . $part | tr -d "\r") || { echo "t2-names.py failed"; exit 1; }
names=()
while IFS= read -r n; do [ -n "$n" ] && names+=("$n"); done <<< "$list"
[ ${#names[@]} -eq 0 ] && { echo "no T2 tests found"; exit 1; }
what=(--workspace)
if [ -n "$part" ]; then
  what=()
  for p in $("$PY" tools/tiers/t2-names.py --packages . "$part" | tr -d "\r"); do what+=(-p "$p"); done
fi
# (The parts of heavy tests: one at a time, each with the memory and the cores to itself.)
one=(); case $part in shell-corpus|knurls|parity) one=(--test-threads=1);; esac
cargo test "${what[@]}" --no-fail-fast "$@" -- ${one[@]+"${one[@]}"} --ignored --exact "${names[@]}"
