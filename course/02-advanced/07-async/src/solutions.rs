//! Reference solutions for the async lesson exercises (section 9 of
//! `README.md`). Same public API as `src/exercises.rs`.

use std::collections::HashMap;
use std::future::Future;
use std::pin::{Pin, pin};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};
use std::time::Duration;

// ---------------------------------------------------------------------------
// Exercise 1: Join three loads
// ---------------------------------------------------------------------------

/// Simulates a slow load: sleeps for `ms` milliseconds, then returns
/// `"<name> loaded"`.
pub async fn load(name: &str, ms: u64) -> String {
    tokio::time::sleep(Duration::from_millis(ms)).await;
    format!("{name} loaded")
}

/// Loads the three values concurrently: `join!` polls all three futures in
/// this task, so their timers run at the same time and the total is the
/// longest load (about 200 ms). Nothing is spawned, so no `Send` or
/// `'static` bounds are involved.
pub async fn load_all() -> (String, String, String) {
    tokio::join!(load("user", 100), load("posts", 150), load("prefs", 200))
}

// ---------------------------------------------------------------------------
// Exercise 2: A Countdown future on your own executor
// ---------------------------------------------------------------------------

/// The `block_on` executor from section 3.
pub fn block_on<F: Future>(fut: F) -> F::Output {
    struct ThreadWaker(Thread);
    impl Wake for ThreadWaker {
        fn wake(self: Arc<Self>) {
            self.0.unpark();
        }
    }

    let mut fut = pin!(fut);
    let waker = Waker::from(Arc::new(ThreadWaker(thread::current())));
    let mut cx = Context::from_waker(&waker);
    loop {
        match fut.as_mut().poll(&mut cx) {
            Poll::Ready(v) => return v,
            Poll::Pending => thread::park(),
        }
    }
}

/// A future that counts down from `n`, returning `Pending` once per tick.
/// Output: `(ticks, polls)`.
pub struct Countdown {
    remaining: u32,
    polls: u32,
    ticks: Vec<u32>,
}

impl Countdown {
    /// A countdown starting at `n`.
    pub fn new(n: u32) -> Self {
        Countdown {
            remaining: n,
            polls: 0,
            ticks: Vec::new(),
        }
    }
}

impl Future for Countdown {
    type Output = (Vec<u32>, u32);

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = &mut *self; // Countdown is Unpin, so DerefMut is available
        this.polls += 1;
        if this.remaining == 0 {
            return Poll::Ready((std::mem::take(&mut this.ticks), this.polls));
        }
        this.ticks.push(this.remaining);
        this.remaining -= 1;
        cx.waker().wake_by_ref(); // without this, block_on parks forever
        Poll::Pending
    }
}

// ---------------------------------------------------------------------------
// Exercise 3: Make the spawned future Send
// ---------------------------------------------------------------------------

/// Pretends to write an audit record.
pub async fn audit(_word: &str, _count: u32) {
    tokio::task::yield_now().await;
}

/// Counts one hit for `word`, then audits it. The guard's scope ends before
/// the `.await`, so the state stored there holds only `hits`, `word` and a
/// `u32`, all `Send`. (`drop(map)` would not be enough for the `Send` check.)
pub async fn record(hits: Arc<Mutex<HashMap<String, u32>>>, word: String) {
    let count = {
        let mut map = hits.lock().unwrap();
        let entry = map.entry(word.clone()).or_insert(0);
        *entry += 1;
        *entry
    }; // the MutexGuard is gone before any await
    audit(&word, count).await;
}

// ---------------------------------------------------------------------------
// Exercise 4: Retry with a per-attempt timeout
// ---------------------------------------------------------------------------

/// Why [`retry`] gave up: the outcome of the last attempt.
#[derive(Debug, PartialEq)]
pub enum RetryError<E> {
    /// The last attempt did not finish within `per_try`.
    TimedOut,
    /// The last attempt returned this error.
    Failed(E),
}

/// Retries `f` up to `attempts` times, each bounded by `per_try`.
///
/// `AsyncFnMut` lets each call's future borrow the closure mutably, so the
/// closure can mutate its captures. When the timeout fires, `timeout` drops
/// the attempt's future, so a slow attempt is cancelled.
pub async fn retry<T, E, F>(attempts: u32, per_try: Duration, mut f: F) -> Result<T, RetryError<E>>
where
    F: AsyncFnMut(u32) -> Result<T, E>,
{
    let mut last = RetryError::TimedOut;
    for attempt in 1..=attempts {
        match tokio::time::timeout(per_try, f(attempt)).await {
            Ok(Ok(v)) => return Ok(v),
            Ok(Err(e)) => last = RetryError::Failed(e),
            Err(_elapsed) => last = RetryError::TimedOut, // f's future was dropped
        }
    }
    Err(last)
}
