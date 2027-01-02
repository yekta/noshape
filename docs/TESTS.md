# Test tiers

From 2026-10-26 (docs/PLAN.md 2.1). Every test is in exactly one tier. Scripts are in `tools/tiers/`.

| Tier | Command | Runs | Blocks |
|---|---|---|---|
| **T0 smoke** | `tools/tiers/t0.sh` | before every push (every agent), every main commit (watcher) | the push |
| **T1 core** | `tools/tiers/t1.sh` (= `cargo test --workspace`, binaries side by side, app included) | every main commit (watcher); CI on `last-green` and on release branches, Linux + macOS + Windows | main, releases |
| **T2 deep** | `tools/tiers/t2.sh` | nightly on Linux (watcher), weekly on macOS/Windows (`ci.yml` schedule), on demand | **nothing**: each failure becomes a ticket (docs/TICKETS.md) |

All scripts take extra cargo args (`--locked`, `-p <crate>`, `--release`). Set `CARGO_TARGET_DIR` to your own dir.

## Landing: `tools/tiers/land.sh` (lead, 10-27; queued 11-01)

The only way to put work on main. `land.sh` rebases on origin/main, runs clippy on the crates the change edits
through rb.sh in your warm vibe5 dir (seconds to a minute; a clippy error refuses the queue and shows the error;
`--no-precheck` skips it in an emergency), queues HEAD on the land server vibe5 and returns at once with `QUEUED <sha>`: **keep working, don't wait for it.** The land daemon there (`tools/tiers/land-daemon.sh`)
takes whatever is queued whenever one of its three slots frees, in arrival order (no batch waits to fill): one place
per worktree (its newest queued change carries its older ones: one check, one result for all), 4 worktrees, 8 above
12 queued changes, 12 above 24. It stacks them on the batches still being checked (a merge train: it lands right
after them, as checked; if one of them doesn't land, its check is stopped and it is rebuilt on the new base) and
checks the stack once: `cargo check` over the workspace (type errors and warnings
anywhere fail), clippy on the crates the changes edit, the full tests of those crates and of the crates that use them
directly, T0 when the app, ops or cli is affected, ops' menu coverage when a UI crate changed. Green: the stack goes to
main. Red: when the error names the change at fault for certain (a compile, clippy or warning location in a file
only one change edited, or in a crate only one change edited or uses; a failing test's crate, the same way), that
change is reported at once and the others are checked again without it; otherwise (two candidates, T0, menu coverage,
a panic without a crate) the batch is split in halves that are checked next (in parallel slots), down to the change
at fault, which is reported; the others land. When a change fails, the queued changes of its worktree that contain
it (queued before it failed) fail with it unchecked ("superseded"); what you queue after the failure is the fix. A change that doesn't apply on main or on the changes queued before it is reported as a
rebase conflict. Deeper dependents' tests run in the watcher after the push. Docs-only changes push at once, no build.
- `tools/tiers/land.sh --status`: your queued, checking, landed and failed changes, with the failing output. The lead
  also tells you when one fails (`LAND FAILED <worktree> <sha> <reason>`). Each land.sh run also prints the results
  since your last one.
- **A failed land is your next task.** Work you stacked on it in your worktree stays there: fix forward with a new
  commit and run land.sh again (it queues everything not yet on main). A rebase conflict: rebase on origin/main by hand
  (once the change it conflicts with has landed), then land.sh.
- land.sh refuses a change with a commit that adds a scratch file (`*.tmp.*`) or a new file at the repo's root. Take the
  file out of that commit (a delete on top leaves it in the history); if it is meant, name it:
  `LAND_NEW_FILES="<path> <path>" tools/tiers/land.sh`.
- `tools/tiers/land.sh --wait`: the old blocking land (this change's checks alone, then the push), for the lead and
  scripts; land.sh falls back to it when vibe5 is unreachable.
- Pushes go through `tools/tiers/land-relay.sh` on this machine (vibe5 has no GitHub credentials), which also syncs
  the results to `/tmp/lead/land-results/<worktree>.log`; land.sh starts the relay (from `/root/lead-scratch`, log
  `land-relay.log` there) and the daemon when they aren't running. On vibe5: `~/land/results.tsv` (every change), `~/land/history.tsv` (every check: queue wait, slot wait,
  phase times, batch size), `~/land/daemon.log`.
- Measured 11-01 on vibe5 (busy with agents' lands): workspace clippy after a model-core edit 98 s / 53 s, against
  `cargo check --workspace` + clippy on model-core 53 s / 28 s. A queued brep change's check: cargo check 30–190 s,
  clippy 1–5 s, test build 7–37 s, tests 33–74 s. T0 had run on every land (`grep -w` took `noshape-brep` for
  `noshape`): 233–313 s saved on lands that don't touch the app, ops or cli or a crate they use directly.

Main red from a pushed change means land.sh wasn't used. A flaky test (passes alone, fails in parallel, or fails now
and then) goes to T2 at once with a ticket for its owner.

## Building and testing on the build hosts: `tools/tiers/rb.sh` (lead, 11-01)

Run builds and tests on a build host, not on this machine (agents' builds kept it at 2–3× its cores and agents spent ~80 % of
their day waiting on compiles). `tools/tiers/rb.sh <command>` syncs your worktree as it is (uncommitted changes too)
to your build server (tools/tiers/rb-hosts), runs the command there in your worktree's own warm target dir and streams the output; its exit code is the
command's. `--get <bin>` copies a built binary back into `$CARGO_TARGET_DIR/debug/` to run the app here (GUI checks).
Measured: noshape-model's test build cold 188 s, unchanged 7 s, after a one-line model-core change 11 s.
```
tools/tiers/rb.sh cargo test -p noshape-brep --lib
tools/tiers/rb.sh --get noshape cargo build -p noshape   # then run $CARGO_TARGET_DIR/debug/noshape here
```
After a change of branch in a worktree its copy on a Mac can keep an old build of a crate, a vendored one too ("no method `tooltip_shown`" in
gpui): start the remote command with `find crates vendor -name "*.rs" -exec touch -c {} +` (psui 12-26).
`tools/tiers/small-worktree.sh <dir> <branch>` makes a worktree of 0.3 GB instead of 2.4: without the ui-parity recordings that no test
reads (`--here 'hm1228-sk-slot*'` in it brings more back, for replays).
Heavy jobs (replay corpora, long probes, sweeps) run there too, through `~/bin/slot`: vibe2 has 16 cores and 30 GB of
memory, vibex6, vibex7 and vibex8 8 cores and 29 GB each. vibe2 also runs the land queue, vibex6 main's watcher.

## CI on GitHub (`ci.yml`, cliapp 11-01)

`ci.yml` runs one chain per OS (`ci-os.yml`): **OCCT** (the install of this exact patch set restored in under a
minute; else built through ccache whose cache falls back to the previous patch set's, so a patch change rebuilds in
1-3 minutes, not 22-43), then **Test** (T1 or T2, clippy on Linux) and **Release build** (a compile check without LTO;
release.yml builds the shipped binary) side by side. The big caches (rust-cache, OCCT's ccache) are saved from main
only and `prune-caches` keeps one of each kind, so the 10 GB cache quota holds; a job deletes the caches it replaces
just before it saves its own (`prune_caches.py --before-save`), as old and new side by side went over the quota and
GitHub then dropped OpenCascade's (12-27). Branches and tags restore main's. To
measure warm runs on a branch: `gh workflow run ci.yml --ref <branch> -f save_caches=true` (delete the branch's
caches afterwards: `gh cache list --ref refs/heads/<branch>`).

What a warm run compiles (11-02, measured with `cargo --timings`): only noshape's own crates. Three caches make that
so, and each is worth knowing about when a build gets slow again:
- **Dependencies** (rust-cache, keyed on Cargo.lock, the toolchain and the CC/CXX environment).
- **The vendored crates** (vendor/: gpui, wgpu-hal…). They are path dependencies, which rust-cache deletes from
  target/ like the workspace's own, so every run rebuilt them (18 CPU-min on Windows, the chain the UI crates wait
  for). `.github/ci/vendored_builds.py` moves their outputs beside target/ before rust-cache saves and back before
  the build; their files get a fixed date after checkout (cargo decides freshness of path crates by file dates) and
  the cache key includes `hashFiles('vendor/**')`, so a vendor change rebuilds them.
- **The kernel's C++** (crates/kernel/cpp, 3-7 min): CC/CXX go through ccache (`setup-ccache`), keyed by content
  and by the compiler's content (not its date: runner images of the same compiler differ in dates, which made OCCT's
  cache miss every object on a newer Windows image).

Warm run times (job, 11-02): Linux test 9-14 min, release 12; macOS test 16-19, release 17-19; Windows test 20
(compile 15, tests 3.4), release 22-24. Before these three caches: Windows test 30.5, Linux 16.6, macOS 19.9.

Splitting the tests into parallel jobs doesn't pay here: the test steps are 85-90 % compiling and 10-15 % running
(Windows: 15 min building, 3.4 min running), so sharing built binaries across jobs saves at most the run; and
splitting the compile makes each job rebuild most engine libraries (engine 24 CPU-min of libraries, 29 of test
builds; UI 11 in all), for ~4 min at best on Windows, with a second rust cache per OS.

release.yml (the shipped binaries) takes 40-50 min, all of it macOS's / Windows' `cargo build --release` with thin
LTO and one codegen unit: the app's binary alone is 12-19 min of LTO at the end of the crate chain, on 2.7 of 4
cores on average. Its jobs already run per OS side by side and bundling, installers and checks take about a minute.
Neither a parallel layout nor the kernel's ccache (tried: 47.6 -> 46.9 min) changes that; only a warm cache of the
shipped profile's dependencies would, which needs main to build that profile (a nightly release dry run on main
saving it, ~3 GB of cache).

**Every release's install and update check** (lead, 12-25): release.yml installs the new version on macOS, Windows and
Linux and updates the last release to it inside the app, with a part and a drawing the last release made: every feature
has the same status afterwards, part and drawing are drawn the same (.github/release/update_document.py; a screenshot of
each is in the run's artifacts). Once it is published, qa also runs qa-os.yml with
`update_from=<two versions back>`: that version is installed from its own release and updates itself to the newest one
on all three systems.

**Two short checks every candidate's app gets first** (lead, 12-25; qa runs them, about a minute each):
- a section line placed on a model edge, its end dragged, undone: the drawing stops computing its views within 2 s of
  each (v0.4.114 never stopped: DRAWING-SECTION-EDGE-LOOP);
- the toolbar filmed at 60 frames a second while the pointer rests on, moves between and leaves its buttons: the first
  tooltip after 400 ms, the next and the end in the very frame of the hover, nothing half drawn, none for an item the
  pointer left before or only swept over (v0.4.114 fails all of it).

**Two more checks of every candidate's app** (lead, 12-26; qa's scripts `triadcheck.sh` and `tipab.sh`):
- a triad's arrow pressed and dragged 40 times 0-49 ms after it lights: all 40 must move the part along the arrow. 40
  more presses 0-49 ms after the pointer arrives, before it need be lit: no fewer right than v0.4.115's 21 of 40;
- where the host is too busy for the tooltip times above, the candidate and the last good app are filmed in turns, 6
  films each: only a difference between the two counts.

## T0 smoke

- Builds the app (`-p noshape`) and the CLI.
- `crates/ops/tests/smoke.rs`: the demo document, the demo with its drawing, and live's 30-feature part
  (tests/perf/live-30-features.noshape) open and regenerate with every feature Ok; the 30-feature part's volume matches
  live's 60779.484 mm³.
- 20 core agent-API flows of `crates/ops/tests/e2e.rs` (the `E2E` list in t0.sh): sketch → extrude → fillet → pattern →
  export, mates, configurations, sketch tools, drawing views, analysis, STEP round trip, Feature Studio, menus, undo/redo.

## T1 core

Every test that isn't `#[ignore]`d. A T1 test must be:
- **deterministic and platform-independent:** geometry compared within live's tolerance band (`[min, max]` from live's
  mass properties), never against OCCT's or Parasolid's last digits;
- **isolated:** no dependence on thread or test order; files only through `scratch()`-style unique names; the GPU only
  under `gpu_lock()`; a test that needs a device makes it through `noshape_render::gpu_or_skip`: without one it skips, and with
  `NOSHAPE_REQUIRE_GPU=1` (set on Linux by T1, the land check and CI, where lavapipe is the least there is) it fails;
- **fast:** a test over ~5 s on this machine belongs in T2 unless it guards a P0/P1 path nothing faster covers;
- **free of known-difference lists** (KNOWN in the oracles): progress must never turn T1 red;
- **free of silent waits:** a loop waiting for a state ends in a failure where it waited, never by quietly giving up
  (`while … && waiting(t)` in the UI crates' tests: 300 s, or NOSHAPE_TEST_HUNG_SECS to find such waits). On 12-11
  eight UI tests each waited the whole 300 s for what never came (a status an unchanged edit doesn't show, a dialog
  Esc only half closes) and passed, holding the GPU lock: 40 of CI's minutes.

T1 runs through `tools/tiers/par-test.py` (t1.sh, land-checks.sh, CI on Windows): it builds as `cargo test --no-run`
does, then runs NOSHAPE_TEST_JOBS test binaries side by side (default 4, the biggest first) and a binary of more than
300 tests as NOSHAPE_TEST_SHARDS processes (default 4), each a share of its tests by exact name, since GPU tests take
a per-process lock (`gpu_lock()`) and one process drew them one at a time. A failure ends with cargo's own rerun hint
(``to rerun pass `-p <crate> --lib` ``), which the land daemon blames from. 12-11, part-studio-ui + assembly-ui on the
Mac mini: 2155 s run one after another, 438 s with par-test.

## Budgets (core, 11-06)

A time budget is a hang guard, never a choice of geometry: the same document must regenerate to the same result on a
fast and a slow machine, idle or loaded. So:
- **A budget that runs out fails the feature.** The kernel's time budgets (blends', Draft's, Shell's 30 s, a call
  budget) run inside the feature's `with_budget_scope` (regen): once one runs out, every later kernel step of that
  feature stops and every budgeted op fails at once, on all its threads, so no fallback can quietly succeed past it;
  a feature that still comes out whole after one is an error ("Error regenerating."). Off Linux a budget is a deadline
  OCCT polls; a loop that polls nothing hangs there alone (DRAFT-POOL-HANG-MACOS): release.yml's "Budgeted documents"
  opens tests/budget/*.noshape on every platform under a limit.
- **A step that may be cut short to try another route is bounded by work, not time:** `ScopedWork` (C++) /
  `with_work` / `with_section_work` (Rust) count OCCT's break-hook and progress checks on the thread, its pairs serial,
  so the cut falls at the same step everywhere (Sweep's self-intersection check, a Boolean's offset tools, fillets'
  and Draft's tries). Calibrate the limit with NOSHAPE_WORK_TRACE=1 against the cases where the step works.
- Not a geometry choice, so still by time: FeatureScript's 60 s limit and Replace face's 90 s (they fail visibly).
- The memory budget (an operation's growth of the process, then it fails) is 8 GB on every machine, 25x the
  gate corpora's largest (0.3 GB; NOSHAPE_WORK_TRACE=1 prints each past 128 MB), so it only stops runaways. A
  machine under 11 GB stops at 3/4 of its memory, where the operation would otherwise run it out.

## UI keystroke tests

Keyboard and focus behaviour (what qa's OTF-FIRST-KEY-style tickets are about) is tested on GPUI's test platform,
T1, no GPU, no display: the real view in a test window, its `Gpu` a no-op stand-in (`Gpu::headless()`: the render
worker on wgpu's no-op backend), keys through GPUI's dispatch. Example: part-studio-ui
`part_studio/sketch_ui_tests.rs` (Line, click, click, `5 0 Enter` → a 50 mm dimension).
- The crate dev-depends on `noshape-ui-test-support` (turns on GPUI's `test-support` and wgpu's `noop`) and on
  `gpui = { package = "gpui-pre", version = "=0.3.9" }` (for `#[gpui::test]`). part-studio-ui and assembly-ui do so
  far (assembly-ui: `assembly_ui_tests.rs`, a document made through the agent API in a temp dir, then the real
  AssemblyView, `assembly_hooks::register_for_tests()`); others opt in the same way. Never put those features on a normal dependency: `.config/hakari.toml` doesn't traverse
  noshape-ui-test-support, so `cargo hakari generate --diff` stays empty, and
  `cargo tree -p noshape -e features -e normal | grep -c test-support` must print 0.
- Write the test inside the module whose private state it reads (`#[cfg(test)] #[path = "…_ui_tests.rs"] mod
  ui_tests;`), with `#[gpui::test] fn …(cx: &mut TestAppContext)`, and import gpui_kit names one by one (a glob brings
  GPUI's `test` macro in, and `#[gpui::test]`'s own `#[test]` then recurses). Set up: `cx.update(gpui_kit::init)`,
  `cx.bind_keys(actions::default_key_bindings())` (the app's keys without the user's customizations),
  `part_studio_hooks::register_for_tests()` (inert app hooks), a document from `Session::create` in
  `noshape_ui_test_support::test_dir(name)` (never a bare temp dir: it is removed at the test's end and the binary's exit), the
  view inside a wrapper with `key_context("Workspace")` (the default bindings' context, e.g. Esc → Cancel) via
  `gpui_kit::open_window`, the view built with `Gpu::headless().unwrap()`, then `window.activate_window()`: focus
  events (an input's select-on-focus) only run in an active window, and without it a test passes where the app
  fails. `sketch_ui_tests.rs`'s `sketch_with` does all of it.
- Drive it as the user does, and draw a frame between steps (`window.draw(cx).clear(cx)`, then
  `cx.run_until_parked()`: a newly focused input registers its text handler when painted). Keys:
  `window.dispatch_keystroke(Keystroke::parse("5"), cx)` with `key_char` set for a character key; clicks in the 3D view
  as the viewport's tool events (`ViewportEvent::ToolDown` / `ToolUp` at viewport pixels through the view's
  `on_viewport_event`), since the viewport's own hit testing needs real frames.
- Assert on the model (the sketch's constraints, the document), not on pixels. Each test well under a second.

## UI benches

The studios' views at scale (T2, `#[ignore = "T2: bench, …"]`), one per case: the documents page (2,000 documents,
50 folders), the version graph (500 versions, 20 workspaces), a Variable Studio (500 variables), the Feature Studio on
a 10,000-line file and a drawing of 20 views. Each opens the real view in a test window through
`noshape_ui_test_support::bench::run`, whose text is shaped as the app's (Linux: cosmic-text with the app's Roboto;
GPUI's default test platform shapes nothing), and times each step on the UI thread: the handler (a key, a click, a
scroll) and the frame after it (`Window::draw`). Work a step hands to a background task isn't in its time; the step
must show that it is busy, and the bench prints how long the background work took. A step's median must fit a frame
(16 ms) as the release build runs it (debug builds only print their times): `cargo test --profile ui-bench -p <crate> --lib bench:: -- --ignored --nocapture`
(lines `BENCH <case> | <step>`; the dev profile builds the UI crates unoptimised, with debug assertions, several
times slower);
`NOSHAPE_BENCH_REPEAT=<k>` repeats every step k times, for a profiler (`perf record -g`) to see the steps rather than
the document being made.

## T2 deep

Marked `#[ignore = "T2: <reason>"]`; `tools/tiers/t2-names.py` lists them and `t2.sh` runs exactly those (other
`#[ignore]`d tests are generators, benches and perf.yml's timed tests, which keep their own reasons and don't run
in T2). To move a test: `tools/tiers/mark-t2.py <file> "<reason>" <test names>` (no names = the whole file), or
delete the line to bring it back to T1. Record the move below.

Nightly it runs in parts (`t2-names.py --parts`: kernel-shell, kernel, model, ops, rest = every other crate; shell-corpus, knurls, parity = the heavy tests, one at a time):
`tools/tiers/t2-night.sh <folder for the logs> [part...]`, each part with its own slot ticket and at most 90 minutes.
`<folder>/status` says for each part GREEN or RED with the names that failed or have no result (`t2-judge.py`); a part
that was ended midway, ran out of time or never began is red. One part by hand: `tools/tiers/t2.sh --part ops`.

## Measurements

Every gate script says "not measured" when a check couldn't run (timed out, no output, no documents), and that never counts as a GO (lead, 12-22).

**Shapes: `tools/parity/shapes.py`** (qa, 12-22). A feature can stay Ok while its body changes or vanishes, so a land that touches how
fillets, chamfers or Booleans build compares every body after every feature, main (or the last release) against the change:
`shapes.py walk <noshape-cli> <doc> <dir>/<doc>.json` for each document in both builds, then `shapes.py diff <tag A> <dir A> <tag B> <dir B>`.
The LOST lines come first: solids with more than 10 % of their volume gone. Explain every line. In tabs whose bodies take over 3 s to
measure, only every 10th feature is measured; `NOSKIP=1` measures them all (the ten slow documents, into `<dir>-full`, which diff then takes).
`shapes.py test` checks the check itself: it plants a shrunk body, a lost body and a missing walk, and must report all three.

**Names: every face and edge keeps its id from the last release** (lead and qa, 01-02; part of every release verdict, like the comparison of the saved
documents). A document can have the same geometry and every feature Ok and still lose its mates, because an entity got another id (0.4.129 was held for it:
FILLET-FACES-RENAMED-MATES-LOST). Over all saved documents and their changed sizes: list the faces and edges whose id is gone although one is in the same place,
then put a mate, and where the part has a drawing a dimension, on each in the last release and open it in the candidate. None may be lost.

**Directions: two readings, run both** (core and skasm, 01-02). `query_entities`, and so dirs.py, gives an edge's ends and direction as its face uses it; a mate connector takes
the direction of the edge's own curve (`edge_way`). When curve and use flip together, dirs.py sees nothing and the mated part turns by 180 degrees with its mate Ok: only real
connectors show it (skasm's rz.py and rzcmp.py: place and Z of every connector offered on every edge; qa's turn.py: three small documents that must say "ok").

**Where a mated part stands and which way it faces, and what hangs on an import** (qa and look, 01-02; DECISIONS AN-UPDATE-KEEPS-WHAT-HANGS-ON-A-BODY). Names don't show a straight edge
that runs the other way: it turns the mated part by 180° and the mate says Ok. Three scripts compare the last release's documents with a change's program:
`/root/qa-scratch/asm/dirs.py` (directions of edges, axes of circles, in every saved document), `/root/qa-scratch/asm/turn.py` (small parts mated to them), and
`/root/keep/look/imports-keep/run.sh <name> <last release's CLI> <the change's CLI>` (203 public STEP, Parasolid and IGES files imported by the last release, each with small parts
Fastened to its edges and faces, dimensions and a later Fillet, then opened and updated with the same file; vibe2's slot, 2 minutes). The last one runs before every change to import,
fillets or the Boolean lands. A lost or swapped name, direction, place or dimension is a HOLD.

**Patches: `tools/parity/patches.py`** (core, 12-23). Every change to a surface builder (Boundary surface, Fill, Loft and what
they call; DECISIONS 56d09ae12a) compares each patch's own area in the last release and in the change with live's, over the parity models saved now AND their older saves (they hold other edges):
`patches.py <CLI A> <CLI B> <parity models> <docs new> <docs old>`, 47 s on ymini for 88 documents. No row may be WORSE, CHANGED or NOT
MEASURED without its reason in the commit. Where live's surface itself is recorded, the largest gap to it is compared as well.

**Speed, feature by feature: `tools/parity/feature_times.py`** (core, 12-23). For every cut, and before a land that touches fillets, Booleans or
volumes: `feature_times.py <last release's CLI> <the change's CLI> <docs dir> [<k>/<n>]`, both release builds, on one machine (a Mac: 2 parts
side by side, about 2 minutes for 189 documents). It lists each feature that is over 20 % and 0.1 s slower after three more runs in turns
(SLOW), each whose status changed (STATUS) and what couldn't be measured. A feature that fails counts too: failing slower is slower. Compare
with the released CLI, not with an earlier build of main. `feature_times.py test` checks the check itself.
**A land that touches fillets also runs, on vibe2 only, `~/bin/slot ~/keep/qa/fillet-private.sh <the change's CLI>`** (qa, 12-27; 1 to 3 minutes): the dock and
AppleWatchDock (private: they never leave vibe2) and a plain grooved column, against the last release in turns, with the same limits. It ends in PASS, FAIL or
NOT MEASURED; only PASS counts. v0.4.119 was held because nothing among the 253 public documents has their shape (FILLET-TRIM-SLOW).

**What a fillet's ball can't reach: `tools/parity/fillet_reach.py`** (core, 12-30; lead: with every change to fillets). A round can leave thin fins on a body that is
closed and valid and whose volume matches its mesh, so neither check sees them. This one asks of every new point of the skin whether a ball of the
fillet's radius, clear of the old body, could have stood there; such a point is SUSPECT. So is a stretch of a picked edge that is still sharp in the new body (bool,
12-31: a pocket's corners rounded only half way up, which every ball can reach). Where a round may stop, the pick's line in `picks.txt` names the
end: `… alone stops (x, y, z)`.
- `fillet_reach.py picks <the change's CLI> <docs dir> <mm> <picks.txt> [lanes]`: the picks whose body the gate's replay lists as changed, at 1 and 3 mm (a few seconds each).
- `fillet_reach.py compare <last release's CLI> <the change's CLI> <docs dir> <mm> [lanes]` finds them itself, on every face and edge of each document's last Part Studio
  (minutes a document, so for a handful of them).
- `fillet_reach.py ribs <CLI>`: three made-up ribs, two of them the thin ones that had fins behind them; the other two run it first (15 s). Each one's
  volume is checked too. The thin ones still have the notch of FILLET-FOOT-ROUND-BEHIND-A-THIN-RIB and pass with exactly its volume; any other
  volume, the right one too, fails until the mark in `RIBS` is taken out.
- `python3 tools/parity/test_fillet_reach.py` (30 s) checks the check itself: it finds a planted fin and a cut that is too deep, and leaves two right rounds alone; the same for
  picked edges left sharp.

No SUSPECT without its reason in the commit; a fault the last release has too gets a ticket. On a shared machine: `systemd-run --scope -p MemoryMax=4G -p MemorySwapMax=0 …`.

**Where parts stand, and changed values** (qa, 12-30; lead: in every release's check). Status and volume alone miss a part that stands in the wrong place.
Each saved public document, last release against the candidate and, where live's last state is known, against live: every part's box to 0.01 mm and its centre
(`docslocal.py`, `poslive.py`). Then every document with its values changed at once: its own variables and configurations in four sets (`valcheck.py`), and every
driving dimension of every sketch in four sets (`valwide.py`). Every difference is played again before it is reported, since a few documents answer differently from
run to run (`valrep.py`); a part in the wrong place where live is known gets a ticket. The scripts are in qa's `bin` folder. A document that runs into the time
limit is NOT MEASURED, not the same.

**2026-10-26, this machine (16 cores, idle), after a full build, every test binary run back to back:**
- Before the split: 98 binaries, 616 s of test time. Dominated by single tests: standard-content recipes vs live
  (144 s, 90 s, 34 s, 29 s, 28 s…), std_oracle (69 s), custom_features' std sheet metal (45 s), parting-line draft
  (44 s), NIST/Inventor assembly imports (41 s each), Parasolid import (36 s), planar mesh stress (33 s).
- After the split (T1, `cargo test --workspace`, 108 binaries, all green on d7926161): **118 s of test time**, the
  longest binary 10 s. T0's tests: 3 s.
- Building is the real cost: a cold `cargo test --workspace --no-run` takes 24 min here. Incremental compilation stays
  off, so after an edit in `model` expect several minutes of rebuild. The T0 and T1 budgets count test time on a
  warm build.

## What moved to T2 (2026-10-26) and why

| Test(s) | Reason |
|---|---|
| model/tests: `kernel_robustness`, `std_oracle`, `oracle_p1`, `oracle_asm`, `p2_oracle` (whole files) | oracles vs live: exact values and known-difference lists; red on progress. std_oracle `hole_scope_follows_depth_as_live` was red at the halt. |
| model/tests: `sheetmetal_frames`, `sheetmetal_std` (whole files) | sheet metal / frames (P3), long std regenerations |
| model/tests: `pattern_fins`, `pattern_perf`, `pattern_second`, `bracket_perf`, `open_undo_fins`, `native_assembly` (whole files; `big_plate`, `perf`, `drag_speed` were already all ignored) | big models / perf; NIST and Inventor imports 40 s each |
| ops/tests: `many_parts` (`assembly_perf`, `big_plate_perf`, `regen_profile` were already all ignored) | 900 parts, 19 s |
| kernel/tests: `export` (whole file), `planar_mesh` | export round trips compare last digits across platforms (`rhino_breps_are_valid` red on Windows 10-26); Parasolid import 36 s; planar mesh stress 33 s |
| kernel/tests/draft_curve `level_parting_line_matches_occt` | exact match vs OCCT; red on all platforms 10-26 |
| model/tests/features_c `parting_line_draft_on_curves_as_live` | 44 s |
| model/tests/custom_features `std_sheet_metal_matches_onshape` | 45 s |
| model/src/assembly/tests.rs: 18 standard-content recipe tests (`*_match_live`, `*_regenerates_on_every_head`, `standard_content_parts_regenerate_with_mate_connectors`, …) | standard content long tail (P3) vs live; 7–144 s each |
| model/tests/features_c `face_blend_on_curved_faces_as_live` (core, 10-26) | 30 s of face blends (cylinder, cone, chamfer gap: all match live) |
| model/tests/features_c `face_blend_on_an_elliptic_boss_as_live` (core, 10-26/27) | 5 s of face blends (rolling ball, conic, asymmetric on the elliptic boss: as live since 10-27) |
| model/tests/features_c `face_blend_curvature_on_an_elliptic_boss_as_live` (core, 10-27) | open difference from live: the curvature section fails (OCCT's fuse with the lofted tool comes back empty) |
| kernel/tests/crash_inputs `replay_one` (core, 10-27) | a tool: replays and times one NOSHAPE_DUMP_OPS capture named by NOSHAPE_REPLAY |
| kernel/tests/bool_replay `bool_corpus_replay` (core, 10-27) | the Boolean corpus outside the repo (vibe2 ~/agents/bool-corpora/bool-corpus, 972 cases, ~4 min dev); its 26 small cases run in T1 (`bool_corpus_small_cases`) |

- **Back to T1 (skasm 10-27, lead's SKETCH-SOLVED-WITH-RESIDUAL):** sketch `fuzz::random_sketch_edits_never_panic` at
  seeds 1–3 × 60 steps (1.6 s dev build); the wider default (1–5 × 80) stays T2 as
  `random_sketch_edits_never_panic_wide`.

## The weekly knurl run
The corpus `kall` (15 knurl cuts) takes OCCT 35-50 GB a cut, so no gate replays it. `tools/bool/knurl-week.sh` measures it
on Sundays with noshape's own Boolean alone, the last release and main, in slot tickets of 40 minutes on vibe2
(unit `bool-knurl-week` on the lead's machine). Green needs every case of `tools/bool/knurl-volumes.txt` in both, each body
valid and closed, A - B and A's common with B adding up to A, every tool's two parts to the tool, and the cut's volume the
proven one in that file. A fault with a ticket stands there as `known`. `knurl-week.sh --status` prints the last result and
is red when no run ended green in 8 days.

## Timing on the perf server (vibex6, 10-30)
This machine's load makes local timings meaningless. Time a perf test at your commit with
`tools/tiers/perf.sh [-n RUNS] <cargo test args>` (e.g. `tools/tiers/perf.sh -p noshape-model --test all --
custom_features::knurl_feature_b94_on_a_cylinder --ignored --nocapture --test-threads=1`): the commit goes to a temporary
`perf/` branch, vibex6 builds release and runs it RUNS times (3 by default) with the machine to itself (land checks wait),
and prints each run's wall time, the test's timing lines, best and median. Quote those numbers in handoffs and commits.
vibex6 also times the standard set (knurl, big plate, pattern_second, the timed pattern checks) on every new last-green,
every 6 h; a > 15 % slower median is flagged to the lead. perf.yml on GitHub stays the cross-platform reference.
