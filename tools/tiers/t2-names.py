#!/usr/bin/env python3
# Prints the names of the T2 tests (`#[ignore = "T2..."]`, docs/TESTS.md), one per line, as libtest names them:
# integration tests by their path inside the test file (top-level fns: just the name), unit tests in src by module path.
# Usage: t2-names.py [root] [part]     the names, of one part alone (t2-night.sh runs them part by part)
#        t2-names.py --parts           the parts
#        t2-names.py --packages <root> <part>   the packages a part tests
import os, re, sys
args = sys.argv[1:]
PARTS = ['kernel-shell', 'kernel', 'model', 'ops', 'rest']
if args[:1] == ['--parts']: print('\n'.join(PARTS)); sys.exit()
packages = args[:1] == ['--packages']
if packages: args = args[1:]
root = args[0] if args else '.'
only = args[1] if len(args) > 1 else None
if only and only not in PARTS: sys.exit(f't2-names.py: no part {only} (one of {", ".join(PARTS)})')
def part_of(crate, name):
    if crate == 'kernel': return 'kernel-shell' if name.startswith('shell::') else 'kernel'
    return crate if crate in PARTS else 'rest'
found = set()
attr = re.compile(r'#\[ignore\s*=\s*"T2')
fn = re.compile(r'^\s*(?:pub\s+)?(?:async\s+)?fn\s+([A-Za-z0-9_]+)')
mod = re.compile(r'^(\s*)(?:pub(?:\([a-z]+\))?\s+)?mod\s+([A-Za-z0-9_]+)\s*\{')
for crate in sorted(os.listdir(os.path.join(root, 'crates'))):
    base = os.path.join(root, 'crates', crate)
    for dirpath, _, files in os.walk(base):
        for f in files:
            if not f.endswith('.rs'): continue
            p = os.path.join(dirpath, f); rel = os.path.relpath(p, base)
            lines = open(p, encoding='utf8').read().splitlines()
            if not any(attr.search(l) for l in lines): continue
            # Module path: for src files, from the file path; inline `mod x {` blocks tracked by indentation.
            if rel.startswith('tests' + os.sep):
                # In tests/all.rs (merge-tests.py) a file is the module `mod <stem>;` or `#[path = "<stem>.rs"] mod <name>;`.
                stem = os.path.basename(p)[:-3]; allrs = os.path.join(base, 'tests', 'all.rs'); prefix = []
                if os.path.exists(allrs):
                    a = open(allrs, encoding='utf8').read()
                    m = re.search(r'#\[path = "' + stem + r'\.rs"\]\s*mod ([A-Za-z0-9_]+);', a) or re.search(r'^mod (' + stem + r');', a, re.M)
                    if m: prefix = [m.group(1)]
            else:
                parts = rel.split(os.sep)[1:]
                parts[-1] = parts[-1][:-3]
                if parts[-1] in ('lib', 'main', 'mod'): parts = parts[:-1]
                prefix = parts
            stack = []; pending = False
            for l in lines:
                m = mod.match(l)
                if m: stack = [s for s in stack if s[0] < len(m.group(1))] + [(len(m.group(1)), m.group(2))]; continue
                if attr.search(l): pending = True; continue
                if pending:
                    m = fn.match(l)
                    if m:
                        ind = len(l) - len(l.lstrip())
                        mods = [n for i, n in stack if i < ind]
                        name = '::'.join(prefix + mods + [m.group(1)]); pending = False
                        if only and part_of(crate, name) != only: continue
                        if packages: found.add(crate)
                        else: print(name)
for crate in sorted(found):
    print(re.search(r'^name\s*=\s*"([^"]+)"', open(os.path.join(root, 'crates', crate, 'Cargo.toml'), encoding='utf8').read(), re.M).group(1))
