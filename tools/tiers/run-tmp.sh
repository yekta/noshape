# Sourced by the test scripts: everything the run writes to the temp folder goes to one folder, removed when the run
# ends (the tests' own scratch folders stayed behind, 35,000 of them on vibe2 by 12-27). A script run by another one
# uses that one's. NOSHAPE_KEEP_TMP=1 keeps the folder.
if [ -z "${NOSHAPE_RUN_TMP:-}" ] && NOSHAPE_RUN_TMP=$(mktemp -d -t noshape-run-XXXXXX); then
  export NOSHAPE_RUN_TMP TMPDIR=$NOSHAPE_RUN_TMP
  [ -n "${NOSHAPE_KEEP_TMP:-}" ] || trap 'rm -rf "$NOSHAPE_RUN_TMP"' EXIT
fi
