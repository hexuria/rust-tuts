//! Exercises for the State machines lesson (README section 9).
//!
//! Replace each `todo!()` and run `cargo test -p patterns-06-state`.
//! Reference solutions: `src/solutions.rs`
//! (`cargo test -p patterns-06-state --features solutions`).
#![allow(unused_variables, unused_mut)]

/// Exercise 1 [Level 1]: traffic light.
///
/// Implement `Light::next` (Red to Green to Yellow to Red), `Light::seconds`
/// (Red 30, Green 25, Yellow 5) and `schedule`, which returns each state visited
/// with its duration, starting with `start`. Use no wildcard arms.
pub mod ex1_traffic_light {
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum Light {
        Red,
        Green,
        Yellow,
    }

    impl Light {
        /// Red to Green to Yellow to Red. No wildcard arms.
        pub fn next(self) -> Light {
            todo!()
        }

        /// How long the light stays on: Red 30, Green 25, Yellow 5.
        pub fn seconds(&self) -> u32 {
            todo!()
        }
    }

    /// Each state visited, with its duration, starting with `start`.
    /// `schedule(Light::Green, 4)` is Green 25, Yellow 5, Red 30, Green 25.
    pub fn schedule(start: Light, steps: usize) -> Vec<(Light, u32)> {
        todo!()
    }
}

/// Exercise 2 [Level 2]: vending machine with rejected events.
///
/// Rules: inserting money from `Idle` or `HasMoney` adds to the balance; selecting
/// with enough money goes to `Vending` with the change; selecting without enough
/// money is rejected; `Cancel` from `HasMoney` returns to `Idle`; `Take` from
/// `Vending` returns to `Idle`. Everything else is rejected, and `Rejected` gives
/// the unchanged state back.
pub mod ex2_vending {
    #[derive(Debug, Clone, PartialEq)]
    pub enum State {
        Idle,
        HasMoney { cents: u32 },
        Vending { change: u32 },
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum Event {
        Insert(u32),
        Select { price: u32 },
        Take,
        Cancel,
    }

    /// A rejected event, with the unchanged state handed back.
    #[derive(Debug, PartialEq)]
    pub struct Rejected {
        pub state: State,
        pub event: Event,
    }

    impl State {
        /// One transition. Invalid events give the state back inside `Rejected`.
        pub fn next(self, ev: Event) -> Result<State, Rejected> {
            todo!()
        }
    }

    /// Replay a script from `start` with `try_fold`, stopping at the first rejected event.
    pub fn replay(start: State, script: &[Event]) -> Result<State, Rejected> {
        todo!()
    }
}

/// Exercise 3 [Level 3]: download job through `&mut self`.
///
/// `Start` moves `Queued` to `Running` at 0 bytes, `Chunk` adds bytes while
/// `Running`, `Finish` moves `Running` to `Done`, `Error` moves `Running` to
/// `Failed`, `Retry` moves `Failed` back to `Queued` and increments `retries`.
/// Other combinations leave the state alone. Move the `url` between states,
/// never clone it.
pub mod ex3_download {
    #[derive(Debug, Default, PartialEq)]
    pub enum Dl {
        Queued {
            url: String,
        },
        Running {
            url: String,
            bytes: u64,
        },
        Done {
            url: String,
            bytes: u64,
        },
        Failed {
            url: String,
            error: String,
        },
        /// A placeholder for `mem::take`; only visible if a transition panics.
        #[default]
        Poisoned,
    }

    #[derive(Debug)]
    pub enum Progress {
        Start,
        Chunk(u64),
        Finish,
        Error(String),
        Retry,
    }

    #[derive(Debug)]
    pub struct Job {
        pub state: Dl,
        pub retries: u32,
    }

    impl Job {
        /// A queued job with no retries yet.
        pub fn new(url: &str) -> Job {
            Job {
                state: Dl::Queued {
                    url: url.to_string(),
                },
                retries: 0,
            }
        }

        /// Apply one progress event. The `url` is moved between states, never cloned.
        pub fn on(&mut self, p: Progress) {
            todo!()
        }
    }
}

/// Exercise 4 [Level 4]: a hand-written future with two awaits in sequence.
///
/// `Delay` is given. Implement `Future for Chain` so that it behaves like
/// `chain()`, implement `chain()` itself, and a counting `block_on` built on
/// `Waker::noop()`. Both must produce the same output in the same number of
/// polls, and a finished `Chain` must panic if polled again.
pub mod ex4_chain {
    use std::future::Future;
    use std::pin::Pin;
    use std::task::{Context, Poll};

    /// Leaf future: `Pending` `remaining` times (waking itself each time), then `Ready(value)`.
    pub struct Delay {
        remaining: u32,
        value: u32,
    }

    impl Delay {
        pub fn new(remaining: u32, value: u32) -> Self {
            Delay { remaining, value }
        }
    }

    impl Future for Delay {
        type Output = u32;
        fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u32> {
            if self.remaining == 0 {
                Poll::Ready(self.value)
            } else {
                self.remaining -= 1;
                cx.waker().wake_by_ref();
                Poll::Pending
            }
        }
    }

    /// The state machine of `chain()`, written by hand.
    pub enum Chain {
        Start,
        First { fut: Delay },
        Second { a: u32, fut: Delay },
        Done,
    }

    impl Future for Chain {
        type Output = u32;
        /// Loop over `mem::replace(&mut *self, Chain::Done)`; on `Pending`, put the
        /// variant back and return. Panic with "Chain polled after completion" in `Done`.
        fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u32> {
            todo!()
        }
    }

    /// `let a = Delay::new(2, 3).await; let b = Delay::new(1, a + 4).await; a * b`
    pub async fn chain() -> u32 {
        todo!()
    }

    /// Busy-poll `fut` to completion with `Waker::noop()`.
    /// Returns the output and how many times `poll` was called.
    pub fn block_on<F: Future>(fut: F) -> (F::Output, u32) {
        todo!()
    }
}
