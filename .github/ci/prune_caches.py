"""Keep the GitHub Actions cache under its 10 GB quota (ci.yml prune-caches, on main).

Per ref, only the newest cache of each kind stays: a kind is the key without its trailing hashes (rust-cache's
`v0-rust-<key>-<job>-<os>-<arch>-<env>-<lock>`, `occt-<os>-<arch>-<tag>-<patches>`, `occt-ccache-…`,
`opennurbs-…`), so a new Cargo.lock or patch set replaces the old entry instead of sitting beside it until eviction.
Caches of release tags are deleted (no later run can read them), and any cache no run has used for two days (a kind
CI no longer makes, a branch's).

  python3 prune_caches.py [--dry-run]       (GH_TOKEN with actions: write, GITHUB_REPOSITORY)
  python3 prune_caches.py --before-save <test|release> [--dry-run]
      In a job about to save (ci-os.yml): deletes this OS's caches of that job which the new ones replace, so old and
      new never stand side by side. Over the quota GitHub evicts whatever was used longest ago, OpenCascade's builds
      too (12-27: 40 to 70 minutes each to make again). RUNNER_OS, GITHUB_REF; RUST_SAVES / CCACHE_SAVES = true where
      that cache is saved.
"""
import datetime
import json
import os
import re
import subprocess
import sys

repo = os.environ["GITHUB_REPOSITORY"]
dry = "--dry-run" in sys.argv


def api(*args):
    out = subprocess.run(["gh", "api", *args], capture_output=True, text=True, check=True).stdout
    return json.loads(out) if out.strip() else None


caches = []
page = 1
while True:
    r = api(f"repos/{repo}/actions/caches?per_page=100&page={page}")
    caches += r["actions_caches"]
    if len(r["actions_caches"]) < 100:
        break
    page += 1


def kind(key):
    return re.sub(r"(-[0-9a-f]{8,})+$", "", key)


def mb(n):
    return f"{n / 2**20:,.0f} MB"


def delete(c, why):
    print(f"delete {mb(c['size_in_bytes']):>9}  {why:12}  {c['ref']}  {c['key']}")
    if not dry:
        api("-X", "DELETE", f"repos/{repo}/actions/caches/{c['id']}")


if "--before-save" in sys.argv:
    job = sys.argv[sys.argv.index("--before-save") + 1]
    os_name = os.environ["RUNNER_OS"]
    platform = {"macOS": "Darwin", "Windows": "Windows_NT"}.get(os_name, os_name)
    made = []
    if os.environ.get("RUST_SAVES") == "true":
        made.append(rf"v0-rust-.*-{job}-{platform}-")
    if os.environ.get("CCACHE_SAVES") == "true":
        made.append(rf"cargo-ccache-{os_name}-.*-{job}-")
    for c in caches:
        if c["ref"] == os.environ["GITHUB_REF"] and any(re.match(m, c["key"]) for m in made):
            delete(c, "replaced now")
    sys.exit()

now = datetime.datetime.now(datetime.timezone.utc)
newest = {}
for c in caches:
    k = (c["ref"], kind(c["key"]))
    if k not in newest or c["created_at"] > newest[k]["created_at"]:
        newest[k] = c

drop = []
for c in caches:
    age = now - datetime.datetime.fromisoformat(c["last_accessed_at"].replace("Z", "+00:00"))
    if c["ref"].startswith("refs/tags/"):
        drop.append((c, "release tag"))
    elif newest[(c["ref"], kind(c["key"]))] is not c:
        drop.append((c, "replaced"))
    elif age > datetime.timedelta(days=2):
        drop.append((c, "unused"))

total = sum(c["size_in_bytes"] for c in caches)
freed = sum(c["size_in_bytes"] for c, _ in drop)
for c, why in drop:
    delete(c, why)
print(f"{len(caches)} caches, {mb(total)}; deleted {len(drop)}, {mb(freed)}; {mb(total - freed)} left")
