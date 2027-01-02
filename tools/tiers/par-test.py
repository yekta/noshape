#!/usr/bin/env python3
"""`cargo test`, its test binaries run side by side (docs/TESTS.md "Running"): cargo runs them one after another, so a
run took their sum (12-11: 48 min on CI Linux, part-studio-ui's 35 of it). Builds with `cargo test --no-run`, runs up
to NOSHAPE_TEST_JOBS binaries at once (default 4, up to 8 on Linux with 10 cores or more), the biggest first, each in its crate's folder as cargo does, prints
each one's output as it ends, then the doc tests; exits 1 when anything failed. A binary of more than 300 tests runs
as NOSHAPE_TEST_SHARDS processes (default 4, or twice the binaries at once where those are more), each a share of its tests: the UI crates' GPU tests take a lock that is
one per process (Vulkan crashed with devices made on several threads of one process), so one process drew one test at
a time (part-studio-ui: 28 min of it). A run stopped from outside (SIGTERM or SIGKILL: the host's memory guard) runs
once more after the others, alone; stopped again, it failed. On Linux the next one starts only with 4 GB of memory
available, unless none of ours runs (12-28: two landing checks at once took all of vibe2's 31 GB); NOSHAPE_TEST_ROOM_GB
sets another limit.
NOSHAPE_TEST_PART=k/n runs only the k-th of n shares (CI's parallel test jobs).
Usage: par-test.py [cargo test args, e.g. --workspace --locked] [-- args for every test binary]"""
import json, os, signal, subprocess, sys, threading, time

args = sys.argv[1:]
cut = args.index('--') if '--' in args else len(args)
cargo_args, bin_args = args[:cut], args[cut + 1:]
# --no-fail-fast is how every binary runs here anyway.
cargo_args = [a for a in cargo_args if a != '--no-fail-fast']

build = subprocess.Popen(['cargo', 'test', '--no-run', '--message-format=json-render-diagnostics', *cargo_args], stdout=subprocess.PIPE, text=True)
bins = []
for line in build.stdout:
    try:
        m = json.loads(line)
    except ValueError:
        continue
    if m.get('reason') == 'compiler-artifact' and m.get('profile', {}).get('test') and m.get('executable'):
        # Cargo's rerun hint for a failure (land-checks.sh blames the failing targets from it).
        pkg, kind, target = m['package_id'].rsplit('#', 1)[-1].split('@')[0], m['target']['kind'][0], m['target']['name']
        pkg = pkg if not pkg[:1].isdigit() else os.path.basename(os.path.dirname(m['manifest_path']))
        rerun = f'-p {pkg} ' + ('--lib' if kind == 'lib' else f'--{kind} {target}')
        bins.append((m['executable'], os.path.dirname(m['manifest_path']), f'{target} ({kind})', rerun))
if build.wait() != 0:
    sys.exit('par-test: the build failed')

# A software renderer (Linux) draws one shard's frames on one or two cores: more shards at once where there are cores
# for them, smaller ones so they end together. A real GPU is shared by all of them: four.
cores = os.cpu_count() or 4
many = min(8, cores // 2) if sys.platform == 'linux' else 4
jobs = max(1, int(os.environ.get('NOSHAPE_TEST_JOBS', max(4, many))))
shards = max(1, int(os.environ.get('NOSHAPE_TEST_SHARDS', 2 * jobs if jobs > 4 else 4)))
if jobs > 4:
    os.environ.setdefault('LP_NUM_THREADS', str(max(1, cores // jobs)))

def tests(exe, cwd):
    out = subprocess.run([exe, '--list', '--format', 'terse'], cwd=cwd, stdout=subprocess.PIPE, text=True).stdout
    return [l[:-len(': test')] for l in out.splitlines() if l.endswith(': test')]

runs = []
for exe, cwd, name, rerun in bins:
    names = tests(exe, cwd) if shards > 1 and not bin_args else []
    if len(names) <= 300:
        runs.append((exe, cwd, name, rerun, [], os.path.getsize(exe)))
        continue
    # Dealt in turn, so a module's tests spread over the shards; more shards when a share's names would pass 16 KB
    # (Windows' command line holds 32 KB).
    n = max(shards, -(-sum(len(x) + 1 for x in names) // 16000))
    for i in range(n):
        runs.append((exe, cwd, f'{name} {i + 1}/{n}', rerun, ['--exact', *names[i::n]], os.path.getsize(exe) * 2))
# The biggest binaries hold the most tests (the UI crates' take the longest): start them first.
runs.sort(key=lambda r: -r[5])
# NOSHAPE_TEST_PART=k/n: this machine runs the k-th of n shares of the runs (CI splits them over runners), dealt
# biggest first to the lightest share.
part, parts = map(int, os.environ.get('NOSHAPE_TEST_PART', '1/1').split('/'))
loads, shares = [0] * parts, [[] for _ in range(parts)]
for r in runs:
    i = loads.index(min(loads))
    loads[i] += r[5]
    shares[i].append(r)
runs = shares[part - 1]
lock, failed, todo, again = threading.Lock(), [], list(runs), []
STOPPED = {-getattr(signal, n) for n in ('SIGTERM', 'SIGKILL') if hasattr(signal, n)} if os.name == 'posix' else set()
start = time.time()

def run(exe, cwd, name, rerun, filters, retry):
    t = time.time()
    r = subprocess.run([exe, *bin_args, *filters], cwd=cwd, env={**os.environ, 'CARGO_MANIFEST_DIR': cwd}, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, errors='replace')
    with lock:
        print(f'     Running {name} [{time.time() - t:.0f} s]\n{r.stdout}', flush=True)
        if r.returncode in STOPPED and not retry:
            print(f'par-test: {name} was stopped from outside ({signal.Signals(-r.returncode).name}); once more after the others, alone', flush=True)
            again.append((exe, cwd, name, rerun, filters))
        elif r.returncode != 0:
            how = f'exit {r.returncode}' if r.returncode > 0 else f'signal: {-r.returncode}, ' + next((g.name for g in signal.Signals if g == -r.returncode), '?')
            failed.append(f'{name}: process didn\'t exit successfully ({how}); error: test failed, to rerun pass `{rerun}`')

def available_gb():
    try:
        with open('/proc/meminfo') as f:
            return next(int(l.split()[1]) for l in f if l.startswith('MemAvailable:')) / 1048576
    except (OSError, StopIteration):
        return float('inf')

running, starting = 0, threading.Lock()
ROOM = float(os.environ.get('NOSHAPE_TEST_ROOM_GB', 4))

def wait_for_memory():
    waited = time.time()
    while running and available_gb() < ROOM:
        time.sleep(2)
    if time.time() - waited > 60:
        print(f'par-test: waited {time.time() - waited:.0f} s for memory', flush=True)

def worker():
    global running
    while True:
        with starting:
            wait_for_memory()
            with lock:
                if not todo:
                    return
                exe, cwd, name, rerun, filters, _ = todo.pop(0)
                running += 1
            # Short of memory, the one just started takes its share before the next one looks.
            if available_gb() < 12:
                time.sleep(3)
        run(exe, cwd, name, rerun, filters, retry=False)
        with lock:
            running -= 1

threads = [threading.Thread(target=worker) for _ in range(min(jobs, len(runs)))]
for th in threads:
    th.start()
for th in threads:
    th.join()
for r in again:
    run(*r, retry=True)
print(f'par-test: {len(bins)} test binaries ({len(runs)} runs, part {part}/{parts}) in {time.time() - start:.0f} s, {jobs} at a time', flush=True)

# Doc tests (cargo runs them after the binaries), in the first part. A selection of packages with no library has none.
if part == 1:
    doc = subprocess.run(['cargo', 'test', '--doc', *cargo_args, '--', *bin_args], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, errors='replace')
    print(doc.stdout, flush=True)
    if doc.returncode != 0 and 'no library targets found' not in doc.stdout:
        failed.append('doc tests')

if failed:
    print('par-test: FAILED\n  ' + '\n  '.join(failed))
    sys.exit(1)
