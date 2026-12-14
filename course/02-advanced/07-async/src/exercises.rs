//! Exercises for the async lesson (section 9 of `README.md`).
//!
//! Replace each `todo!()` with your solution, then run
//! `cargo test -p advanced-07-async`. Exercises 1, 3 and 4 use tokio;
//! exercise 2 is std-only. Reference solutions: `src/solutions.rs`.

use std::collections::HashMap;
use std::future::Future;
use std::pin::{Pin, pin};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};
use std::time::Duration;

// ---------------------------------------------------------------------------
// Exercise 1: Join three loads [Level 1]
// ---------------------------------------------------------------------------

/// Simulates a slow load: sleeps for `ms` milliseconds, then returns
/// `"<name> loaded"`. Provided; do not change it.
pub async fn load(name: &str, ms: u64) -> String {
    tokio::time::sleep(Duration::from_millis(ms)).await;
    format!("{name} loaded")
}

/// Loads `("user", 100)`, `("posts", 150)` and `("prefs", 200)` and returns
/// the three results in that order.
///
/// The sequential version below takes about 450 ms. Make it take about
/// 200 ms (the longest single load) without spawning:
///
/// ```ignore
/// let a = load("user", 100).await;
/// let b = load("posts", 150).await;
/// let c = load("prefs", 200).await;
/// (a, b, c)
/// ```
pub async fn load_all() -> (String, String, String) {
    todo!("poll the three loads concurrently inside this task")
}

// ---------------------------------------------------------------------------
// Exercise 2: A Countdown future on your own executor [Level 2]
// ---------------------------------------------------------------------------

/// The `block_on` executor from section 3. Provided; do not change it.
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
///
/// Its output is `(ticks, polls)`: the values it counted down through
/// (`[3, 2, 1]` for `Countdown::new(3)`) and how many times it was polled.
/// It must work with [`block_on`] and when awaited inside an async block.
/// You may change the fields.
pub struct Countdown {
    #[allow(dead_code)]
    remaining: u32,
    #[allow(dead_code)]
    polls: u32,
    #[allow(dead_code)]
    ticks: Vec<u32>,
}

impl Countdown {
    /// A countdown starting at `n`.
    pub fn new(n: u32) -> Self {
        let _ = n;
        todo!()
    }
}

impl Future for Countdown {
    type Output = (Vec<u32>, u32);

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let _ = cx;
        todo!("remember: every Pending needs a wake, or block_on parks forever")
    }
}

// ---------------------------------------------------------------------------
// Exercise 3: Make the spawned future Send [Level 3]
// ---------------------------------------------------------------------------

/// Pretends to write an audit record. Provided; do not change it.
pub async fn audit(_word: &str, _count: u32) {
    tokio::task::yield_now().await;
}

/// Counts one hit for `word` in `hits`, then calls [`audit`] with the new
/// count. The future must be `Send` so it can be passed to `tokio::spawn`.
///
/// This version fails with "future cannot be sent between threads safely".
/// Fix it without changing the mutex type:
///
/// ```ignore
/// let mut map = hits.lock().unwrap();
/// let entry = map.entry(word.clone()).or_insert(0);
/// *entry += 1;
/// audit(&word, *entry).await;
/// ```
pub async fn record(hits: Arc<Mutex<HashMap<String, u32>>>, word: String) {
    let _ = (hits, word);
    todo!()
}

// ---------------------------------------------------------------------------
// Exercise 4: Retry with a per-attempt timeout [Level 4]
// ---------------------------------------------------------------------------

/// Why [`retry`] gave up: the outcome of the last attempt.
#[derive(Debug, PartialEq)]
pub enum RetryError<E> {
    /// The last attempt did not finish within `per_try`.
    TimedOut,
    /// The last attempt returned this error.
    Failed(E),
}

/// Calls `f(1)`, `f(2)`, ... up to `f(attempts)`, bounding each attempt by
/// `per_try`. Returns the first `Ok`. If every attempt fails, returns the
/// outcome of the last one: `RetryError::Failed(e)` or `RetryError::TimedOut`.
/// The closure must be allowed to mutate captured state (for example, count
/// its calls). An attempt that times out is cancelled, not left running.
pub async fn retry<T, E, F>(attempts: u32, per_try: Duration, f: F) -> Result<T, RetryError<E>>
where
    F: AsyncFnMut(u32) -> Result<T, E>,
{
    let _ = (attempts, per_try, f);
    todo!()
}
