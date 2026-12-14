use patterns_13_actors::exercises::*;

mod ex1 {
    use super::ex1_counter::*;
    use std::thread;

    #[test]
    fn tells_then_ask() {
        let c = Counter::spawn();
        c.incr();
        c.incr();
        c.add(10);
        c.incr();
        assert_eq!(c.get(), 13);
    }

    #[test]
    fn starts_at_zero_and_counters_are_independent() {
        let a = Counter::spawn();
        let b = Counter::spawn();
        a.add(5);
        assert_eq!(a.get(), 5);
        assert_eq!(b.get(), 0);
    }

    #[test]
    fn clones_share_one_actor_across_threads() {
        let c = Counter::spawn();
        let workers: Vec<_> = (0..4)
            .map(|_| {
                let c = c.clone();
                thread::spawn(move || {
                    for _ in 0..250 {
                        c.incr();
                    }
                    c.add(1);
                })
            })
            .collect();
        for w in workers {
            w.join().unwrap();
        }
        assert_eq!(c.get(), 1004);
    }
}

mod ex2 {
    use super::ex2_kv::*;
    use std::collections::HashMap;

    #[test]
    fn set_get_overwrite_remove() {
        let (kv, worker) = spawn();
        assert_eq!(kv.get("a"), Ok(None));
        kv.set("a", "1").unwrap();
        assert_eq!(kv.get("a"), Ok(Some("1".to_string())));
        kv.set("a", "2").unwrap();
        assert_eq!(kv.get("a"), Ok(Some("2".to_string())));
        assert_eq!(kv.remove("a"), Ok(Some("2".to_string())));
        assert_eq!(kv.remove("a"), Ok(None));
        kv.shutdown().unwrap();
        assert!(worker.join().unwrap().is_empty());
    }

    #[test]
    fn shutdown_returns_final_map_even_with_clones_alive() {
        let (kv, worker) = spawn();
        let other = kv.clone();
        kv.set("x", "10").unwrap();
        other.set("y", "20").unwrap();
        kv.set("x", "11").unwrap();
        other.shutdown().unwrap();
        let map = worker.join().unwrap();
        let expected: HashMap<String, String> = [("x", "11"), ("y", "20")]
            .into_iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        assert_eq!(map, expected);
        drop(kv);
    }

    #[test]
    fn every_method_reports_gone_after_shutdown() {
        let (kv, worker) = spawn();
        let other = kv.clone();
        kv.shutdown().unwrap();
        worker.join().unwrap();
        assert_eq!(other.set("a", "1"), Err(Gone));
        assert_eq!(other.get("a"), Err(Gone));
        assert_eq!(other.remove("a"), Err(Gone));
        assert_eq!(other.shutdown(), Err(Gone));
    }
}

mod ex3 {
    use super::ex3_queue::*;

    #[test]
    fn rejects_when_full_then_answers() {
        let q = WorkQueue::paused(2);
        let t1 = q.submit(3).unwrap();
        let t2 = q.submit(4).unwrap();
        assert_eq!(q.submit(5).err(), Some(Full(5)));
        q.start();
        assert_eq!(t1.wait(), Some(9));
        assert_eq!(t2.wait(), Some(16));
        // Both jobs have left the mailbox, so there is room again.
        let t3 = q.submit(5).unwrap();
        assert_eq!(t3.wait(), Some(25));
        assert_eq!(q.finish(), 3);
    }

    #[test]
    fn capacity_zero_rejects_while_paused() {
        let q = WorkQueue::paused(0);
        assert_eq!(q.submit(1).err(), Some(Full(1)));
        assert_eq!(q.finish(), 0);
    }

    #[test]
    fn finish_drains_queued_jobs_without_start() {
        let q = WorkQueue::paused(3);
        let tickets: Vec<Ticket> = (1..=3).map(|j| q.submit(j).unwrap()).collect();
        assert_eq!(q.finish(), 3);
        let results: Vec<_> = tickets.into_iter().map(Ticket::wait).collect();
        assert_eq!(results, [Some(1), Some(4), Some(9)]);
    }
}

mod ex4 {
    use super::ex4_supervisor::*;

    #[test]
    fn no_crash_no_restart() {
        let r = supervise(vec![1, 2, 3], 0);
        assert_eq!(
            r,
            Report {
                results: vec![2, 4, 6],
                restarts: 0,
                gave_up: false,
                skipped: vec![],
            }
        );
    }

    #[test]
    fn restarts_past_bad_jobs() {
        let r = supervise(vec![1, -2, 3, -4, 5], 5);
        assert_eq!(
            r,
            Report {
                results: vec![2, 6, 10],
                restarts: 2,
                gave_up: false,
                skipped: vec![-2, -4],
            }
        );
    }

    #[test]
    fn gives_up_when_restarts_run_out() {
        let r = supervise(vec![1, -2, 3, -4, 5], 1);
        assert_eq!(
            r,
            Report {
                results: vec![2, 6],
                restarts: 1,
                gave_up: true,
                skipped: vec![-2, -4],
            }
        );
    }

    #[test]
    fn every_job_crashes() {
        let r = supervise(vec![-1, -1, -1], 2);
        assert_eq!(r.restarts, 2);
        assert!(r.gave_up);
        assert_eq!(r.skipped, vec![-1, -1, -1]);
        assert!(r.results.is_empty());
    }

    #[test]
    fn empty_input() {
        let r = supervise(vec![], 3);
        assert_eq!(r.results, Vec::<i64>::new());
        assert_eq!(r.restarts, 0);
        assert!(!r.gave_up);
    }
}
