#!/bin/bash
# small-worktree.sh: a worktree without the ui-parity recordings no test reads (12-30: 0.3 GB instead of 2.4 GB). The tests
# still pass in it: the recordings a test names are found in the sources, so a new test's are there too.
#   tools/tiers/small-worktree.sh <new dir> <branch> [base, origin/main]   # makes it; an existing branch is checked out
#   tools/tiers/small-worktree.sh --here [name…]   # makes the worktree you are in small, or takes in what its tests name now;
#                                                  # and these recordings (hm1228-sk-slots--t1, or 'hm1228-sk-slot*') too
#   git sparse-checkout disable                    # every recording back
set -euo pipefail
usage() { sed -n '4,7p' "$0" | cut -c3- >&2; exit 2; }

patterns() { # <ref> [name…]
  local ref=$1 name dir; shift
  printf '%s\n' '/*' '!/tests/ui-parity/*' '/tests/ui-parity/live/' '!/tests/ui-parity/live/*' '/tests/ui-parity/starts.json' '/tests/ui-parity/files/'
  comm -12 \
    <(git grep -hoE '"[A-Za-z0-9_./-]+"' "$ref" -- 'crates/*.rs' | tr -d '"' | sed -E 's|.*/||; s|\.json$||' | LC_ALL=C sort -u) \
    <(git ls-tree -r --name-only "$ref" -- tests/ui-parity | grep '\.json$' | sed -E 's|.*/||; s|\.json$||' | LC_ALL=C sort -u) \
    | cat - <(printf '%s\n' "$@") | while read -r name; do
      [ -n "$name" ] || continue
      for dir in '' live/; do echo "/tests/ui-parity/$dir$name.json"; done
    done
}

case "${1:-}" in
  --here)
    shift; cd "$(git rev-parse --show-toplevel)"
    list=$(patterns HEAD "$@")
    git sparse-checkout set --no-cone --stdin <<< "$list"
    dir=$PWD;;
  ''|-*) usage;;
  *)
    [ $# -ge 2 ] && [ $# -le 3 ] || usage
    dir=$1; branch=$2; base=${3:-origin/main}
    if git show-ref -q --verify "refs/heads/$branch"; then
      git worktree add -q --no-checkout "$dir" "$branch"
    else
      git worktree add -q --no-checkout --no-track -b "$branch" "$dir" "$base"
    fi
    cd "$dir"
    list=$(patterns HEAD)
    git sparse-checkout set --no-cone --stdin <<< "$list"
    git checkout -q;;
esac
echo "$dir: $(grep -c 'json$' <<< "$list") recordings named, $(du -sh "$dir" | cut -f1)"
