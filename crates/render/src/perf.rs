//! Lightweight frame-time instrumentation, enabled with `NOSHAPE_PERF=1`.
//!
//! Stages record durations into named accumulators; every [`REPORT_EVERY`]
//! samples of a stage a summary line (mean / p50 / p95 / max in ms) is logged
//! with target `perf`. When disabled, [`enabled`] is a cached `false` and the
//! callers skip all timing work.

use parking_lot::Mutex;
use std::collections::BTreeMap;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

/// Samples per stage between summary lines.
pub const REPORT_EVERY: usize = 120;

/// Whether `NOSHAPE_PERF` is set (to anything but `0`).
pub fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("NOSHAPE_PERF").is_ok_and(|v| v != "0" && !v.is_empty()))
}

/// This thread's CPU time (ms; 0 where it can't be read): a busy thread from a starved one.
pub fn thread_cpu_ms() -> f64 {
    #[cfg(unix)]
    {
        let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
        // SAFETY: a valid timespec for the call to fill.
        if unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut t) } == 0 {
            return t.tv_sec as f64 * 1e3 + t.tv_nsec as f64 * 1e-6;
        }
    }
    0.0
}

/// Process start reference for "time since launch" logs.
pub fn process_start() -> Instant {
    static T0: OnceLock<Instant> = OnceLock::new();
    *T0.get_or_init(Instant::now)
}

/// Log a one-off milestone (startup) with the time since [`process_start`].
pub fn milestone(what: &str) {
    if enabled() {
        shown().lock().insert(what.to_string(), Instant::now());
        log::info!(target: "perf", "{what}: {:.1} ms since start", process_start().elapsed().as_secs_f64() * 1000.0);
    }
}

/// A step of one of a viewport's first frames (`frame <seq> <what>`): where a document open's frames wait.
pub fn frame_milestone(seq: u64, what: &str) {
    if (1..=6).contains(&seq) && enabled() {
        milestone(&format!("frame {seq} {what}"));
    }
}

/// The frame that draws a new hover highlight, and the one after a click in the graphics (UI timing's `drawn`).
pub const HOVER_DRAWN: &str = "hover: drawn";
pub const CLICK_DRAWN: &str = "select: click drawn";

fn shown() -> &'static Mutex<BTreeMap<String, Instant>> {
    static S: OnceLock<Mutex<BTreeMap<String, Instant>>> = OnceLock::new();
    S.get_or_init(Default::default)
}

/// When the milestone `what` was last logged (an armed one: when its frame showed).
pub fn last_shown(what: &str) -> Option<Instant> {
    shown().lock().get(what).copied()
}

fn armed() -> &'static Mutex<Vec<String>> {
    static A: OnceLock<Mutex<Vec<String>>> = OnceLock::new();
    A.get_or_init(Default::default)
}

/// A milestone for the first frame that draws what was just applied: the viewport takes it with the next frame it
/// submits ([`take_armed`]) and logs it when that frame is presented (document open → the model on screen).
pub fn arm_frame_milestone(what: impl Into<String>) {
    if enabled() {
        armed().lock().push(what.into());
    }
}

/// [`arm_frame_milestone`] the first time `what` happens in this process (the first hover lit after an open).
pub fn arm_frame_milestone_once(what: &'static str) {
    static DONE: OnceLock<Mutex<Vec<&'static str>>> = OnceLock::new();
    if !enabled() {
        return;
    }
    let mut done = DONE.get_or_init(Default::default).lock();
    if !done.contains(&what) {
        done.push(what);
        arm_frame_milestone(what);
    }
}

/// The milestones armed since the last frame was submitted.
pub fn take_armed() -> Vec<String> {
    std::mem::take(&mut *armed().lock())
}

#[derive(Default)]
struct Stage {
    samples: Vec<f32>,
}

fn stages() -> &'static Mutex<BTreeMap<&'static str, Stage>> {
    static S: OnceLock<Mutex<BTreeMap<&'static str, Stage>>> = OnceLock::new();
    S.get_or_init(Default::default)
}

/// Record one sample of `stage`.
pub fn record(stage: &'static str, d: Duration) {
    record_ms(stage, d.as_secs_f32() * 1000.0);
}

/// Record one sample of `stage` in milliseconds.
pub fn record_ms(stage: &'static str, ms: f32) {
    if !enabled() {
        return;
    }
    if period_due() {
        flush();
    }
    if let Some(v) = series().lock().get_mut(stage) {
        v.push(ms);
    }
    let mut s = stages().lock();
    let st = s.entry(stage).or_default();
    st.samples.push(ms);
    if st.samples.len() >= REPORT_EVERY {
        let line = summarize(stage, &mut st.samples);
        st.samples.clear();
        drop(s);
        log::info!(target: "perf", "{line}");
    }
}

fn series() -> &'static Mutex<BTreeMap<&'static str, Vec<f32>>> {
    static S: OnceLock<Mutex<BTreeMap<&'static str, Vec<f32>>>> = OnceLock::new();
    S.get_or_init(Default::default)
}

/// Keep every sample of `stage` from now on (also across the periodic
/// summaries) until [`series_take`]; e.g. for a benchmark's own statistics.
pub fn series_start(stage: &'static str) {
    series().lock().insert(stage, Vec::new());
}

/// The samples of `stage` since [`series_start`] (stops keeping them).
pub fn series_take(stage: &'static str) -> Vec<f32> {
    series().lock().remove(stage).unwrap_or_default()
}

/// `NOSHAPE_PERF_PERIOD=<seconds>`: also flush all stages periodically (for
/// interactive sessions where stages rarely reach [`REPORT_EVERY`] samples).
fn period_due() -> bool {
    static PERIOD: OnceLock<Option<Duration>> = OnceLock::new();
    static LAST: Mutex<Option<Instant>> = Mutex::new(None);
    let Some(p) = *PERIOD.get_or_init(|| std::env::var("NOSHAPE_PERF_PERIOD").ok().and_then(|v| v.parse::<f64>().ok()).map(Duration::from_secs_f64)) else { return false };
    let mut last = LAST.lock();
    let now = Instant::now();
    match *last {
        Some(t) if now - t < p => false,
        _ => {
            let due = last.is_some();
            *last = Some(now);
            due
        }
    }
}

/// Log and reset every stage that has samples (e.g. at the end of a benchmark).
pub fn flush() {
    if !enabled() {
        return;
    }
    let mut s = stages().lock();
    let lines: Vec<String> = s.iter_mut().filter(|(_, st)| !st.samples.is_empty()).map(|(k, st)| summarize(k, &mut st.samples)).collect();
    for st in s.values_mut() {
        st.samples.clear();
    }
    drop(s);
    for l in lines {
        log::info!(target: "perf", "{l}");
    }
}

/// Drop the collected per-frame samples (`r.`, `w.`, `g.`, `v.`, `gpui.`
/// stages) without logging them; rare events (scene builds, regens) are kept.
pub fn reset() {
    for (k, st) in stages().lock().iter_mut() {
        if ["r.", "w.", "g.", "v.", "gpui."].iter().any(|p| k.starts_with(p)) {
            st.samples.clear();
        }
    }
}

/// Unit of a stage's samples: `*_mb` stages count megabytes, `*_count`
/// stages plain numbers, everything else milliseconds.
fn unit_of(stage: &str) -> &'static str {
    if stage.ends_with("_mb") {
        "MB"
    } else if stage.ends_with("_count") || stage.ends_with("instances") {
        ""
    } else {
        "ms"
    }
}

fn summarize(stage: &str, v: &mut [f32]) -> String {
    let s = Stats::of(v);
    format!("{stage:<22} n={:<4} mean {:7.2}  p50 {:7.2}  p95 {:7.2}  max {:7.2} {}", s.n, s.mean, s.p50, s.p95, s.max, unit_of(stage))
}

/// Mean and percentiles of a set of samples.
#[derive(Clone, Copy, Debug, Default)]
pub struct Stats {
    pub n: usize,
    pub mean: f32,
    pub p50: f32,
    pub p95: f32,
    pub p99: f32,
    pub max: f32,
}

impl Stats {
    /// Statistics of `v` (sorted in place); all zero when `v` is empty.
    pub fn of(v: &mut [f32]) -> Self {
        let n = v.len();
        if n == 0 {
            return Self::default();
        }
        v.sort_by(|a, b| a.total_cmp(b));
        let q = |p: f32| v[((n as f32 - 1.0) * p).round() as usize];
        Self { n, mean: v.iter().sum::<f32>() / n as f32, p50: q(0.5), p95: q(0.95), p99: q(0.99), max: v[n - 1] }
    }
}

/// CPU time consumed by the calling thread so far (`None` where the platform
/// has no per-thread clock). Unlike wall time it does not grow while the
/// thread waits or is preempted, so it measures the work itself on a busy
/// machine.
pub fn thread_cpu_time() -> Option<Duration> {
    #[cfg(unix)]
    {
        let mut ts = libc::timespec { tv_sec: 0, tv_nsec: 0 };
        // SAFETY: `ts` is a valid, writable timespec.
        let r = unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut ts) };
        (r == 0).then(|| Duration::new(ts.tv_sec as u64, ts.tv_nsec as u32))
    }
    #[cfg(not(unix))]
    {
        None
    }
}

/// The process's page faults so far: (reclaims, faults that read a page in), where the OS counts them.
pub fn page_faults() -> Option<(u64, u64)> {
    #[cfg(unix)]
    {
        // SAFETY: an all-zero rusage is valid; getrusage writes it.
        let mut ru: libc::rusage = unsafe { std::mem::zeroed() };
        // SAFETY: `ru` is a valid, writable rusage.
        let r = unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut ru) };
        (r == 0).then_some((ru.ru_minflt as u64, ru.ru_majflt as u64))
    }
    #[cfg(not(unix))]
    {
        None
    }
}

/// Scoped timer: records on drop (no-op when disabled).
pub struct Scope {
    stage: &'static str,
    start: Option<Instant>,
}

impl Drop for Scope {
    fn drop(&mut self) {
        if let Some(t) = self.start {
            record(self.stage, t.elapsed());
        }
    }
}

/// Time the rest of the enclosing scope as `stage`.
pub fn scope(stage: &'static str) -> Scope {
    Scope { stage, start: enabled().then(Instant::now) }
}
