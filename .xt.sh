#!/bin/bash
# .xt.sh "<cases>" "<grow values>" [-n]: build (unless -n), run each case per X_SLAB_GROW value (none = "-").
export CARGO_BUILD_JOBS=6 X_NM=1
S=~/tmp/bool/xt; mkdir -p $S; chmod 700 ~/tmp/bool; C=~/agents/bool-corpora/shellcorpus/cases
if [ "$3" != -n ]; then cargo test --release -p noshape-kernel --test all --no-run > $S/build.log 2>&1
  grep -E "^(error|warning)" -A8 $S/build.log | grep -v deprecat | grep -v "noshape-kernel@" | head -30
  bin=$(grep -oE "Executable tests/all.rs \(/[^)]*" $S/build.log | sed "s/.*(//"); [ -x "$bin" ] || { echo NO BINARY; exit 1; }; cp -f $bin $S/kbin; fi
for c in $1; do for g in $2; do d=$S/d-$c; mkdir -p $d; ln -sf $C/$c.brep $d/$c.brep; ln -sf $C/$c.txt $d/$c.txt
  if [ $g = - ]; then unset X_SLAB_GROW; else export X_SLAB_GROW=$g; fi; export X_SLAB_LIST=1
  SHELL_CORPUS=$d NOSHAPE_SHELL_DEBUG=1 timeout 300 $S/kbin shell::shell_corpus_probe --exact --ignored --nocapture > $S/$c-$g.log 2>&1
  echo "grow $g: $(grep -E '^case' $S/$c-$g.log) | $(grep -E 'slabs: (tools|fuse|common|unify) |union volume|result area' $S/$c-$g.log | tr '\n' ' ')"
  rm -f $d/$c.brep $d/$c.txt; rmdir $d; done; done
# (tools dump + one-by-one fuse of the first case, when X_ONE is given as $4: "ocft" = NOSHAPE_BOOL_RUST=0)
if [ -n "$4" ]; then c=${1%% *}; d=$S/d-$c; mkdir -p $d; ln -sf $C/$c.brep $d/$c.brep; ln -sf $C/$c.txt $d/$c.txt
  X_SLAB_LIST=1 X_TOOLS_OUT=$S/tools-$c.brep SHELL_CORPUS=$d timeout 300 $S/kbin shell::shell_corpus_probe --exact --ignored --nocapture > /dev/null 2>&1
  rm -f $d/$c.brep $d/$c.txt; rmdir $d
  [ "$4" = occt ] && export NOSHAPE_BOOL_RUST=0
  X_TOOLS=$S/tools-$c.brep timeout 600 $S/kbin shell::x_fuse_one_by_one --exact --ignored --nocapture 2>&1 | grep -E "^X|panicked"; fi
