//! A single-threaded async executor driven by the host's ticks: the
//! counterpart of `Citizen.CreateThread`, `Citizen.Wait` and
//! `Citizen.SetTimeout`.
//!
//! - [`spawn`] starts a task on the next tick, like `CreateThread`.
//! - [`spawn_now`] runs a task at once until its first `await` that waits,
//!   like `CreateThreadNow`.
//! - [`wait`] resumes after the given milliseconds of game time, at the
//!   earliest on the next tick; `wait(0)` and [`next_tick`] wait one tick.
//!
//! Tasks are polled at the end of each call the host makes into the script
//! (tick, event, function reference), so a task woken by an event handler
//! continues before control goes back to the host.

use std::cell::{Cell, RefCell};
use std::cmp::Ordering;
use std::collections::{BinaryHeap, VecDeque};
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};

type BoxFuture = Pin<Box<dyn Future<Output = ()>>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct TaskId {
    index: u32,
    generation: u32,
}

struct Slot {
    generation: u32,
    /// `None` while the slot is free or while the task is being polled.
    future: Option<BoxFuture>,
    live: bool,
    queued: bool,
    aborted: bool,
    /// Ends the task's handle if the task is lost to a panic.
    join: Option<Rc<dyn Finish>>,
}

#[derive(Default)]
struct Executor {
    slots: Vec<Slot>,
    free: Vec<u32>,
    ready: VecDeque<TaskId>,
    next_tick: Vec<TaskId>,
    /// The tasks being polled, innermost last: polling a task can poll
    /// another one (`spawn_now`, or a call into the script that it makes).
    polling: Vec<TaskId>,
    timers: BinaryHeap<TimerEntry>,
    timer_seq: u64,
}

thread_local! {
    static EXECUTOR: RefCell<Executor> = RefCell::new(Executor::default());
    static NOW: Cell<Option<i64>> = const { Cell::new(None) };
    static LAST_NOW: Cell<i64> = const { Cell::new(0) };
}

#[cfg(not(target_arch = "wasm32"))]
thread_local! {
    static TEST_CLOCK: Cell<i64> = const { Cell::new(0) };
}

impl Executor {
    fn insert(&mut self, future: BoxFuture, join: Rc<dyn Finish>) -> TaskId {
        let index = match self.free.pop() {
            Some(index) => index,
            None => {
                self.slots.push(Slot {
                    generation: 0,
                    future: None,
                    live: false,
                    queued: false,
                    aborted: false,
                    join: None,
                });
                (self.slots.len() - 1) as u32
            }
        };

        let slot = &mut self.slots[index as usize];
        slot.generation = slot.generation.wrapping_add(1);
        slot.future = Some(future);
        slot.live = true;
        slot.queued = false;
        slot.aborted = false;
        slot.join = Some(join);

        TaskId {
            index,
            generation: slot.generation,
        }
    }

    fn slot(&mut self, id: TaskId) -> Option<&mut Slot> {
        self.slots
            .get_mut(id.index as usize)
            .filter(|slot| slot.live && slot.generation == id.generation)
    }

    /// Frees the slot of a task; gives back its handle's state.
    fn release(&mut self, id: TaskId) -> Option<Rc<dyn Finish>> {
        let slot = self.slot(id)?;
        slot.live = false;
        slot.future = None;
        let join = slot.join.take();
        self.free.push(id.index);
        join
    }

    /// Whether `id` is the task being polled.
    fn is_current(&self, id: TaskId) -> bool {
        self.polling.last() == Some(&id)
    }

    fn schedule(&mut self, id: TaskId) {
        let deferred = self.is_current(id);

        let Some(slot) = self.slot(id) else { return };
        if slot.queued {
            return;
        }
        slot.queued = true;

        // A task that wakes itself while it runs yields: it continues on the
        // next tick, so a busy loop cannot hold the host.
        if deferred {
            self.next_tick.push(id);
        } else {
            self.ready.push_back(id);
        }
    }
}

struct TaskWaker(TaskId);

impl Wake for TaskWaker {
    fn wake(self: Arc<Self>) {
        self.wake_by_ref();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        let id = self.0;
        // try_with: a waker may outlive the thread's executor; try_borrow_mut:
        // a wake from inside the executor's own bookkeeping is retried by the
        // poll that follows it.
        let _ = EXECUTOR.try_with(|executor| {
            if let Ok(mut executor) = executor.try_borrow_mut() {
                executor.schedule(id);
            }
        });
    }
}

/// Polls one task.
fn poll_task(id: TaskId) {
    let future = EXECUTOR.with(|executor| {
        let mut executor = executor.borrow_mut();
        let slot = executor.slot(id)?;
        slot.queued = false;
        slot.future.take()
    });

    let Some(mut future) = future else { return };

    let depth = EXECUTOR.with(|executor| {
        let mut executor = executor.borrow_mut();
        executor.polling.push(id);
        executor.polling.len() - 1
    });
    let waker = Waker::from(Arc::new(TaskWaker(id)));
    let result = future.as_mut().poll(&mut Context::from_waker(&waker));
    // Polls above this one that a trap cut short are lost (see
    // `abandon_polls`); they are normally all gone already.
    abandon_polls(depth + 1);
    EXECUTOR.with(|executor| executor.borrow_mut().polling.truncate(depth));

    // A finished or aborted future comes back out and is dropped after the
    // borrow ends: its destructor may wake or spawn other tasks.
    let ended = EXECUTOR.with(|executor| {
        let mut executor = executor.borrow_mut();
        let aborted = executor.slot(id).is_none_or(|slot| slot.aborted);

        if result.is_ready() || aborted {
            // The handle is already done: the task finished or was aborted.
            let join = executor.release(id);
            Some((future, join))
        } else {
            if let Some(slot) = executor.slot(id) {
                slot.future = Some(future);
            }
            None
        }
    });

    drop(ended);
}

/// How many polls are running, for [`abandon_polls`].
pub(crate) fn poll_depth() -> usize {
    EXECUTOR
        .try_with(|executor| {
            executor
                .try_borrow()
                .map_or(0, |executor| executor.polling.len())
        })
        .unwrap_or(0)
}

/// Gives up the polls from `depth` up, which a trap cut short: their
/// futures went with the stack, so their tasks end, and awaiting their
/// handles gives `None` as for an aborted task. With `panic = "abort"` a
/// panic traps the call into the script that it happens in: the frames of
/// that call are gone, without running destructors, while the calls further
/// out go on.
pub(crate) fn abandon_polls(depth: usize) {
    let lost = EXECUTOR.try_with(|executor| {
        let Ok(mut executor) = executor.try_borrow_mut() else {
            return Vec::new();
        };
        if executor.polling.len() <= depth {
            return Vec::new();
        }
        let ids = executor.polling.split_off(depth);
        ids.into_iter()
            .filter_map(|id| executor.release(id))
            .collect()
    });

    // Finished after the borrow ends: finishing wakes the tasks that await
    // the handles.
    for join in lost.unwrap_or_default() {
        join.finish();
    }
}

/// Polls the tasks that are ready. Called at the end of every outermost
/// call into the script.
// Called by the exports of the host, which only exist on wasm.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub(crate) fn run_ready() {
    loop {
        let next = EXECUTOR.with(|executor| executor.borrow_mut().ready.pop_front());
        match next {
            Some(id) => poll_task(id),
            None => break,
        }
    }
}

/// The game time at which the script next needs a tick: 0 when it needs
/// the next one (a task deferred to it, or one that waits for a
/// connection), the deadline of its earliest timer, or infinity when nothing
/// waits for time. Events and function references still enter the script
/// at any time; the server runtime and the client bridge ask again after
/// each call.
// Called by the exports of the host, which only exist on wasm.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub(crate) fn next_tick_at() -> f64 {
    if crate::net::any_waiting() {
        return 0.0;
    }
    EXECUTOR.with(|executor| {
        let executor = executor.borrow();
        if !executor.ready.is_empty() || !executor.next_tick.is_empty() {
            0.0
        } else {
            executor
                .timers
                .peek()
                .map_or(f64::INFINITY, |entry| entry.deadline as f64)
        }
    })
}

/// Starts a tick: fires the timers that are due and moves the tasks
/// deferred to this tick to the ready queue.
// Called by the exports of the host, which only exist on wasm.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub(crate) fn tick() {
    let now = now();
    crate::net::wake_waiting();

    let due: Vec<Rc<TimerState>> = EXECUTOR.with(|executor| {
        let mut executor = executor.borrow_mut();
        let mut due = Vec::new();

        while executor
            .timers
            .peek()
            .is_some_and(|entry| entry.deadline <= now)
        {
            due.push(executor.timers.pop().unwrap().state);
        }

        let deferred = std::mem::take(&mut executor.next_tick);
        executor.ready.extend(deferred);
        due
    });

    for state in due {
        state.fired.set(true);
        if let Some(waker) = state.waker.borrow_mut().take() {
            waker.wake();
        }
    }
}

/// Clears the cached game time; called when the host enters the script.
pub(crate) fn reset_clock() {
    NOW.with(|now| now.set(None));
    crate::native::reset_frame_values();
}

/// Game time in milliseconds (`GetGameTimer`), read once per call into the
/// script.
pub fn now() -> i64 {
    if let Some(now) = NOW.with(Cell::get) {
        return now;
    }

    let now = read_clock().unwrap_or_else(|| LAST_NOW.with(Cell::get));
    LAST_NOW.with(|last| last.set(now));
    NOW.with(|cell| cell.set(Some(now)));
    now
}

/// Game time read now, not the time cached for this call into the script.
/// A wait starts from it, as `Wait` in Lua starts from the moment it is
/// called: a call that has run for a while must not end its waits early.
fn current_time() -> i64 {
    match read_clock() {
        Some(now) => {
            LAST_NOW.with(|last| last.set(now));
            NOW.with(|cell| cell.set(Some(now)));
            now
        }
        None => now(),
    }
}

#[cfg(target_arch = "wasm32")]
fn read_clock() -> Option<i64> {
    use crate::native::{NativeCall, ResultKind};

    // GET_GAME_TIMER of the server, and the game's own on a client, where
    // the server's does not exist: an unknown native returns 0.
    const SERVER_GET_GAME_TIMER: u64 = 0xa4ea0691;
    const GAME_GET_GAME_TIMER: u64 = 0x9cd27b0045628463;

    if crate::is_server() {
        NativeCall::new()
            .invoke(SERVER_GET_GAME_TIMER, ResultKind::Long)
            .ok()
            .map(|results| results.long(0))
    } else {
        NativeCall::new()
            .invoke(GAME_GET_GAME_TIMER, ResultKind::Int)
            .ok()
            .map(|results| i64::from(results.int(0)))
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn read_clock() -> Option<i64> {
    Some(TEST_CLOCK.with(Cell::get))
}

/// Sets the clock used off wasm, where there is no host, and clears the
/// cached time. For unit tests of code that waits.
#[cfg(not(target_arch = "wasm32"))]
pub fn set_test_clock(ms: i64) {
    TEST_CLOCK.with(|clock| clock.set(ms));
    reset_clock();
}

/// Runs a game tick off wasm, as the host does: the timers that are due
/// fire, and the tasks woken or deferred to this tick run. For unit tests
/// of code that waits, with [`set_test_clock`].
#[cfg(not(target_arch = "wasm32"))]
pub fn run_test_tick() {
    crate::guest::enter(tick);
}

// --- join handles --------------------------------------------------------------

struct JoinState<T> {
    result: Option<T>,
    done: bool,
    waker: Option<Waker>,
}

/// The handle's side of a task that ends without output.
trait Finish {
    /// Marks the task done with no output and wakes the one awaiting it.
    fn finish(&self);
}

impl<T> Finish for RefCell<JoinState<T>> {
    fn finish(&self) {
        // try_borrow_mut: a panic can leave the state borrowed.
        let waker = match self.try_borrow_mut() {
            Ok(mut state) if !state.done => {
                state.done = true;
                state.waker.take()
            }
            _ => None,
        };

        if let Some(waker) = waker {
            waker.wake();
        }
    }
}

/// Handle of a spawned task. Awaiting it gives the task's output, or `None`
/// if the task was aborted. Dropping the handle lets the task run on.
pub struct JoinHandle<T> {
    id: TaskId,
    state: Rc<RefCell<JoinState<T>>>,
}

impl<T> JoinHandle<T> {
    /// Stops the task: its future is dropped, at the latest when its current
    /// poll returns.
    pub fn abort(&self) {
        abort_task(self.id);
        self.state.finish();
    }

    /// Whether the task has finished or was aborted.
    pub fn is_finished(&self) -> bool {
        self.state.borrow().done
    }

    /// Takes the output if the task has already finished.
    pub(crate) fn try_take(&self) -> Option<T> {
        let mut state = self.state.borrow_mut();
        if state.done {
            state.result.take()
        } else {
            None
        }
    }
}

impl<T> Future for JoinHandle<T> {
    type Output = Option<T>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<T>> {
        let mut state = self.state.borrow_mut();

        if state.done {
            Poll::Ready(state.result.take())
        } else {
            state.waker = Some(cx.waker().clone());
            Poll::Pending
        }
    }
}

fn abort_task(id: TaskId) {
    let future = EXECUTOR.with(|executor| {
        let mut executor = executor.borrow_mut();

        if executor.is_current(id) {
            // The task aborts itself: poll_task drops it when it returns.
            if let Some(slot) = executor.slot(id) {
                slot.aborted = true;
            }
            return None;
        }

        let future = executor.slot(id).and_then(|slot| {
            slot.aborted = true;
            slot.future.take()
        });

        // A task being polled further up the stack (it spawned the one that
        // aborts it) has no future in its slot; poll_task sees `aborted`.
        if future.is_some() {
            executor.release(id);
        }
        future
    });

    drop(future);
}

fn wrap<F>(future: F) -> (BoxFuture, Rc<RefCell<JoinState<F::Output>>>)
where
    F: Future + 'static,
    F::Output: 'static,
{
    let state = Rc::new(RefCell::new(JoinState {
        result: None,
        done: false,
        waker: None,
    }));
    let task_state = state.clone();

    let task = Box::pin(async move {
        let output = future.await;

        let waker = {
            let mut state = task_state.borrow_mut();
            if state.done {
                return;
            }
            state.result = Some(output);
            state.done = true;
            state.waker.take()
        };

        if let Some(waker) = waker {
            waker.wake();
        }
    });

    (task, state)
}

/// Starts a task on the next tick, like `Citizen.CreateThread`.
pub fn spawn<F>(future: F) -> JoinHandle<F::Output>
where
    F: Future + 'static,
    F::Output: 'static,
{
    let (task, state) = wrap(future);

    let id = EXECUTOR.with(|executor| {
        let mut executor = executor.borrow_mut();
        let id = executor.insert(task, state.clone());
        executor.slot(id).unwrap().queued = true;
        executor.next_tick.push(id);
        id
    });

    JoinHandle { id, state }
}

/// Starts a task and runs it at once until it first waits, like
/// `Citizen.CreateThreadNow`.
pub fn spawn_now<F>(future: F) -> JoinHandle<F::Output>
where
    F: Future + 'static,
    F::Output: 'static,
{
    let (task, state) = wrap(future);
    let id = EXECUTOR.with(|executor| executor.borrow_mut().insert(task, state.clone()));
    poll_task(id);
    JoinHandle { id, state }
}

/// Runs `f` after `ms` milliseconds, like `Citizen.SetTimeout`. Abort the
/// handle to cancel it.
pub fn set_timeout<F, R>(ms: u32, f: F) -> JoinHandle<R>
where
    F: FnOnce() -> R + 'static,
    R: 'static,
{
    spawn_now(async move {
        wait(ms).await;
        f()
    })
}

// --- timers --------------------------------------------------------------------

struct TimerState {
    fired: Cell<bool>,
    waker: RefCell<Option<Waker>>,
}

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
struct TimerEntry {
    deadline: i64,
    seq: u64,
    state: Rc<TimerState>,
}

impl PartialEq for TimerEntry {
    fn eq(&self, other: &Self) -> bool {
        (self.deadline, self.seq) == (other.deadline, other.seq)
    }
}

impl Eq for TimerEntry {}

impl PartialOrd for TimerEntry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for TimerEntry {
    // Reversed: BinaryHeap is a max-heap and the earliest deadline must come
    // out first.
    fn cmp(&self, other: &Self) -> Ordering {
        (other.deadline, other.seq).cmp(&(self.deadline, self.seq))
    }
}

/// Future of [`wait`].
#[must_use = "a wait does nothing unless awaited"]
pub struct Wait {
    ms: u32,
    state: Option<Rc<TimerState>>,
}

impl Future for Wait {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        match &self.state {
            Some(state) if state.fired.get() => Poll::Ready(()),
            Some(state) => {
                *state.waker.borrow_mut() = Some(cx.waker().clone());
                Poll::Pending
            }
            None => {
                let state = Rc::new(TimerState {
                    fired: Cell::new(false),
                    waker: RefCell::new(Some(cx.waker().clone())),
                });
                let deadline = current_time().saturating_add(i64::from(self.ms));

                EXECUTOR.with(|executor| {
                    let mut executor = executor.borrow_mut();
                    let seq = executor.timer_seq;
                    executor.timer_seq += 1;
                    executor.timers.push(TimerEntry {
                        deadline,
                        seq,
                        state: state.clone(),
                    });
                });

                self.state = Some(state);
                Poll::Pending
            }
        }
    }
}

impl Drop for Wait {
    fn drop(&mut self) {
        // The heap entry stays until its deadline; without a waker it does
        // nothing.
        if let Some(state) = &self.state {
            state.waker.borrow_mut().take();
        }
    }
}

/// Waits `ms` milliseconds of game time, like `Citizen.Wait`. The task
/// resumes on a later tick, so `wait(0)` waits exactly one tick.
pub fn wait(ms: u32) -> Wait {
    Wait { ms, state: None }
}

/// Waits until the next tick.
pub fn next_tick() -> Wait {
    wait(0)
}

/// Number of tasks alive, for tests and diagnostics.
pub fn task_count() -> usize {
    EXECUTOR.with(|executor| executor.borrow().slots.iter().filter(|s| s.live).count())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// One tick as the host drives it.
    pub(crate) fn host_tick(clock: i64) {
        set_test_clock(clock);
        tick();
        run_ready();
    }

    #[test]
    fn spawn_runs_next_tick() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let l = log.clone();
        let handle = spawn(async move {
            l.borrow_mut().push(1);
            next_tick().await;
            l.borrow_mut().push(2);
            7
        });

        run_ready();
        assert!(log.borrow().is_empty());

        host_tick(0);
        assert_eq!(*log.borrow(), vec![1]);
        host_tick(0);
        assert_eq!(*log.borrow(), vec![1, 2]);
        assert!(handle.is_finished());

        let out = spawn_now(handle);
        assert!(out.is_finished());
        assert_eq!(task_count(), 0);
    }

    #[test]
    fn next_tick_at_follows_the_tasks() {
        set_test_clock(1000);
        assert_eq!(next_tick_at(), f64::INFINITY);

        let handle = spawn(async {
            wait(250).await;
            next_tick().await;
        });
        // Deferred to the next tick.
        assert_eq!(next_tick_at(), 0.0);
        host_tick(1000);
        // Waits for its timer.
        assert_eq!(next_tick_at(), 1250.0);
        host_tick(1250);
        // next_tick() is a timer due now: the next frame ticks.
        assert_eq!(next_tick_at(), 1250.0);
        host_tick(1260);
        assert!(handle.is_finished());
        assert_eq!(next_tick_at(), f64::INFINITY);
        assert_eq!(task_count(), 0);
    }

    #[test]
    fn spawn_now_and_waits() {
        set_test_clock(1000);
        let log = Rc::new(RefCell::new(Vec::new()));
        let l = log.clone();
        spawn_now(async move {
            l.borrow_mut().push("start");
            wait(100).await;
            l.borrow_mut().push("100");
            wait(0).await;
            l.borrow_mut().push("tick");
        });
        assert_eq!(*log.borrow(), vec!["start"]);

        host_tick(1050);
        assert_eq!(log.borrow().len(), 1);
        host_tick(1100);
        assert_eq!(*log.borrow(), vec!["start", "100"]);
        // wait(0) never completes in the tick that started it.
        host_tick(1100);
        assert_eq!(*log.borrow(), vec!["start", "100", "tick"]);
        assert_eq!(task_count(), 0);
    }

    #[test]
    fn timeout_and_abort() {
        set_test_clock(0);
        let hits = Rc::new(Cell::new(0));

        let h = hits.clone();
        let fired = set_timeout(10, move || h.set(h.get() + 1));
        let h = hits.clone();
        let cancelled = set_timeout(10, move || h.set(h.get() + 10));
        cancelled.abort();
        assert!(cancelled.is_finished());

        host_tick(10);
        assert_eq!(hits.get(), 1);
        assert!(fired.is_finished());
        assert_eq!(task_count(), 0);
    }

    #[test]
    fn join_and_self_abort() {
        set_test_clock(0);
        let inner = spawn(async { 5 });
        let outer = spawn_now(async move { inner.await.unwrap() * 2 });
        host_tick(0);
        assert!(outer.is_finished());
        assert!(spawn_now(outer).is_finished());

        // A task that aborts itself stops at its next return.
        let slot: Rc<RefCell<Option<JoinHandle<()>>>> = Rc::new(RefCell::new(None));
        let s = slot.clone();
        let reached = Rc::new(Cell::new(false));
        let r = reached.clone();
        let h = spawn(async move {
            s.borrow().as_ref().unwrap().abort();
            next_tick().await;
            r.set(true);
        });
        *slot.borrow_mut() = Some(h);
        host_tick(0);
        host_tick(0);
        assert!(!reached.get());
        slot.borrow_mut().take();
        assert_eq!(task_count(), 0);
    }

    #[test]
    fn busy_task_yields() {
        struct Spin(u32);
        impl Future for Spin {
            type Output = ();
            fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
                if self.0 == 0 {
                    return Poll::Ready(());
                }
                self.0 -= 1;
                cx.waker().wake_by_ref();
                Poll::Pending
            }
        }

        let h = spawn_now(Spin(2));
        run_ready();
        assert!(!h.is_finished());
        host_tick(0);
        host_tick(0);
        assert!(h.is_finished());
    }
}
