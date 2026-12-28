// noshape-kernel C++ bridge to OpenCascade (OCCT 8).
//
// Every function exposed to Rust is declared here and implemented in one of the
// cpp/*.cpp files. All bridge functions are declared as returning `Result` on
// the Rust side, so cxx wraps each call in `rust::behavior::trycatch` (see
// below), which converts any C++ exception (Standard_Failure, std::exception,
// or anything else) into a Rust `Err` carrying the message.
#pragma once

#include "rust/cxx.h"

#include <Bnd_Box.hxx>
#include <GProp_GProps.hxx>
#include <Standard_Failure.hxx>
#include <TopAbs_ShapeEnum.hxx>
#include <TopTools_ShapeMapHasher.hxx>
#include <NCollection_IndexedMap.hxx>
#include <NCollection_IndexedDataMap.hxx>
#include <NCollection_DataMap.hxx>
#include <NCollection_List.hxx>
#include <TopoDS_Shape.hxx>

class BRepClass3d_SolidClassifier;    // geom.cpp classify_point
namespace noshape {
class RayClassifier; // internal.hpp, classify_point
struct UnifyScope;   // internal.hpp, the unify
struct LineHits;     // geom.cpp line_crossings
}

#include <chrono>
#include <typeinfo>
#include <array>
#include <map>
#include <atomic>
#include <cstdint>
#include <cstdio>
#include <exception>
#include <functional>
#include <memory>
#include <mutex>
#include <shared_mutex>
#include <stdexcept>
#include <string>
#include <vector>

// ---------------------------------------------------------------------------
// Exception -> Rust error conversion (overrides cxx's default which only
// catches std::exception). OCCT 8's Standard_Failure derives from
// std::exception, but we handle it first to include the exception type name.
// ---------------------------------------------------------------------------
#ifndef _WIN32
  #include <csetjmp>
  #include <csignal>
  #include <ctime>
// The crash guards' jumps never restore a signal mask: on_crash blocks nothing (SA_NODEFER, empty sa_mask), so a jump
// leaves the thread's mask as it was (and saving it is a syscall on every kernel call). Restoring one on macOS is
// sigprocmask, which sets every thread's mask there: a jump on a thread made from a GCD worker (most signals blocked)
// blocked SIGTERM in the whole app (APP-SIGTERM-IGNORED-MAC); std::terminate's abort() did the same, so a guarded
// terminate jumps without it (common.cpp).
namespace noshape {
// Crash guard (qa DRAFT-SEGV-DOC / DOC-POISON): a SIGSEGV, SIGBUS, SIGFPE,
// SIGILL or SIGABRT (std::terminate: OCCT 8 throws from noexcept code, e.g.
// gp_Dir of a zero vector) raised on a thread while it runs a bridge call
// jumps back to that
// call, which fails with an error, so one bad feature fails instead of
// killing the process (and the document stays openable). Signals anywhere
// else go to the handler that was there before (Rust's). OCCT's own
// OSD::SetSignal isn't used: it also takes SIGINT and friends.
extern thread_local sigjmp_buf* crash_guard;
extern thread_local int         crash_signal;
void                            install_crash_guard();
} // namespace noshape
#endif
#if defined(_WIN32) && defined(_MSC_VER)
namespace noshape {
// Windows crash guard (cpp/seh.cpp, WIN-CRASH-GUARD): runs fn(ctx) under
// __try / __except; 0, or the code of the structured exception (an access
// violation, a division by zero, std::terminate...) that ended it.
unsigned long seh_call(void (*fn)(void*), void* ctx) noexcept;
// The budgets' thread clock (cpp/seh.cpp, apart from OCCT's headers): this thread's handle (0: none), closed after;
// a thread's CPU seconds.
uintptr_t win_this_thread();
void      win_close_thread(uintptr_t t);
bool      win_thread_cpu_seconds(uintptr_t t, double& out);
template <class F>
unsigned long seh_run(F& f) noexcept
{
  return seh_call([](void* c) { (*static_cast<F*>(c))(); }, &f);
}
} // namespace noshape
#endif

namespace noshape {
// The calling thread's regeneration cancel flag (set_thread_cancel), or null.
const std::atomic<bool>* thread_cancel_flag();
// Throws "cancelled" (fail_op) once the thread's regeneration is cancelled or the memory budget is spent.
void fail_if_cancelled();
// While alive, noshape's Boolean on this thread stops (its stop hook) once the process has grown past the memory
// budget since it started, as OCCT's builds do; `over()` then says so.
class RustMemoryWatch
{
public:
  RustMemoryWatch();
  ~RustMemoryWatch();
  RustMemoryWatch(const RustMemoryWatch&)            = delete;
  RustMemoryWatch& operator=(const RustMemoryWatch&) = delete;
  static bool   over();
  static size_t budget_mb();

private:
  size_t myPrevious;
};
// OCCT patch 0004 (every platform): this thread's override of the pairs' mode (-1 none, 0 serial); returns the one
// before.
extern "C" int noshape_bop_set_pairs_parallel_here(int on);
// Budget of a blend (qa FILLET-HANG: OCCT's blend approximation never
// returned): `f` runs with a CPU-time timer on this thread (Linux) that
// ticks every 100 ms; once `cpu_seconds` are used or the regeneration is
// cancelled, the tick jumps back here. 0 done, 1 over budget, 2 cancelled.
// Elsewhere `f` just runs.
#ifdef __linux__
extern thread_local sigjmp_buf*             budget_jmp;
extern thread_local double                  budget_limit;
extern thread_local int                     budget_reason;
extern thread_local const std::atomic<bool>* budget_cancel;
// When the timer first saw the cancel flag set (thread CPU seconds; -1: not
// yet): the jump waits a grace for the cooperative stop as for the deadline.
extern thread_local double                  budget_cancel_seen;
extern thread_local int                     budget_hold;
// How many OCCT pool jobs with workers this thread was running where the budget's jump lands: none is jumped out of
// (patch 0005 counts them).
extern thread_local int                     budget_depth;
extern "C" int                              noshape_osd_pool_depth();
// The running budget's timer (run_budgeted's), for the crash guard to stop
// when it recovers past that budget's frame.
extern thread_local void*                   budget_timer_live;
// The budget as a crash guard found it; restored when the guard recovers
// from a fault past run_budgeted's frame (qa CLI-SUPPRESS-SEGV: its jump
// buffer and timer outlived it, and the next tick or budgeted op jumped into
// the dead frame), with the thread's pairs mode run_budgeted set.
void budget_timer_stop(void* timer);
struct BudgetSnapshot
{
  sigjmp_buf* jmp   = budget_jmp;
  void*       timer = budget_timer_live;
  int         hold  = budget_hold; // a BudgetHold jumped past stays counted
  int         depth = budget_depth;
  int         pairs = pairs_here();
  static int  pairs_here()
  {
    const int was = noshape_bop_set_pairs_parallel_here(-1);
    noshape_bop_set_pairs_parallel_here(was);
    return was;
  }
  void restore() const
  {
    budget_hold  = hold;
    budget_depth = depth;
    noshape_bop_set_pairs_parallel_here(pairs);
    if (budget_timer_live != timer && budget_timer_live != nullptr)
      budget_timer_stop(budget_timer_live);
    budget_timer_live = timer;
    budget_jmp        = jmp;
  }
};
bool                                        budget_timer_start(void*& timer);
void                                        budget_timer_stop(void* timer);
double                                      thread_cpu_seconds();
clockid_t                                   this_thread_cpu_clock();
// The process's resident bytes; malloc_trim when they grew > 512 MB since
// `start` (glibc keeps what a big op freed: a fuzz session's 95 MB of live
// heap held 1.1 GB): after budgeted ops as after Booleans (boolean.cpp).
size_t process_resident_bytes();
void   trim_if_grown(size_t start);
#endif
// CPU seconds a blend, draft or shell may take (30; NOSHAPE_BLEND_BUDGET).
double blend_budget_seconds();
// While one lives on a budgeted thread the budget doesn't jump (it does at
// the next tick after): around work shared with OCCT's thread pool, whose
// workers would go on using the abandoned stack frames. Linux only (the
// budget's timer); a no-op elsewhere.
struct BudgetHold
{
#ifdef __linux__
  BudgetHold() { ++budget_hold; std::atomic_signal_fence(std::memory_order_seq_cst); }
  ~BudgetHold() { std::atomic_signal_fence(std::memory_order_seq_cst); --budget_hold; }
#else
  BudgetHold() {}
#endif
  BudgetHold(const BudgetHold&)            = delete;
  BudgetHold& operator=(const BudgetHold&) = delete;
};
// A section holding a kernel lock (a cache's mutex, a std::call_once body):
// no budget jump inside it, and a fault inside it ends the process rather
// than being recovered, since a jump would leave the lock held and its next
// user, often this thread, would wait forever (qa GUARD-SEGV-MALLOC-DEADLOCK:
// the v0.4.13 CLI blocked on a mutex it owned itself).
extern thread_local int locked_sections;
// Pthread mutexes (and pthread_once calls) this thread holds (common.cpp,
// Linux): no budget jump and no guard recovery while any is held.
extern thread_local int mutex_holds;
struct LockedSection
{
  BudgetHold hold;
  LockedSection() { ++locked_sections; }
  ~LockedSection() { --locked_sections; }
  LockedSection(const LockedSection&)            = delete;
  LockedSection& operator=(const LockedSection&) = delete;
};
// A budget's deadline, which OCCT's builds see through their progress
// indicator (boolean.cpp CancelIndicator: Booleans, sections) or patch 0007's
// hook (blends, Draft) and stop at by throwing, so their memory is freed;
// `hit` once one did. Off Linux on the steady clock; on Linux on the budgeted
// thread's CPU clock (`clock`), the budget's own measure, ahead of its timer's
// jump. Captured by the indicator when it is made (its UserBreak may run on a
// pool thread, which reads the owner's clock).
// macOS's and Windows' (MSVC's: seh.cpp) budgets on a thread's CPU time, as Linux's.
#if !defined(__linux__) && (defined(__APPLE__) || (defined(_WIN32) && defined(_MSC_VER)))
#define NOSHAPE_THREAD_CLOCK 1
#endif
struct Deadline
{
  double            at = 0;
  std::atomic<bool> hit{false};
  // The process's memory where the budget began, how far it may grow from there, and when to look at it next: past
  // it the operation ends as at `at` (over_time_limited_memory).
  size_t              memory_start = 0;
  size_t              memory_limit = 0;
  std::atomic<double> memory_next{0};
#ifdef __linux__
  clockid_t clock = CLOCK_MONOTONIC;
#elif defined(NOSHAPE_THREAD_CLOCK)
  // The budgeted thread whose CPU time `at` is on (none: wall time): a mach thread port, a thread handle.
  uintptr_t thread = 0;
#endif
};
#ifdef NOSHAPE_THREAD_CLOCK
// `d` on this thread's CPU time (its `at` still to be set from deadline_now); release_thread_clock after.
void use_thread_clock(Deadline& d);
void release_thread_clock(Deadline& d);
#endif
extern thread_local Deadline* t_deadline;
// `d`'s memory watched from now on, or from where an enclosing budget began.
void watch_memory(Deadline& d, const Deadline* outer);
bool over_time_limited_memory(Deadline& d, double now);
// Another limit in bytes for this thread's next budgets (0: the usual one), for a test.
extern thread_local size_t t_memory_limit;
// The feature being regenerated's record that a time budget ran out in it (kernel::with_budget_scope). Once set,
// every later stop check of the feature says stop and budgeted ops fail at once: the feature fails as without a
// fallback, never another route quietly succeeding past a budget (docs/TESTS.md "Budgets").
extern thread_local std::atomic<bool>* t_spent;
inline bool budget_spent()
{
  std::atomic<bool>* const s = t_spent;
  return s != nullptr && s->load(std::memory_order_relaxed);
}
inline void mark_spent()
{
  if (std::atomic<bool>* const s = t_spent)
    s->store(true, std::memory_order_relaxed);
}
// A bound by work, not time: the break hook's and the progress indicator's checks on this thread and on the pool's
// threads in the loops it starts (noshape_pool_capture), as many on any machine, at any load. Past `limit` they say stop.
struct WorkBudget
{
  uint64_t              limit = 0;
  std::atomic<uint64_t> used{0};
  std::atomic<bool>     hit{false};
  // A worker's share of its caller's bound (fuse_tree's pairs): the steps of all of them, and a stop once one failed.
  std::atomic<uint64_t>*   shared = nullptr;
  const std::atomic<bool>* stop   = nullptr;
  // OCCT's exact searches where a curve meets a surface (patch 0054), each as long as about 100 steps: their own
  // bound, 0 for none.
  uint64_t              exact_limit = 0;
  std::atomic<uint64_t> exact{0};
};
extern thread_local WorkBudget* t_work;
// One step of work: whether the thread's work budget is spent.
inline bool work_step()
{
  WorkBudget* const w = t_work;
  if (w == nullptr)
    return false;
  if (w->shared != nullptr)
  {
    if (w->shared->fetch_add(1, std::memory_order_relaxed) >= w->limit || w->stop->load(std::memory_order_relaxed))
      w->hit = true;
    return w->hit;
  }
  if (w->used.fetch_add(1, std::memory_order_relaxed) >= w->limit)
    w->hit = true;
  return w->hit;
}
// As much work as `steps` of OCCT's checks, done by a loop that makes none (a check comes about every 30 µs on a Mac).
inline bool work_steps(uint64_t steps)
{
  if (t_work != nullptr && t_work->shared == nullptr)
    t_work->used += steps;
  return work_step();
}
// A work bound for one step (its OCCT pairs serial): `hit` once spent. The outer one comes back after.
struct ScopedWork
{
  WorkBudget        w;
  WorkBudget* const outer;
  const int         pairs;
  explicit ScopedWork(uint64_t limit) : outer(t_work), pairs(noshape_bop_set_pairs_parallel_here(0))
  {
    w.limit = limit;
    t_work  = &w;
  }
  ~ScopedWork()
  {
    noshape_bop_set_pairs_parallel_here(pairs);
    t_work = outer;
  }
  ScopedWork(const ScopedWork&)            = delete;
  ScopedWork& operator=(const ScopedWork&) = delete;
};
double                        steady_seconds();
// The deadline's clock now.
double deadline_now(const Deadline& d);
// Thread-locals a kernel scope sets and puts back as it leaves (unify_keeping's keep map): a recovered fault's or
// budget's jump skips that, so each guard puts back what it found (hand-drill's Split 1 read a dead frame's map).
using ThreadScopeAddr = void* (*)();
int register_thread_scope(ThreadScopeAddr addr, size_t size);
struct ThreadScopes
{
  unsigned char bytes[64];
  ThreadScopes();
  void restore() const;
};
#define NOSHAPE_THREAD_SCOPE(var) \
  [[maybe_unused]] static const int var##_scope = ::noshape::register_thread_scope([]() -> void* { return &var; }, sizeof var)
template <class F>
int run_budgeted(double cpu_seconds, F&& f)
{
  if (budget_spent())
    return 1;
  // (NOSHAPE_PORTABLE_BUDGET: the deadline also on Linux, to test it there.)
#if defined(__linux__) && !defined(NOSHAPE_PORTABLE_BUDGET)
  if (budget_jmp != nullptr)
  {
    f();
    return 0;
  }
  void* timer = nullptr;
  if (!budget_timer_start(timer))
  {
    f();
    return 0;
  }
  sigjmp_buf        env;
  sigjmp_buf* const crash_outer = crash_guard;
  budget_timer_live             = timer;
  // OCCT's pair intersections stay on many threads, as on the other systems: each worker's share runs under what is
  // left of this thread's budget (run_pool_share).
  const int pairs_outer = noshape_bop_set_pairs_parallel_here(-1);
  noshape_bop_set_pairs_parallel_here(pairs_outer);
  Deadline* const   deadline_outer = t_deadline;
  WorkBudget* const work_outer     = t_work;
  const size_t      rss_start      = process_resident_bytes();
  const ThreadScopes scopes;
  if (sigsetjmp(env, 1) != 0)
  {
    // (The jump skipped the ScopedWorks' destructors in between.)
    t_work = work_outer;
    scopes.restore();
    trim_if_grown(rss_start);
    budget_timer_stop(timer);
    budget_timer_live = nullptr;
    crash_guard       = crash_outer;
    t_deadline        = deadline_outer;
    noshape_bop_set_pairs_parallel_here(pairs_outer);
    if (budget_reason == 1)
      mark_spent();
    return budget_reason;
  }
  // First the deadline: OCCT's builds stop at it by throwing, so what they
  // built is freed. The timer's jump skips every destructor (a 30 s Shell
  // Boolean cut off by it left GBs behind each time: qa MEM-RUNAWAY-508's
  // fuzz session grew to 18 GB), so it only comes after a grace, for code
  // that checks neither the indicator nor the hook.
  Deadline d;
  d.clock               = this_thread_cpu_clock();
  d.at                  = thread_cpu_seconds() + cpu_seconds;
  watch_memory(d, nullptr);
  t_deadline            = &d;
  budget_limit          = d.at + std::max(0.1, 0.5 * cpu_seconds);
  budget_cancel         = thread_cancel_flag();
  budget_cancel_seen    = -1;
  budget_depth          = noshape_osd_pool_depth();
  budget_jmp            = &env;
  // Seen by the signal handler before `f` runs (else a store before an
  // endless loop can be dropped).
  std::atomic_signal_fence(std::memory_order_seq_cst);
  const auto done = [&] {
    budget_jmp = nullptr;
    budget_timer_stop(timer);
    budget_timer_live = nullptr;
    noshape_bop_set_pairs_parallel_here(pairs_outer);
    t_deadline = deadline_outer;
    trim_if_grown(rss_start);
  };
  try
  {
    f();
  }
  catch (...)
  {
    done();
    if (d.hit.load())
    {
      mark_spent();
      return 1;
    }
    if (budget_cancel != nullptr && budget_cancel->load(std::memory_order_relaxed))
      return 2;
    throw;
  }
  done();
  if (d.hit.load())
  {
    mark_spent();
    return 1;
  }
#else
  // This thread's CPU time here too, as on Linux (macOS, Windows; the indicator's checks are cheap and portable): wall
  // time made a loaded machine's result differ (main's CI on its macOS runner: shell::a_sunk_boss_keeps_its_wall_as_live,
  // "shell took too long" with many tests at once, as quick as ever alone). The earlier of this and an enclosing
  // budget's.
  Deadline        d;
  Deadline* const outer = t_deadline;
#ifdef NOSHAPE_THREAD_CLOCK
  use_thread_clock(d);
  struct Release
  {
    Deadline& d;
    ~Release() { release_thread_clock(d); }
  } release{d};
#endif
  d.at                    = deadline_now(d) + cpu_seconds;
  const double outer_left = outer != nullptr ? outer->at - deadline_now(*outer) : cpu_seconds;
  const bool   by_outer   = outer != nullptr && outer_left <= cpu_seconds;
  if (by_outer)
    d.at -= cpu_seconds - outer_left;
  watch_memory(d, outer);
  t_deadline = &d;
  try
  {
    f();
  }
  catch (...)
  {
    t_deadline = outer;
    if (d.hit.load())
    {
      if (by_outer)
        outer->hit.store(true);
      mark_spent();
      return 1;
    }
    throw;
  }
  t_deadline = outer;
  if (d.hit.load())
  {
    mark_spent();
    return 1;
  }
#endif
  return 0;
}

#ifdef __linux__
// A timer of this thread's for its shares of OCCT's pool jobs: made once, stopped as the thread ends. It ticks only while
// the thread works.
bool share_timer_ready();
// One thread's share of a pool job under what is left of its launcher's budget, on this thread's CPU time: over it the
// tick jumps out of the share alone, never out of the job, whose launcher still waits for every share (0 done, 1 over
// budget, 2 cancelled). A worker's endless loop ran on past every limit, its launcher waiting without using any CPU
// (SHELL-ENDLESS-ISO-CHECK).
template <class F>
int run_pool_share(double cpu_seconds, F&& f)
{
  if (budget_timer_live == nullptr && !share_timer_ready())
  {
    f();
    return 0;
  }
  sigjmp_buf               env;
  const BudgetSnapshot     outer;
  const double             limit_outer    = budget_limit;
  const double             seen_outer     = budget_cancel_seen;
  const std::atomic<bool>* cancel_outer   = budget_cancel;
  sigjmp_buf* const        crash_outer    = crash_guard;
  Deadline* const          deadline_outer = t_deadline;
  WorkBudget* const        work_outer     = t_work;
  const ThreadScopes       scopes;
  const auto               back = [&] {
    budget_jmp = nullptr;
    std::atomic_signal_fence(std::memory_order_seq_cst);
    budget_limit       = limit_outer;
    budget_cancel      = cancel_outer;
    budget_cancel_seen = seen_outer;
    std::atomic_signal_fence(std::memory_order_seq_cst);
    outer.restore();
  };
  if (sigsetjmp(env, 1) != 0)
  {
    const int reason = budget_reason;
    t_work           = work_outer;
    scopes.restore();
    crash_guard = crash_outer;
    t_deadline  = deadline_outer;
    back();
    return reason;
  }
  budget_jmp = nullptr;
  std::atomic_signal_fence(std::memory_order_seq_cst);
  budget_limit       = thread_cpu_seconds() + cpu_seconds;
  budget_cancel      = thread_cancel_flag();
  budget_cancel_seen = -1;
  budget_depth       = noshape_osd_pool_depth();
  std::atomic_signal_fence(std::memory_order_seq_cst);
  budget_jmp = &env;
  std::atomic_signal_fence(std::memory_order_seq_cst);
  try
  {
    f();
  }
  catch (...)
  {
    back();
    throw;
  }
  back();
  return 0;
}
#endif

// OCCT's statics made on first use without a lock, made once before any bridge call's work.
void occt_statics_ready();
bool kernel_profile_on();
// The profile's clock: wall time, or this thread's CPU time with
// NOSHAPE_KERNEL_PROFILE=cpu (comparisons on a loaded machine; Linux), =proc for the process (pool threads too).
std::chrono::steady_clock::duration kernel_profile_now();
void kernel_profile_add(const char* what, std::chrono::steady_clock::duration took);
void kernel_profile_add_named(const char* name, std::chrono::steady_clock::duration took);
// A step inside an op in the NOSHAPE_KERNEL_PROFILE table ("op.step").
struct KernelTimer
{
  const char*                           what;
  bool                                  on; // as when it started (the profile can be switched on meanwhile)
  std::chrono::steady_clock::duration    t0;
  explicit KernelTimer(const char* w)
      : what(w),
        on(kernel_profile_on()),
        t0(on ? kernel_profile_now() : std::chrono::steady_clock::duration{})
  {
  }
  ~KernelTimer()
  {
    if (on)
      kernel_profile_add_named(what, kernel_profile_now() - t0);
  }
};

// Runs `f` under the crash guard: false when it throws or crashes (a
// fallback inside an op that may crash OCCT, so the op can go on).
template <class F>
bool run_guarded(F&& f) noexcept
{
  // volatile: kept across the guard's siglongjmp (-Wclobbered).
  volatile bool ok = true;
  auto guarded = [&] {
    try
    {
      f();
    }
    catch (...)
    {
      ok = false;
    }
  };
  // A recovered fault inside run_budgeted or a ScopedWork leaves its deadline / work bound (on its dead frame) as the
  // thread's: restored, or the next check writes into whatever the stack holds there now (CRASH-1388: op_prism's
  // canary; the display mesher's garbage indices after a fault in a Draft's or HLR's ScopedWork).
  Deadline* const    deadline = t_deadline;
  WorkBudget* const  work     = t_work;
  const ThreadScopes scopes;
#if defined(_WIN32) && defined(_MSC_VER)
  if (seh_run(guarded) != 0)
  {
    t_deadline = deadline;
    t_work     = work;
    scopes.restore();
    return false;
  }
  return ok;
#elif defined(_WIN32)
  guarded();
  return ok;
#else
  install_crash_guard();
  sigjmp_buf        env;
  sigjmp_buf* const outer = crash_guard;
#ifdef __linux__
  const BudgetSnapshot budget;
#endif
  // (The mask not saved: see install_crash_guard's declaration.)
  if (sigsetjmp(env, 0) != 0)
  {
    crash_guard = outer;
    t_deadline  = deadline;
    t_work      = work;
    scopes.restore();
#ifdef __linux__
    budget.restore();
#endif
    return false;
  }
  crash_guard = &env;
  std::atomic_signal_fence(std::memory_order_seq_cst);
  guarded();
  crash_guard = outer;
  return ok;
#endif
}
} // namespace noshape

namespace rust {
namespace behavior {
template <typename Try, typename Fail>
static void trycatch_guarded(Try&& func, Fail&& fail) noexcept
try
{
  func();
}
catch (const Standard_Failure& e)
{
  std::string msg = "occt: ";
  msg += e.ExceptionType();
  const char* w = e.what();
  if (w != nullptr && *w != '\0')
  {
    msg += ": ";
    msg += w;
  }
  fail(msg);
}
catch (const std::exception& e)
{
  const char* w = e.what();
  fail(w != nullptr ? w : "unknown std::exception");
}
catch (...)
{
  fail("occt: unknown C++ exception");
}

template <typename Try, typename Fail>
static void trycatch_timed(Try&& func, Fail&& fail) noexcept;

template <typename Try, typename Fail>
static void trycatch(Try&& func, Fail&& fail) noexcept
{
  noshape::occt_statics_ready();
  // NOSHAPE_KERNEL_PROFILE: time every bridge call by function (printed at
  // exit, common.cpp).
  if (noshape::kernel_profile_on())
  {
    const auto t0 = noshape::kernel_profile_now();
    trycatch_timed(func, fail);
    noshape::kernel_profile_add(typeid(Try).name(), noshape::kernel_profile_now() - t0);
    return;
  }
  trycatch_timed(func, fail);
}

template <typename Try, typename Fail>
static void trycatch_timed(Try&& func, Fail&& fail) noexcept
{
  // A recovered fault inside run_budgeted or a ScopedWork leaves its deadline / work bound (on its dead frame) as the
  // thread's: restored, or the next check writes into whatever the stack holds there now (CRASH-1388: a fillet's
  // fault, then op_prism's canary; the display mesher's garbage indices).
  noshape::Deadline* const   deadline = noshape::t_deadline;
  noshape::WorkBudget* const work     = noshape::t_work;
  const noshape::ThreadScopes scopes;
#if defined(_WIN32) && defined(_MSC_VER)
  auto                guarded = [&] { trycatch_guarded(func, fail); };
  const unsigned long code    = noshape::seh_run(guarded);
  if (code != 0)
  {
    noshape::t_deadline = deadline;
    noshape::t_work     = work;
    scopes.restore();
    char hex[16];
    std::snprintf(hex, sizeof hex, "%08lx", code);
    fail(std::string("occt: the kernel crashed (exception 0x") + hex + ")");
  }
#elif defined(_WIN32)
  trycatch_guarded(func, fail);
#else
  noshape::install_crash_guard();
  sigjmp_buf        env;
  sigjmp_buf* const outer = noshape::crash_guard;
#ifdef __linux__
  const noshape::BudgetSnapshot budget;
#endif
  // (The mask not saved: see run_guarded's.)
  if (sigsetjmp(env, 0) != 0)
  {
    noshape::crash_guard = outer;
    noshape::t_deadline  = deadline;
    noshape::t_work      = work;
    scopes.restore();
#ifdef __linux__
    budget.restore();
#endif
    std::string msg = "occt: the kernel crashed (signal ";
    msg += std::to_string(noshape::crash_signal);
    msg += ")";
    fail(msg);
    return;
  }
  noshape::crash_guard = &env;
  std::atomic_signal_fence(std::memory_order_seq_cst);
  trycatch_guarded(func, fail);
  noshape::crash_guard = outer;
#endif
}
} // namespace behavior
} // namespace rust

namespace noshape {

using ShapeIMap = NCollection_IndexedMap<TopoDS_Shape, TopTools_ShapeMapHasher>;
using ShapeList = NCollection_List<TopoDS_Shape>;
using ShapeAncMap =
  NCollection_IndexedDataMap<TopoDS_Shape, NCollection_List<TopoDS_Shape>, TopTools_ShapeMapHasher>;

// Error helpers: the message prefix is parsed on the Rust side into the
// corresponding `KernelError` variant.
[[noreturn]] void fail_invalid(const std::string& msg);
[[noreturn]] void fail_op(const std::string& msg);
[[noreturn]] void fail_unsupported(const std::string& msg);
[[noreturn]] void fail_io(const std::string& msg);

struct BrepBody; // a body for noshape's own Boolean (ffi.rs)

// Immutable wrapper around a TopoDS_Shape. Lazily caches the
// TopExp::MapShapes indexed maps per shape type (thread-safe via call_once).
class OcShape
{
public:
  OcShape() = default;
  explicit OcShape(const TopoDS_Shape& s)
      : shape(s)
  {
  }
  OcShape(const OcShape&)            = delete;
  OcShape& operator=(const OcShape&) = delete;

  const ShapeIMap& map(TopAbs_ShapeEnum kind) const;
  // Its faces' boxes (face_box) by map(TopAbs_FACE)
  // index - 1, computed once: the auto scope's classification, fuse_on_face
  // and the local Boolean all box the target's 1600 faces.
  const std::vector<Bnd_Box>& face_boxes() const;
  // Whether face_boxes() has been made.
  bool has_face_boxes() const { return myBoxesReady.load(); }
  // The face, edge and vertex maps / the face boxes someone made already (the
  // history of the op that made the shape; boxes of the faces it kept): taken
  // unless made here first. map() makes the face, edge and vertex maps in one
  // walk (map_fev).
  void adopt_fev(std::array<ShapeIMap, 3>&& m);
  void adopt_face_boxes(std::vector<Bnd_Box>&& b);
  // Volume properties, computed once (`compute` runs the first time):
  // regeneration asks for a body's volume before and after each boolean.
  template <class F>
  const GProp_GProps& volume_props(F&& compute) const
  {
    const LockedSection locked_section_423;
    std::call_once(myVolumeFlag, [&] {
      myVolume = compute();
      myVolumeReady.store(true, std::memory_order_release);
    });
    return myVolume;
  }
  // Those volume properties if they are made already, else null.
  const GProp_GProps* made_volume_props() const
  {
    return myVolumeReady.load(std::memory_order_acquire) ? &myVolume : nullptr;
  }

  // The volume properties shown (props_volume_precise), kept once made: seconds on dense B-spline faces. Made outside
  // the lock: a cancel stops them.
  template <class F>
  const GProp_GProps& shown_volume_props(F&& compute) const
  {
    if (!myShownVolumeReady.load(std::memory_order_acquire))
    {
      const GProp_GProps  made = compute();
      const LockedSection locked_section_437;
      std::call_once(myShownVolumeFlag, [&] {
        myShownVolume = made;
        myShownVolumeReady.store(true, std::memory_order_release);
      });
    }
    return myShownVolume;
  }

  // Surface (area) properties, computed once like the volume.
  template <class F>
  const GProp_GProps& surface_props(F&& compute) const
  {
    const LockedSection locked_section_431;
    std::call_once(mySurfaceFlag, [&] { mySurface = compute(); });
    return mySurface;
  }

  // The faces' boxes and loaded line intersectors of line_crossings (geom.cpp): building one costs more than a
  // crossing, and std's probes cast hundreds of lines at one body. Their Perform keeps results inside: used under
  // the lock.
  mutable std::mutex                myLineLock;
  mutable std::shared_ptr<LineHits> myLineHits;

  // The loaded point classifier of classify_point (geom.cpp), likewise:
  // Extrude's auto scope classifies a tool's vertices against one part.
  mutable std::mutex                                    myClassifyLock;
  mutable std::shared_ptr<BRepClass3d_SolidClassifier> myClassifier;
  // Its rays for a big solid (by the tolerance they were made with).
  mutable std::pair<double, std::shared_ptr<RayClassifier>> myRays{-1.0, nullptr};

  // bounding_box's (geom.cpp) by `optimal`, made once: the regeneration
  // boxes the same part several times a feature (the auto scope, the
  // Boolean's tools, the extent).
  mutable std::mutex                   myBoxLock;
  mutable std::array<double, 6>        myBox[2]{};
  mutable bool                         myBoxMade[2]{false, false};

  // shown_topology's flags (common.cpp), made once.
  mutable std::once_flag       myShownFlag;
  mutable std::vector<uint8_t> myShown;
  // Per edge, the first edge of the pieces shown as one with it (shown_topology), itself if none.
  mutable std::vector<uint32_t> myJoins;
  // Per face, the first of the faces of one periodic surface OCCT split only at its seam (shown_topology).
  mutable std::vector<uint32_t> myFaceJoins;

  // What the unify knows of it (boolean.cpp): nothing to merge in it (a
  // unify found nothing); for a local Boolean's result on such a shape,
  // where to look.
  mutable std::atomic<bool>         myUnifyClean{false};
  std::shared_ptr<const UnifyScope> myUnifyScope;
  // A Boolean's result: its inputs' vertices, where a later unify joins no edges unless it merged faces across them.
  std::shared_ptr<const ShapeIMap> myInputVertices;
  // Checked valid as a whole (noshape's Boolean's result): a later unify checks only what it changes.
  bool myCheckedValid = false;

  // noshape's own Boolean's flat form of it (rust_boolean.cpp), or why it has none, made once: a chain of
  // Booleans converts each body once.
  mutable std::mutex                      myBrepLock;
  mutable std::shared_ptr<const BrepBody> myBrep;
  mutable double                          myBrepTol = 0;
  mutable const char*                     myBrepWhy = nullptr;
  // Whether a solid of it is inside out (its volume below zero), found once: -1 not yet (rust_boolean.cpp).
  mutable std::atomic<int>                myInsideOut{-1};
  // A body still to remap onto this shape's maps (a result of that Boolean: rust_boolean.cpp), on first use.
  mutable std::function<std::shared_ptr<const BrepBody>(const OcShape&)> myBrepLazy;

  // Its faces' exact boxes (noshape's Boolean's free-of-OCCT tests, rust_boolean.cpp's ExactBoxes), by face: a chain of
  // Booleans on one part (a pattern fuse's trimmed cuts) finds each once; an offset face's takes OCCT's optimiser.
  mutable std::mutex                                                          myExactLock;
  mutable NCollection_DataMap<TopoDS_Shape, Bnd_Box, TopTools_ShapeMapHasher> myExactBoxes;

  // Ancestor maps (CSR offsets, values) by kind * 16 + ancestor kind,
  // computed once: regeneration asks for the same ones of a body many times.
  mutable std::mutex                                                                 myAncestorsLock;
  mutable std::map<int, std::pair<std::vector<uint32_t>, std::vector<uint32_t>>> myAncestors;

  TopoDS_Shape shape;

private:
  mutable std::once_flag myFlags[TopAbs_SHAPE + 1];
  mutable std::once_flag myFevFlag;
  mutable ShapeIMap      myMaps[TopAbs_SHAPE + 1];
  mutable std::once_flag myVolumeFlag;
  mutable std::atomic<bool> myVolumeReady{false};
  mutable GProp_GProps   myVolume;
  mutable std::once_flag myShownVolumeFlag;
  mutable std::atomic<bool> myShownVolumeReady{false};
  mutable GProp_GProps   myShownVolume;
  mutable std::once_flag mySurfaceFlag;
  mutable GProp_GProps   mySurface;
  mutable std::once_flag       myBoxesFlag;
  mutable std::vector<Bnd_Box> myBoxes;
  mutable std::atomic<bool>    myBoxesReady{false};
};

// Growable list of shapes used to pass shape arrays across the bridge.
class OcShapeList
{
public:
  std::vector<TopoDS_Shape> items;
  // The OcShapes pushed (list_push; null for items added otherwise), for
  // their caches: valid only during the call the list is passed to.
  std::vector<const OcShape*> sources;
};

struct OcMeshFaces; // per-face triangulation handles (mesh.cpp)

// Result of meshing: holds the meshed shape and pre-computed buffer sizes.
class OcMesh
{
public:
  // The meshed shape's maps, kept on its OcShape (made once; it outlives the
  // mesh: tessellate_with).
  explicit OcMesh(const OcShape& s)
      : faces(s.map(TopAbs_FACE)),
        edges(s.map(TopAbs_EDGE)),
        vertices(s.map(TopAbs_VERTEX))
  {
  }
  std::shared_ptr<OcMeshFaces> faceData;
  TopoDS_Shape     shape;
  const ShapeIMap& faces;
  const ShapeIMap& edges;
  const ShapeIMap& vertices;
  size_t       nodes       = 0;
  size_t       indices     = 0;
  size_t       edge_points = 0;
  // Per edge its polyline (shared with the mesh cache), the FORWARD edge's way; reversed: drawn the other way.
  std::vector<std::shared_ptr<const std::vector<std::array<float, 3>>>> edge_polys;
  std::vector<char>                                                     edge_reversed;
  bool                                           cleaned = false; // the shape's triangulations dropped
  size_t planar_fallbacks = 0; // planar faces BRepMesh's algorithm meshed
  size_t rust_faces       = 0; // faces noshape's own mesher meshed (mesh_rust.cpp)
};

std::unique_ptr<OcShape> wrap(const TopoDS_Shape& s);

// Global lock serializing operations that write or read triangulations stored
// on shared TShapes (BRepMesh writes into BRep_TFace).
std::shared_mutex& mesh_mutex();

// Shared structs generated by cxx (defined in ffi.rs.h).
struct P3;
struct HistRec;
struct OpOut;
struct MergedFaces;
struct ShapePieces;
struct SurfaceInfo;
struct CurveInfo;
struct BSplineF;
struct BSplineSurfF;
struct BSpline2dF;
struct Seg2d;
struct PlaneF;
struct MeshCounts;
struct PropsF;
struct DistanceF;
struct PlaneQ;
struct Csr;
struct HlrOut;
struct StepImport;
struct AsmNodeF;
struct PvzInstance;
struct StepTree;
struct BoolOpts;
struct SweepOpts;
struct FillOpts;
struct ProjPoint;
struct DevSurf;

// ---- shapes & lists (common.cpp)
std::unique_ptr<OcShape> shape_null();
std::unique_ptr<OcShape> shape_clone(const OcShape& s);
uint8_t                  shape_type(const OcShape& s);
bool                     shape_is_null(const OcShape& s);
uint8_t                  shape_orientation(const OcShape& s);
uint8_t                  edge_orientation_in(const OcShape& face, const OcShape& edge);
std::unique_ptr<OcShape> shape_oriented(const OcShape& s, uint8_t orientation);
uint64_t                 shape_hash(const OcShape& s);
bool                     shape_is_same(const OcShape& a, const OcShape& b);
// Whether any solid of `s` is inside out (its faces' normals pointing in: a negative volume).
bool                     shape_inside_out(const OcShape& s);
bool                     solid_inside_out(const TopoDS_Shape& solid);
size_t                   shape_open_edges(const OcShape& s);
bool                     solid_has_open_edge(const OcShape& s);
bool                     shape_is_equal(const OcShape& a, const OcShape& b);
bool                     shape_is_partner(const OcShape& a, const OcShape& b);
// TShape identity (equal for partners), location as 3x4 row-major, shape at the identity location.
uint64_t                 shape_partner_hash(const OcShape& s);
rust::Vec<double>        shape_location(const OcShape& s);
std::unique_ptr<OcShape> shape_unlocated(const OcShape& s);
// Where a shape stands, without the shape (an empty compound there); a shape put where `place` stands (none: its TShape,
// forward, at the identity location).
std::unique_ptr<OcShape> shape_place(const OcShape& s);
std::unique_ptr<OcShape> shape_at_place(const OcShape& s, const OcShape& place);
std::unique_ptr<OcShape> shape_unplaced(const OcShape& s);
std::unique_ptr<OcShape> op_frame_cylinders_at(const OcShape& s, P3 origin, P3 axis);
OpOut                    op_divide_closed(const OcShape& s);
uint32_t                 sub_count(const OcShape& s, uint8_t kind);
uint32_t                 mark_kept_edges(const OcShape& s, const OcShapeList& along, double tol, bool edge, bool ends);
std::unique_ptr<OcShape> sub_shape(const OcShape& s, uint8_t kind, uint32_t index);
std::unique_ptr<OcShapeList> sub_shapes(const OcShape& s, uint8_t kind);
int64_t                      index_of(const OcShape& s, const OcShape& sub, uint8_t kind);
Csr                          ancestor_map(const OcShape& s, uint8_t kind, uint8_t ancestor_kind);
rust::Vec<uint32_t>          adjacent_faces(const OcShape& s, uint32_t face_index);
bool                         faces_may_share_surface(const OcShape& s, rust::Slice<const uint32_t> faces);
rust::Vec<uint8_t>           shown_topology(const OcShape& s);
rust::Vec<uint32_t>          edge_joins(const OcShape& s);
rust::Vec<uint32_t>          face_joins(const OcShape& s);
std::unique_ptr<OcShapeList> children(const OcShape& s);
std::unique_ptr<OcShape>     make_compound(const OcShapeList& l);
std::unique_ptr<OcShape>     make_shell(const OcShapeList& l);
std::unique_ptr<OcShapeList> list_new();
void                         list_push(OcShapeList& l, const OcShape& s);
size_t                       list_len(const OcShapeList& l);
std::unique_ptr<OcShape>     list_get(const OcShapeList& l, size_t i);
bool                         is_valid(const OcShape& s);
bool                         is_valid_on_pool(const OcShape& s);
// BRepCheck of `faces` (indices) and the faces sharing an edge with them: a local modification's check.
bool                         faces_valid(const OcShape& s, rust::Slice<const uint32_t> faces);
bool                         self_intersects(const OcShape& s);
std::unique_ptr<OcShape>     fix_shape(const OcShape& s, double tolerance);
std::unique_ptr<OcShape>     tighten_tolerances(const OcShape& s, double tolerance);
std::unique_ptr<OcShape>     elementary_surfaces(const OcShape& s);
std::unique_ptr<OcShape>     shape_seam_pieces_joined(const OcShape& s);
std::unique_ptr<OcShape>     orient_faces_consistently(const OcShape& s);
ShapePieces                  connected_pieces(const OcShape& s);
rust::String                 dump_shape(const OcShape& s);

// ---- geometry queries (geom.cpp)
SurfaceInfo              surface_info(const OcShape& face);
CurveInfo                curve_info(const OcShape& edge);
BSplineF                 edge_bspline(const OcShape& edge);
BSplineSurfF             face_bspline(const OcShape& face);
P3    face_normal_at_uv(const OcShape& face, double u, double v);
P3    face_point_at_uv(const OcShape& face, double u, double v);
ProjPoint                face_project_point(const OcShape& face, P3 p);
ProjPoint                face_project_point_near(const OcShape& face, P3 p, double u0, double v0);
ProjPoint                face_foot_walked(const OcShape& face, P3 p, double u0, double v0, bool inside);
ProjPoint                face_surface_foot_near(const OcShape& face, P3 p, double u0, double v0);
bool                     face_contains_point(const OcShape& face, P3 p, double tol);
bool                     face_contains_uv(const OcShape& face, double u, double v, double tol);
rust::Vec<double>        face_uv_bounds(const OcShape& face);
std::unique_ptr<OcShape> face_iso_edge(const OcShape& face, bool along_u, double at, double a, double b);
rust::Vec<double>        face_frames_at_uvs(const OcShape& face, rust::Slice<const double> uvs);
rust::Vec<double>        face_d2_at_uvs(const OcShape& face, rust::Slice<const double> uvs);
P3    edge_point_at(const OcShape& edge, double t);
P3    edge_tangent_at(const OcShape& edge, double t);
rust::Vec<double> edge_derivatives_at(const OcShape& edge, double t);
rust::Vec<double> edge_helix_fit(const OcShape& edge);
P3    vertex_point(const OcShape& v);
rust::Vec<double>        bounding_box(const OcShape& s, bool optimal);
PlaneQ                   find_plane(const OcShape& s, double tolerance);
PropsF                   props_volume(const OcShape& s);
double                   set_call_budget(double seconds);
uint64_t                 set_section_work(uint64_t steps);
void                     work_begin(uint64_t steps);
uint64_t                 work_end();
uint64_t                 last_section_work();
uint64_t                 volume_integrals();
void                     note_volume_integral();
uint64_t                 face_integrals();
// The faces whose volume moments are kept, taken about a point within `within` of (x, y, z) (tests).
size_t                   kept_moments_about(double x, double y, double z, double within);
double                   set_blend_budget(double seconds);
PropsF                   props_volume_precise(const OcShape& s);
P3                       props_volume_centre_estimate(const OcShape& s);
double                   props_volume_estimate(const OcShape& s);
double                   props_area_estimate(const OcShape& s);
P3                       props_area_centre_estimate(const OcShape& s);
double                   volume_change(const OcShape& a, const OcShape& b);
double                   volume_change_estimate(const OcShape& a, const OcShape& b);
rust::Vec<double>        volume_change_within(const OcShape& a, const OcShape& b, double eps, size_t most);
double                   max_edge_tolerance(const OcShape& s);
double                   vertex_tolerance_growth(const OcShape& out, const OcShapeList& inputs);
PropsF                   props_surface(const OcShape& s);
double                   area_fast(const OcShape& s);
PropsF                   props_linear(const OcShape& s);
PropsF                   props_bounds(const OcShape& s, uint8_t kind);
DistanceF                min_distance(const OcShape& a, const OcShape& b);
rust::Vec<double>        point_distances(const OcShape& s, rust::Slice<const double> xyz);
DistanceF                part_distance(const OcShape& a, const OcShape& b);
bool                     shapes_touch(const OcShape& a, const OcShape& b, double tol);
std::unique_ptr<OcShape> touch_mesh(const OcShape& s, double defl);
bool                     shapes_touch_meshed(const OcShape& meshed, double defl, const OcShape& b, double tol);
double                   angle_between(const OcShape& a, const OcShape& b);
int8_t                   classify_point(const OcShape& solid, P3 p, double tol);
rust::Vec<double>        line_crossings(const OcShape& s, P3 p, P3 dir, double len);
bool                     line_meets(const OcShape& s, P3 p, P3 dir, double len);

// ---- construction (build.cpp)
std::unique_ptr<OcShape> make_vertex(P3 p);
std::unique_ptr<OcShape> make_edge_2d(const PlaneF& plane, const Seg2d& seg);
std::unique_ptr<OcShape> make_wire_2d(const PlaneF& plane, rust::Slice<const Seg2d> segs);
std::unique_ptr<OcShape> make_wire(const OcShapeList& edges);
std::unique_ptr<OcShape> wire_with_edge_order(const OcShape& wire, rust::Slice<const uint32_t> order);
std::unique_ptr<OcShape> make_face_on_plane(const PlaneF& plane, const OcShape& outer,
                                            const OcShapeList& holes);
std::unique_ptr<OcShape> make_face_from_wire(const OcShape& wire, bool only_plane);
std::unique_ptr<OcShape> make_face_on(const OcShape& on, const OcShape& wire);
std::unique_ptr<OcShape> edge_on_face(const OcShape& edge, const OcShape& face);
std::unique_ptr<OcShape> make_edge_on(const OcShape& on, rust::Slice<const double> pts);
std::unique_ptr<OcShape> face_with_edge_replaced(const OcShape& on, const OcShape& old, const OcShapeList& edges);
std::unique_ptr<OcShape> extend_face(const OcShape& on, double len);
std::unique_ptr<OcShape> extend_face_at(const OcShape& on, const OcShapeList& edges, double len);
std::unique_ptr<OcShape> extend_face_over(const OcShape& on, rust::Slice<const double> pts, double margin, bool own_part);
std::unique_ptr<OcShape> reface_on(const OcShape& in, uint32_t index, const OcShape& on);
std::unique_ptr<OcShape> reface_on_unchecked(const OcShape& in, uint32_t index, const OcShape& on);
std::unique_ptr<OcShape> drop_open_wires(const OcShape& shape);
std::unique_ptr<OcShape> reverse_edge_curves(const OcShape& shape, const OcShapeList& edges);
std::unique_ptr<OcShape> face_patches(const OcShape& face, uint32_t spans);
std::unique_ptr<OcShape> merge_faces_on(const OcShape& shape, const OcShape& on);
std::unique_ptr<OcShape> merge_faces_on_all(const OcShape& shape, const OcShapeList& ons);
std::unique_ptr<OcShape> make_edge_on_uv(const OcShape& on, rust::Slice<const double> uv);
std::unique_ptr<OcShape> make_face_on_own_curves(const OcShape& on, const OcShape& wire);
std::unique_ptr<OcShape> edge_with_curve_on_uv(const OcShape& edge, const OcShape& on, rust::Slice<const double> uv);
std::unique_ptr<OcShape> replace_face_mapped(const OcShape& solid, const OcShape& face, const OcShape& tmpl);
std::unique_ptr<OcShape> extend_neighbours_over(const OcShape& shape, const OcShapeList& sides, double mx, double my, double mz);
int mapped_template_sense(const OcShape& face, const OcShape& tmpl);
std::unique_ptr<OcShape> stitch_face_copies(const OcShape& solid, const OcShapeList& faces, rust::Slice<const double> m,
                                            rust::Vec<int64_t>& codes);
std::unique_ptr<OcShape> make_plane_face(const PlaneF& plane, double umin, double umax,
                                         double vmin, double vmax);
std::unique_ptr<OcShape> make_polyline(rust::Slice<const double> pts, bool closed);
std::unique_ptr<OcShape> make_line(P3 a, P3 b);
std::unique_ptr<OcShape> make_circle(P3 c, P3 axis,
                                     P3 xdir, double r, double a0,
                                     double a1, bool full);
std::unique_ptr<OcShape> make_arc_3pts(P3 a, P3 m,
                                       P3 b);
std::unique_ptr<OcShape> make_interpolated(rust::Slice<const double> pts,
                                           rust::Slice<const double> tangents, bool periodic);
std::unique_ptr<OcShape> make_bspline_3d(rust::Slice<const double> poles,
                                         rust::Slice<const double> weights,
                                         rust::Slice<const double> knots,
                                         rust::Slice<const int32_t> mults, int32_t degree,
                                         bool periodic);
std::unique_ptr<OcShape> make_helix(const PlaneF& frame, double radius, double pitch,
                                    double height, bool left_handed, double taper_angle);
std::unique_ptr<OcShape> offset_curves_as_bsplines(const OcShape& s);
std::unique_ptr<OcShape> offset_wire_2d(const OcShape& wire_or_face, double distance,
                                        uint8_t join, bool open_result);
std::unique_ptr<OcShape> make_box(const PlaneF& frame, double dx, double dy, double dz);
std::unique_ptr<OcShape> make_cylinder(const PlaneF& frame, double r, double h, double angle);
std::unique_ptr<OcShape> make_cone(const PlaneF& frame, double r1, double r2, double h,
                                   double angle);
std::unique_ptr<OcShape> make_sphere(const PlaneF& frame, double r, double angle);
std::unique_ptr<OcShape> make_torus(const PlaneF& frame, double r1, double r2, double angle);
std::unique_ptr<OcShape> make_wedge(const PlaneF& frame, double dx, double dy, double dz,
                                    double ltx);
std::unique_ptr<OcShapeList> edges_to_wires(const OcShape& s, double tol);

// ---- features (features.cpp)
OpOut op_prism(const OcShape& profile, P3 start, P3 end,
               double draft_angle);
OpOut op_prism_until(const OcShape& profile, P3 dir, const OcShape& until,
                     double start_offset);
OpOut op_revol(const OcShape& profile, P3 origin, P3 axis,
               double a0, double a1);
OpOut op_revol_turned(const OcShape& profile, P3 origin, P3 axis);
OpOut op_pipe(const OcShape& profile, const OcShape& spine);
OpOut op_sweep_mitred_lines(const OcShape& profile, const OcShape& path);
OpOut op_sweep_through_itself(const OcShape& profile, const OcShape& path);
OpOut op_pipe_shell(const OcShapeList& profiles, const OcShape& spine, const SweepOpts& opts,
                    const OcShape& aux);
OpOut op_loft(const OcShapeList& sections, bool solid, bool ruled, bool closed,
              rust::Slice<const double> start_points, rust::Slice<const double> conditions, const OcShape& path,
              int32_t path_count, const OcShapeList& start_faces, const OcShapeList& end_faces);
OpOut op_loft_tool(const OcShapeList& sections, bool closed, rust::Slice<const double> start_points, bool splined);
void  set_working_scale(double k);
// This thread's checked blends retry an invalid result with slightly smaller sizes (on by default).
void  set_blend_retries(bool on);
// This thread's checked chamfers OCCT fails from their first edge: 0 tried again from other start edges (the default),
// 1 not, 2 only from those (nothing else tried).
void  set_chamfer_starts(uint8_t mode);
void  set_blend_split_raw(bool on);
// This thread's failed fillets leave their overflow check (the "unfilleted edge overlapped" message) to
// fillet_deferred_overflows (off by default).
void  set_fillet_overflow_deferred(bool on);
bool  fillet_deferred_overflows();
bool  blend_raw_returned();
// How many times this thread's Shells redid their slab fuse two at a time.
uint32_t shell_slab_redos();
double working_scale();
// Raises a signal inside a bridge call (tests of the crash guard): 0 SIGSEGV, 1 SIGFPE,
// 2 std::terminate, 3 a loop under a 0.3 s budget (Linux).
void  crash_inside_kernel(uint8_t kind);
OpOut op_thicken(const OcShape& s, double t1, double t2);
OpOut op_thicken_plain(const OcShape& s, double t1, double t2);
OpOut op_shell(const OcShape& solid, const OcShapeList& faces, double thickness, uint8_t join);
OpOut op_shell_solid(const OcShape& solid, const OcShapeList& faces, double thickness, bool outward,
                     uint8_t method);
bool fillet_rust_accepts(const OcShape& s, const OcShapeList& edges, rust::Slice<const double> radii);
OpOut op_blend_direct(const OcShape& part, const OcShapeList& tools, const OcShapeList& rims, bool mitred, bool adding);
OpOut op_concave_run(const OcShape& part, const OcShapeList& faces, double r, double back);
OpOut op_fillet(const OcShape& s, const OcShapeList& edges, rust::Slice<const double> radii,
                bool checked);
OpOut op_fillet_variable(const OcShape& s, const OcShape& edge, rust::Slice<const double> params,
                         rust::Slice<const double> radii, bool checked);
OpOut op_fillet_variable_edges(const OcShape& s, const OcShapeList& edges, rust::Slice<const uint32_t> counts,
                               rust::Slice<const double> params, rust::Slice<const double> radii, bool checked);
OpOut op_chamfer(const OcShape& s, const OcShapeList& edges, const OcShapeList& faces,
                 uint8_t mode, double d1, double d2, bool checked);
OpOut op_draft_wedges(const OcShape& solid, const OcShapeList& faces, P3 pull, const PlaneF& neutral,
                      double angle);
OpOut op_thicken_loft_out(const OcShape& sheet, double t, double t_inner, const PlaneF& p0, const PlaneF& p1, bool trim_ends);
std::unique_ptr<OcShape> loft_guided_curved(const OcShape& profile_a, const OcShape& profile_b, const OcShapeList& guides,
                                            bool make_solid);
std::unique_ptr<OcShape> loft_guided_open(const OcShapeList& profiles, const OcShapeList& guides, bool trim_guides,
                                          bool trim_profiles);
std::unique_ptr<OcShape> loft_guided_multi(const OcShapeList& profiles, const OcShapeList& guides);
std::unique_ptr<OcShape> loft_to_point(const OcShape& profile, P3 apex, const OcShapeList& guides, P3 start_normal, bool curvature,
                                       const OcShapeList& start_faces, rust::Slice<const bool> guide_conditions);
OpOut op_draft_parting_curve(const OcShape& solid, const OcShapeList& faces, const OcShapeList& edges, P3 pull,
                             rust::Slice<const double> angles);
OpOut op_draft(const OcShape& s, const OcShapeList& faces, P3 dir,
               const PlaneF& neutral, double angle);
OpOut op_defeature(const OcShape& s, const OcShapeList& faces);
// `faces` of `s` moved by the 3x4 row-major rigid motion `m`, their neighbours re-trimmed to them (no new topology).
OpOut op_tweak_faces(const OcShape& s, const OcShapeList& faces, rust::Slice<const double> m, bool anywhere);
// `s` (one solid) with each of `faces` moved along its outward normal by its distance (one, or one per face), the
// other faces staying on their surfaces (offset.cpp); a NaN distance removes the face (an open shell of the others). `face_budget`: the most points marched along a face's edges
// (0: no limit). Fails, naming the face or edge, where the offset would change the solid's topology.
OpOut        op_offset_solid(const OcShape& s, const OcShapeList& faces, rust::Slice<const double> distances, uint32_t face_budget);
// The last op_offset_solid on this thread: each face's distance and the tolerance it reached, or where it failed.
rust::String last_offset_report();
OpOut op_offset_faces(const OcShape& s, const OcShapeList& faces,
                      rust::Slice<const double> offsets);
OpOut op_offset_shape(const OcShape& s, double offset, uint8_t join);
OpOut op_round_tool(P3 a, P3 d, P3 u0, P3 u1, double half, rust::Slice<const double> knots, rust::Slice<const int32_t> mults,
                    rust::Slice<const double> radii, rust::Slice<const double> along);
OpOut op_sew(const OcShapeList& shapes, double tol, bool make_solid);
// op_sew making solids where every sewn shell closes, else the sewn shells (one sew for "a solid if it closes").
OpOut op_sew_closing(const OcShapeList& shapes, double tol);
OpOut op_fill(const OcShapeList& edges, const OcShapeList& supports,
              rust::Slice<const int32_t> orders, rust::Slice<const double> points,
              const OcShapeList& guides);
// The bilinearly blended Coons patch of four sides (edge chains of counts[i] edges: u0, u1, v0, v1).
OpOut op_coons(const OcShapeList& edges, rust::Slice<const uint32_t> counts);
// The same with sides held tangent to supports (null: not held), cubic Hermite across them, bent across as their supports
// where held in curvature (flagged per edge); magnitudes u0, u1, v0, v1.
OpOut op_coons_held(const OcShapeList& edges, rust::Slice<const uint32_t> counts, const OcShapeList& supports,
                    rust::Slice<const double> magnitudes, rust::Slice<const uint8_t> curvature, bool old_blend);
OpOut op_rib(const OcShape& base, const OcShape& wire, const PlaneF& plane,
             P3 d1, P3 d2, bool fuse);

// ---- booleans, split, transform, section (boolean.cpp)
void                     set_memory_budget_mb(uint64_t mb);
void                     set_bop_parallel(bool on);
void                     set_bop_pairs_parallel(bool on);
// This thread's feature-evaluation spent flag (a Rust AtomicBool's address, 0 none); returns the one before.
size_t                   set_budget_scope(size_t flag);
rust::String             last_unify_path();
rust::String             last_shell_path();
rust::Vec<double>        shell_wall_distances(const OcShape& face, rust::Slice<const double> points, bool threads);
uint64_t                 last_slab_work();
bool                     shell_keeps_its_wall(const OcShape& solid, const OcShapeList& removed, const OcShape& result, double thickness, bool outward);
rust::String             last_shell_ways();
uint64_t                 last_sheet_work();
bool                     shell_opens_somewhere(const OcShape& solid, const OcShapeList& removed, const OcShape& result, double thickness);
OpOut                    op_unify_whole(const OcShape& s);
OpOut                    op_unify_precise(const OcShape& s);
rust::String             last_boolean_path();
void                     kernel_profile_mark(rust::Str label);
void                     set_kernel_profile(bool on);
void                     exit_now(int32_t code);
void                     kernel_profile_note(rust::Str name, double ms);
void                     set_occt_threads(int32_t n);
OpOut op_boolean(uint8_t op, const OcShapeList& args, const OcShapeList& tools,
                 const BoolOpts& opts);
OpOut op_split(const OcShapeList& args, const OcShapeList& tools, const BoolOpts& opts);
OpOut op_split_on(const OcShape& shape, const OcShapeList& edges, double tol);
OpOut op_split_faces_along(const OcShape& shape, rust::Slice<const uint32_t> hosts, const OcShapeList& edges, double tol);
// Cancel flag of this thread's booleans (address of a Rust AtomicBool, 0 = none).
void set_thread_cancel(size_t flag);
OpOut op_unify(const OcShape& s);
OpOut op_split_touching_loops(const OcShape& s);
// An imported part's faces on one plane (and with `periodic` one cylinder, cone, sphere or torus) merged, no history; the
// part as it is when no two neighbours share one.
MergedFaces merge_same_surface_faces(const OcShape& s, bool periodic, rust::Slice<const uint32_t> styled_faces);
OpOut op_join_edges(const OcShape& s);
OpOut op_unify_edges(const OcShape& s);
OpOut op_remove_strip_faces(const OcShape& s, double width);
OpOut op_join_edges_at(const OcShape& s, rust::Slice<const double> pts, double tol, double max_turn);
OpOut op_merge_on_surfaces(const OcShape& s, const OcShapeList& ons, double tol);
OpOut op_join_across_closure(const OcShape& s, const OcShape& face);
OpOut op_merge_coincident_revolutions(const OcShape& s);
OpOut op_collapse_short_edges(const OcShape& s, rust::Slice<const double> pts, double len);
OpOut op_canonical_edges(const OcShape& s, rust::Slice<const double> pts, rust::Slice<const double> conics, double tol);
OpOut op_join_target_seam_splits(const OcShape& sheet, const OcShape& target);
rust::String brep_body_of(const OcShape& s, BrepBody& out);
struct BrepSections;
rust::String brep_occt_sections(uint32_t a_arg, uint32_t a_face, uint32_t b_arg, uint32_t b_face, rust::Slice<const double> ends, BrepSections& out);
void brep_occt_ahead(rust::Slice<const uint32_t> pairs);
rust::Vec<double> brep_own_section(uint32_t a_arg, uint32_t a_face, uint32_t b_arg, uint32_t b_face, rust::Slice<const double> data);
rust::Vec<uint32_t> brep_occt_moved(rust::Slice<const uint32_t> ids, uint32_t a_arg, uint32_t a_face, uint32_t b_arg, uint32_t b_face, rust::Slice<const double> moved);
OpOut op_enclose(const OcShapeList& shapes);
OpOut op_transform(const OcShape& s, rust::Slice<const double> m, bool copy);
OpOut op_gtransform(const OcShape& s, rust::Slice<const double> m);
OpOut op_section(const OcShape& a, const OcShape& b);
std::unique_ptr<OcShape> section_plane(const OcShape& s, const PlaneF& plane);
std::unique_ptr<OcShape> face_pair_sections(const OcShape& a, const OcShape& b);
std::unique_ptr<OcShape> section_caps(const OcShape& s, const PlaneF& plane);
std::unique_ptr<OcShape> project_along(const OcShape& curves, const OcShape& target,
                                       P3 dir);
std::unique_ptr<OcShape> project_normal(const OcShape& curves, const OcShape& target);

// ---- tessellation (mesh.cpp)
std::unique_ptr<OcMesh> mesh_prepare(const OcShape& s, double lin, double ang, bool relative,
                                     bool parallel, bool exact, double min_size);
MeshCounts              mesh_counts(const OcMesh& m);
// The display mesh cache's faces at deflections (lin, ang) (tests).
size_t                  mesh_cache_faces(double lin, double ang);
void mesh_fill(const OcMesh& m, rust::Slice<float> positions, rust::Slice<float> normals,
               rust::Slice<uint32_t> indices, rust::Slice<uint32_t> face_ranges,
               rust::Slice<float> edge_points, rust::Slice<uint32_t> edge_ranges,
               rust::Slice<float> vertices);

// ---- I/O (io.cpp)
void                     write_brep_file(const OcShape& s, rust::Str path);
std::unique_ptr<OcShape> read_brep_file(rust::Str path);
rust::Vec<uint8_t>       brep_to_bytes(const OcShape& s);
std::unique_ptr<OcShape> brep_from_bytes(rust::Slice<const uint8_t> bytes);
rust::Vec<uint8_t>       bin_to_bytes(const OcShape& s, bool with_triangles);
std::unique_ptr<OcShape> bin_from_bytes(rust::Slice<const uint8_t> bytes);
StepImport               read_step(rust::Str path);
StepTree                 read_step_tree(rust::Str path);
StepTree                 read_iges_tree(rust::Str path);
void write_step(const OcShapeList& shapes, rust::Slice<const rust::String> names,
                rust::Slice<const float> colors, rust::Slice<const bool> has_color,
                rust::Str path, uint8_t schema, uint8_t file_unit, bool all_bsurfaces);
rust::Vec<rust::String> read_step_pmi(rust::Str path);
std::unique_ptr<OcShape> read_iges(rust::Str path);
std::unique_ptr<OcShape> straighten_edges(const OcShape& s, double tol);
std::unique_ptr<OcShape> concat_edges(const OcShapeList& edges);
std::unique_ptr<OcShape> exact_edges(const OcShape& s);
std::unique_ptr<OcShape> read_mesh(rust::Str path, uint32_t merge_limit);
void                     write_iges(const OcShapeList& shapes, rust::Slice<const rust::String> names, rust::Slice<const double> colours, rust::Str path,
                                    rust::Str system, rust::Str version, bool trimmed);
void write_iges_assembly(const OcShapeList& shapes, rust::Slice<const rust::String> names, rust::Slice<const double> colours, rust::Slice<const uint32_t> part,
                         rust::Slice<const double> tf, rust::Str path, rust::Str system, rust::Str version);
// Shape `i`'s name and colour from the FFI lists (null colour: none).
std::pair<std::string, const double*> name_colour(rust::Slice<const rust::String> names, rust::Slice<const double> colours, size_t i);
void write_parasolid(const OcShapeList& shapes, rust::Slice<const rust::String> names, rust::Slice<const double> colours, rust::Str path, bool binary,
                     rust::Str version, rust::Str application);
// The bare binary (little-endian, as Windows writers such as Cadenas PARTsolutions write it): the reader's tests.
void write_parasolid_bare(const OcShapeList& shapes, rust::Str path, rust::Str version, rust::Str application);
void write_parasolid_assembly(const OcShapeList& parts, rust::Slice<const rust::String> names, rust::Slice<const double> colours, rust::Str root_name,
                              rust::Slice<const uint32_t> inst_part, rust::Slice<const double> transforms, rust::Str path, rust::Str version,
                              rust::Str application);
std::unique_ptr<OcShape> read_parasolid(rust::Str path);
StepImport               read_parasolid_parts(rust::Str path);
StepTree                 read_parasolid_tree(rust::Str path);
StepImport               read_rhino_parts_ffi(rust::Str path);
StepImport               read_native_parts_ffi(rust::Str path);
StepImport               read_native_parts_config_ffi(rust::Str path, int32_t config);
rust::Vec<AsmNodeF>      read_native_tree_ffi(rust::Str path, rust::Str dir);
rust::Vec<rust::String>  extract_zip_ffi(rust::Str zip, rust::Str dir);
StepImport               read_sat_parts_ffi(rust::Str path);
StepImport               read_jt_parts_ffi(rust::Str path);
void                     write_acis(const OcShapeList& shapes, rust::Str path);
void     write_rhino(const OcShapeList& shapes, rust::Slice<const rust::String> names, rust::Str path, uint32_t version);
uint32_t rhino_valid_breps(rust::Str path);
void     write_jt(const OcShapeList& shapes, rust::Slice<const rust::String> names, rust::Str path);
void     write_pvz(const OcShapeList& shapes, rust::Slice<const rust::String> names, rust::Str path);
std::unique_ptr<OcShape> read_pvz(rust::Str path);
StepImport               read_pvz_parts(rust::Str path);
StepImport               read_3mf_parts(rust::Str path);
std::unique_ptr<OcShapeList> mesh_group_parts_of(const OcShapeList& parts);
rust::Vec<PvzInstance>   read_pvz_instances(rust::Str path);
std::unique_ptr<OcShape> read_mesh_bodies(rust::Str path);
bool                     is_mesh(const OcShape& s);
std::unique_ptr<OcShape> faceted_mesh(const OcShape& s);
std::unique_ptr<OcShape> offset_mesh(const OcShape& s, double d);
bool                     has_triangulation(const OcShape& s);

// ---- HLR (hlr.cpp)
uint64_t set_hlr_exact_work(uint64_t steps);
uint64_t set_draft_work(uint64_t steps);
uint64_t set_fillet_work(uint64_t steps);
HlrOut project_hlr(const OcShape& s, P3 dir, P3 up,
                   bool exact, double deflection);

// ---- surfacing: wrap, isocline, surface fitting (surfacing.cpp)
OpOut op_wrap_faces(const OcShapeList& faces, const DevSurf& src, const DevSurf& dst,
                    rust::Slice<const double> xf, double tol);
std::unique_ptr<OcShapeList> isocline_edges(const OcShape& face, P3 dir, double angle, bool extend);
std::unique_ptr<OcShape> bspline_surface_face(const BSplineSurfF& surface, rust::Slice<const BSpline2dF> boundary, bool make_solid);
std::unique_ptr<OcShape> bspline_grid_face(const PlaneF& frame, double x0, double dx, double y0, double dy,
                                           rust::Slice<const double> z, uint32_t nx, uint32_t ny,
                                           int32_t deg_max, double tol, rust::Slice<const double> bounds);
std::unique_ptr<OcShape> bspline_grid_face3(rust::Slice<const double> xyz, uint32_t nx, uint32_t ny,
                                            rust::Slice<const double> bounds);
double face_max_deviation(const OcShape& face, rust::Slice<const double> pts);

} // namespace noshape
