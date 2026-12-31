"""What an update leaves in the settings folder's `updates` (check_restart.py): downloads of earlier versions must go,
anything that isn't the updater's must stay.

  put(doc, exe)   before the restart: downloads as earlier versions left them, and files of a user's among them
  look(want)      after it: what is there now, and what is wrong with that
"""
import hashlib
import os
import shutil
import sys
import time

OLD = ("0.4.99", "0.4.118", "0.4.120")
TIDY_FROM = None  # the first release whose app removes old downloads; until it is set, what is left is only reported
KEEP = {}


def folder():
    home = os.path.expanduser("~")
    if os.environ.get("NOSHAPE_CONFIG_DIR"):
        base = os.environ["NOSHAPE_CONFIG_DIR"]
    elif sys.platform == "win32":  # the app runs as another account there (restart_windows.ps1)
        user = os.environ.get("NOSHAPE_CHECK_USER")
        base = os.path.join(os.path.dirname(home), user, "AppData", "Roaming", "noshape") if user else os.path.join(os.environ["APPDATA"], "noshape")
    elif sys.platform == "darwin":
        base = os.path.join(home, "Library", "Application Support", "noshape")
    else:
        base = os.path.join(os.environ.get("XDG_CONFIG_HOME") or os.path.join(home, ".config"), "noshape")
    return os.path.join(base, "updates")


def archives(v, exe):
    if sys.platform == "win32":
        return [f"noshape-{v}-windows-x86_64-setup.exe"]
    if sys.platform == "darwin":
        return [f"noshape-{v}-macos-arm64.app.zip"]
    return [f"noshape-{v}-linux-x86_64.deb"] if exe.startswith("/usr/bin/") else [f"noshape-{v}-linux-x86_64.tar.gz"]


def digest(path):
    return hashlib.sha256(open(path, "rb").read()).hexdigest()


def put(doc, exe):
    d = folder()
    if not os.path.isdir(os.path.dirname(d)):
        raise RuntimeError(f"the app's settings folder isn't at {os.path.dirname(d)}")
    os.makedirs(d, exist_ok=True)
    for v in OLD:
        for a in archives(v, exe):
            open(os.path.join(d, a), "wb").write(b"an old download " * 65536)
        inner = os.path.join(d, f"staged-{v}", "noshape.app" if sys.platform == "darwin" else "noshape", "files")
        os.makedirs(inner, exist_ok=True)
        open(os.path.join(inner, "program"), "wb").write(b"an old program " * 65536)
    os.makedirs(os.path.join(d, "my parts"), exist_ok=True)
    shutil.copy(doc, os.path.join(d, "bracket.noshape"))
    shutil.copy(doc, os.path.join(d, f"noshape-{OLD[1]} bracket.noshape"))
    shutil.copy(doc, os.path.join(d, "my parts", "clip.noshape"))
    open(os.path.join(d, "notes.txt"), "w").write("not the updater's\n")
    KEEP.clear()
    for k in ("bracket.noshape", f"noshape-{OLD[1]} bracket.noshape", os.path.join("my parts", "clip.noshape"), "notes.txt"):
        KEEP[k] = digest(os.path.join(d, k))
    return d


def size(path):
    if os.path.isfile(path):
        return os.path.getsize(path)
    return sum(os.path.getsize(os.path.join(r, f)) for r, _, fs in os.walk(path) for f in fs if not os.path.islink(os.path.join(r, f)))


def left_over():
    """The updater's downloads and unpacked programs, of any version."""
    d = folder()
    return sorted(n for n in os.listdir(d) if n not in KEEP and (n.startswith("staged-") or n.endswith((".zip", ".exe", ".gz", ".deb", ".part", ".tmp"))))


def look(want, seconds=90):
    """(what is in the folder, what is wrong): the app may take `seconds` to tidy up after it has started."""
    d, end = folder(), time.time() + seconds
    while left_over() and time.time() < end:
        time.sleep(2)
    lines = [f"{size(os.path.join(d, n)) / 1e6:9.1f} MB  {n}" for n in sorted(os.listdir(d))]
    wrong = [f"{n} is still there" for n in left_over()]
    for k, h in KEEP.items():
        p = os.path.join(d, k)
        if not os.path.exists(p):
            wrong.append(f"{k}, not the updater's, is gone")
        elif digest(p) != h:
            wrong.append(f"{k}, not the updater's, was changed")
    return lines, wrong


def required(want):
    return TIDY_FROM is not None and [int(x) for x in want.split(".")[:3]] >= [int(x) for x in TIDY_FROM.split(".")]
