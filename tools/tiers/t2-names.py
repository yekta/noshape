#!/usr/bin/env python3
# Prints the names of the T2 tests (`#[ignore = "T2..."]`, docs/TESTS.md), one per line, as libtest names them:
# integration tests by their path inside the test file (top-level fns: just the name), unit tests in src by module path.
# Usage: t2-names.py [root] [part]     the names, of one part alone (t2-night.sh runs them part by part)
#        t2-names.py --parts           the parts
#        t2-names.py --packages <root> <part>   the packages a part tests
import os, re, sys
args = sys.argv[1:]
PARTS = ['kernel-shell', 'kernel', 'model', 'ops', 'rest', 'shell-corpus', 'knurls', 'parity']
# Tests of many minutes or GB, in parts of their own, one test at a time (t2.sh): beside the others the host's memory guard
# ended their program, and every test still running in it was left without a result (01-02).
HEAVY = {'kernel': {'shell::shell_corpus_time': 'shell-corpus'},
         'model': {'custom_features::knurl_feature_b94_on_a_cylinder': 'knurls', 'custom_features::knurl_feature_b94_tooth_and_helix_angles': 'knurls'},
         'ops': {'parity::parity_models': 'parity', 'parity::parity_assemblies': 'parity', 'parity::fs_closures_answer_as_the_tree_walker': 'parity',
                 'parity::parity_impeller_loft_regenerates_in_time': 'parity'}}
if args[:1] == ['--parts']: print('\n'.join(PARTS)); sys.exit()
packages = args[:1] == ['--packages']
if packages: args = args[1:]
root = args[0] if args else '.'
only = args[1] if len(args) > 1 else None
if only and only not in PARTS: sys.exit(f't2-names.py: no part {only} (one of {", ".join(PARTS)})')
def part_of(crate, name):
    if name in HEAVY.get(crate, {}): return HEAVY[crate][name]
    if crate == 'kernel': return 'kernel-shell' if name.startswith('shell::') else 'kernel'
    return crate if crate in PARTS else 'rest'
found = set()
attr = re.compile(r'#\[ignore\s*=\s*"T2')
fn = re.compile(r'^\s*(?:pub\s+)?(?:async\s+)?fn\s+([A-Za-z0-9_]+)')
mod = re.compile(r'^(\s*)(?:pub(?:\([a-z]+\))?\s+)?mod\s+([A-Za-z0-9_]+)\s*\{')
by_path = re.compile(r'#\[path = "([^"]+)"\]\s*(?:#\[[^\n]*\]\s*)*(?:pub(?:\([a-z]+\))?\s+)?mod\s+([A-Za-z0-9_]+)\s*;')
def own_path(rel):
    """The module path a file of src has by its place alone."""
    parts = rel.split(os.sep)[1:]
    parts[-1] = parts[-1][:-3]
    return parts[:-1] if parts[-1] in ('lib', 'main', 'mod') else parts
def declared(base):
    """Files of src that another one takes in as `#[path = "<file>"] mod <name>;`: {file: (that other one, name)}."""
    out = {}
    for dirpath, _, files in os.walk(os.path.join(base, 'src')):
        for f in files:
            if f.endswith('.rs'):
                p = os.path.join(dirpath, f)
                for m in by_path.finditer(open(p, encoding='utf8').read()):
                    out[os.path.relpath(os.path.join(dirpath, m.group(1)), base)] = (os.path.relpath(p, base), m.group(2))
    return out
def module(rel, taken):
    return module(taken[rel][0], taken) + [taken[rel][1]] if rel in taken else own_path(rel)
for crate in sorted(os.listdir(os.path.join(root, 'crates'))):
    base = os.path.join(root, 'crates', crate)
    taken = declared(base)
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
                prefix = module(rel, taken)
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
