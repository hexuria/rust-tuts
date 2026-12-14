//! Reference solutions for the State machines exercises (README section 9).
//! `cargo test -p patterns-06-state --features solutions` runs the tests against them.

/// Exercise 1: traffic light.
pub mod ex1_traffic_light {
    /// The three lights, in the order Red, Green, Yellow.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum Light {
        Red,
        Green,
        Yellow,
    }

    impl Light {
        /// Red to Green to Yellow to Red. No wildcard arms.
        pub fn next(self) -> Light {
            match self {
                Light::Red => Light::Green,
                Light::Green => Light::Yellow,
                Light::Yellow => Light::Red,
            }
        }

        /// How long the light stays on: Red 30, Green 25, Yellow 5.
        pub fn seconds(&self) -> u32 {
            match self {
                Light::Red => 30,
                Light::Green => 25,
                Light::Yellow => 5,
            }
        }
    }

    /// Each state visited, with its duration, starting with `start`.
    pub fn schedule(start: Light, steps: usize) -> Vec<(Light, u32)> {
        std::iter::successors(Some(start), |l| Some(l.next()))
            .take(steps)
            .map(|l| (l, l.seconds()))
            .collect()
    }
}

/// Exercise 2: vending machine with rejected events.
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
            match (self, ev) {
                (State::Idle, Event::Insert(c)) => Ok(State::HasMoney { cents: c }),
                (State::HasMoney { cents }, Event::Insert(c)) => {
                    Ok(State::HasMoney { cents: cents + c })
                }
                (State::HasMoney { cents }, Event::Select { price }) if cents >= price => {
                    Ok(State::Vending {
                        change: cents - price,
                    })
                }
                (State::HasMoney { .. }, Event::Cancel) => Ok(State::Idle),
                (State::Vending { .. }, Event::Take) => Ok(State::Idle),
                (state, event) => Err(Rejected { state, event }),
            }
        }
    }

    /// Replay a script from `start` with `try_fold`, stopping at the first rejected event.
    pub fn replay(start: State, script: &[Event]) -> Result<State, Rejected> {
        script.iter().copied().try_fold(start, State::next)
    }
}

/// Exercise 3: download job through `&mut self`.
pub mod ex3_download {
    use std::mem;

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
        /// Only visible if a transition panics (the `mem::take` placeholder).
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
            self.state = match (mem::take(&mut self.state), p) {
                (Dl::Queued { url }, Progress::Start) => Dl::Running { url, bytes: 0 },
                (Dl::Running { url, bytes }, Progress::Chunk(n)) => Dl::Running {
                    url,
                    bytes: bytes + n,
                },
                (Dl::Running { url, bytes }, Progress::Finish) => Dl::Done { url, bytes },
                (Dl::Running { url, .. }, Progress::Error(error)) => Dl::Failed { url, error },
                (Dl::Failed { url, .. }, Progress::Retry) => {
                    self.retries += 1;
                    Dl::Queued { url }
                }
                (unchanged, _) => unchanged,
            };
        }
    }
}

/// Exercise 4: a hand-written future with two awaits in sequence.
pub mod ex4_chain {
    use std::future::Future;
    use std::mem;
    use std::pin::{Pin, pin};
    use std::task::{Context, Poll, Waker};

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
        fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u32> {
            loop {
                match mem::replace(&mut *self, Chain::Done) {
                    Chain::Start => {
                        *self = Chain::First {
                            fut: Delay::new(2, 3),
                        }
                    }
                    Chain::First { mut fut } => match Pin::new(&mut fut).poll(cx) {
                        Poll::Ready(a) => {
                            *self = Chain::Second {
                                a,
                                fut: Delay::new(1, a + 4),
                            }
                        }
                        Poll::Pending => {
                            *self = Chain::First { fut };
                            return Poll::Pending;
                        }
                    },
                    Chain::Second { a, mut fut } => match Pin::new(&mut fut).poll(cx) {
                        Poll::Ready(b) => return Poll::Ready(a * b),
                        Poll::Pending => {
                            *self = Chain::Second { a, fut };
                            return Poll::Pending;
                        }
                    },
                    Chain::Done => panic!("Chain polled after completion"),
                }
            }
        }
    }

    /// The compiler-generated version, for comparison.
    pub async fn chain() -> u32 {
        let a = Delay::new(2, 3).await;
        let b = Delay::new(1, a + 4).await;
        a * b
    }

    /// Busy-poll `fut` to completion with `Waker::noop()`.
    /// Returns the output and how many times `poll` was called.
    pub fn block_on<F: Future>(fut: F) -> (F::Output, u32) {
        let mut fut = pin!(fut);
        let mut cx = Context::from_waker(Waker::noop());
        let mut polls = 0;
        loop {
            polls += 1;
            if let Poll::Ready(v) = fut.as_mut().poll(&mut cx) {
                return (v, polls);
            }
        }
    }
}
