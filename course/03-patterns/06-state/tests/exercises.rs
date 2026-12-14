use patterns_06_state::exercises::*;

mod ex1 {
    use super::ex1_traffic_light::*;

    #[test]
    fn next_cycles() {
        assert_eq!(Light::Red.next(), Light::Green);
        assert_eq!(Light::Green.next(), Light::Yellow);
        assert_eq!(Light::Yellow.next(), Light::Red);
    }

    #[test]
    fn durations() {
        assert_eq!(Light::Red.seconds(), 30);
        assert_eq!(Light::Green.seconds(), 25);
        assert_eq!(Light::Yellow.seconds(), 5);
    }

    #[test]
    fn schedule_from_green() {
        assert_eq!(
            schedule(Light::Green, 4),
            vec![
                (Light::Green, 25),
                (Light::Yellow, 5),
                (Light::Red, 30),
                (Light::Green, 25)
            ]
        );
    }

    #[test]
    fn full_cycle_is_60_seconds() {
        let cycle: u32 = schedule(Light::Red, 3).iter().map(|&(_, t)| t).sum();
        assert_eq!(cycle, 60);
    }

    #[test]
    fn zero_steps_is_empty() {
        assert!(schedule(Light::Yellow, 0).is_empty());
    }
}

mod ex2 {
    use super::ex2_vending::*;
    use Event::*;

    #[test]
    fn happy_path() {
        let r = replay(
            State::Idle,
            &[Insert(100), Insert(50), Select { price: 120 }],
        );
        assert_eq!(r, Ok(State::Vending { change: 30 }));
    }

    #[test]
    fn exact_money_gives_zero_change() {
        let r = State::HasMoney { cents: 120 }.next(Select { price: 120 });
        assert_eq!(r, Ok(State::Vending { change: 0 }));
    }

    #[test]
    fn not_enough_money_is_rejected_with_balance_intact() {
        let r = State::HasMoney { cents: 50 }.next(Select { price: 120 });
        assert_eq!(
            r,
            Err(Rejected {
                state: State::HasMoney { cents: 50 },
                event: Select { price: 120 }
            })
        );
    }

    #[test]
    fn cancel_and_take() {
        assert_eq!(State::HasMoney { cents: 5 }.next(Cancel), Ok(State::Idle));
        assert_eq!(State::Vending { change: 5 }.next(Take), Ok(State::Idle));
    }

    #[test]
    fn invalid_events_are_rejected() {
        let cases = [
            (State::Idle, Take),
            (State::Idle, Cancel),
            (State::Idle, Select { price: 0 }),
            (State::Vending { change: 3 }, Cancel),
            (State::Vending { change: 3 }, Insert(10)),
            (State::HasMoney { cents: 3 }, Take),
        ];
        for (state, event) in cases {
            assert_eq!(
                state.clone().next(event),
                Err(Rejected { state, event }),
                "on {event:?}"
            );
        }
    }

    #[test]
    fn replay_stops_at_first_rejection() {
        let r = replay(State::Idle, &[Insert(10), Take, Insert(5)]);
        assert_eq!(
            r,
            Err(Rejected {
                state: State::HasMoney { cents: 10 },
                event: Take
            })
        );
    }

    #[test]
    fn recovering_from_rejections() {
        let mut s = State::Idle;
        for ev in [Take, Insert(200), Select { price: 150 }, Cancel, Take] {
            s = match s.next(ev) {
                Ok(next) => next,
                Err(Rejected { state, .. }) => state,
            };
        }
        assert_eq!(s, State::Idle);
    }
}

mod ex3 {
    use super::ex3_download::*;

    const URL: &str = "https://example.com/a.bin";

    #[test]
    fn start_and_chunks() {
        let mut job = Job::new(URL);
        job.on(Progress::Start);
        job.on(Progress::Chunk(400));
        job.on(Progress::Chunk(100));
        assert_eq!(
            job.state,
            Dl::Running {
                url: URL.into(),
                bytes: 500
            }
        );
    }

    #[test]
    fn error_then_retry() {
        let mut job = Job::new(URL);
        job.on(Progress::Start);
        job.on(Progress::Chunk(400));
        job.on(Progress::Error("timeout".into()));
        assert_eq!(
            job.state,
            Dl::Failed {
                url: URL.into(),
                error: "timeout".into()
            }
        );
        job.on(Progress::Chunk(1)); // ignored while failed
        job.on(Progress::Retry);
        assert_eq!(job.retries, 1);
        assert_eq!(job.state, Dl::Queued { url: URL.into() });
    }

    #[test]
    fn full_run_after_retry() {
        let mut job = Job::new(URL);
        job.on(Progress::Start);
        job.on(Progress::Error("timeout".into()));
        job.on(Progress::Retry);
        job.on(Progress::Start);
        job.on(Progress::Chunk(700));
        job.on(Progress::Chunk(300));
        job.on(Progress::Finish);
        job.on(Progress::Retry); // ignored when done
        assert_eq!(
            job.state,
            Dl::Done {
                url: URL.into(),
                bytes: 1000
            }
        );
        assert_eq!(job.retries, 1);
    }

    #[test]
    fn invalid_events_leave_state_alone() {
        let mut job = Job::new(URL);
        job.on(Progress::Chunk(5));
        job.on(Progress::Finish);
        job.on(Progress::Retry);
        job.on(Progress::Error("x".into()));
        assert_eq!(job.state, Dl::Queued { url: URL.into() });
        assert_eq!(job.retries, 0);

        job.on(Progress::Start);
        job.on(Progress::Start); // already running
        assert_eq!(
            job.state,
            Dl::Running {
                url: URL.into(),
                bytes: 0
            }
        );
    }
}

mod ex4 {
    use super::ex4_chain::*;
    use std::future::Future;
    use std::pin::Pin;
    use std::task::{Context, Waker};

    #[test]
    fn hand_written_chain() {
        assert_eq!(block_on(Chain::Start), (21, 4));
    }

    #[test]
    fn generated_chain_matches() {
        assert_eq!(block_on(chain()), block_on(Chain::Start));
    }

    #[test]
    fn block_on_counts_polls() {
        assert_eq!(block_on(Delay::new(0, 7)), (7, 1));
        assert_eq!(block_on(Delay::new(3, 7)), (7, 4));
    }

    #[test]
    #[should_panic(expected = "polled after completion")]
    fn polling_a_finished_chain_panics() {
        let mut c = Chain::Start;
        let mut cx = Context::from_waker(Waker::noop());
        while Pin::new(&mut c).poll(&mut cx).is_pending() {}
        let _ = Pin::new(&mut c).poll(&mut cx);
    }
}
