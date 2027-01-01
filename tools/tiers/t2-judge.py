#!/usr/bin/env python3
# The verdict on one part of a T2 run: t2-judge.py <root> <part> <log> <exit code of the run>. A test counts as passed only if
# the log says so: one without a result is red by name, as is the part of a run that was ended midway or never began.
import os, re, subprocess, sys
root, part, log, rc = sys.argv[1:5]
here = os.path.dirname(os.path.abspath(__file__))
names = subprocess.run([sys.executable, os.path.join(here, 't2-names.py'), root, part], check=True, capture_output=True, text=True).stdout.split()
text = open(log, encoding='utf8', errors='replace').read() if os.path.exists(log) else ''
passed, failed = set(), set()
# (A test's own output can stand between its name and its result when one runs at a time.)
for name, result in re.findall(r'^test (\S+) \.\.\. (?:(?!\ntest )[\s\S])*?\b(ok|FAILED)$', text, re.M):
    (passed if result == 'ok' else failed).add(name)
failed &= set(names)
missing = [n for n in names if n not in passed and n not in failed]
passed = (passed & set(names)) - failed
green = bool(names) and not failed and not missing and rc == '0'
print(f'{"GREEN" if green else "RED"} {part}: {len(names)} tests, {len(passed)} passed, {len(failed)} failed, {len(missing)} without a result'
      + ('' if rc == '0' else f' (the run ended with {rc}' + {'124': ', out of time', '137': ', killed', '143': ', stopped'}.get(rc, '') + ')'))
for n in sorted(failed): print(f'  FAILED {n}')
running = set(re.findall(r'^test (\S+) has been running for over', text, re.M))
for n in missing: print(f'  NO RESULT {n}' + (' (had begun)' if n in running else ''))
sys.exit(0 if green else 1)
