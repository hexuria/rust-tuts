use patterns_08_observer::exercises::*;

mod ex1 {
    use super::ex1_emitter::*;
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    #[test]
    fn total_and_count() {
        let total = Rc::new(Cell::new(0));
        let count = Rc::new(Cell::new(0));
        let mut e = Emitter::new();

        let t = Rc::clone(&total);
        e.on(move |x| t.set(t.get() + x));
        let c = Rc::clone(&count);
        e.on(move |_| c.set(c.get() + 1));

        let shared: &Emitter = &e; // emit works through a shared reference
        for x in [1, 2, 3] {
            shared.emit(x);
        }
        assert_eq!(total.get(), 6);
        assert_eq!(count.get(), 3);
        assert_eq!(Rc::strong_count(&total), 2); // one handle here, one in the closure
    }

    #[test]
    fn registration_order() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let mut e = Emitter::new();
        for name in ["a", "b", "c"] {
            let l = Rc::clone(&log);
            e.on(move |x| l.borrow_mut().push(format!("{name}{x}")));
        }
        e.emit(1);
        e.emit(2);
        assert_eq!(*log.borrow(), ["a1", "b1", "c1", "a2", "b2", "c2"]);
    }

    #[test]
    fn no_handlers_is_fine() {
        Emitter::new().emit(7);
    }
}

mod ex2 {
    use super::ex2_weak::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    #[test]
    fn notify_drop_prune() {
        let mut s = Subject::default();
        let a = Rc::new(RefCell::new(Sum::default()));
        let b = Rc::new(RefCell::new(Sum::default()));
        s.attach(&a);
        s.attach(&b);

        assert_eq!(s.emit(10), 2);
        assert_eq!(b.borrow().0, 10);
        drop(b);
        assert_eq!(s.len(), 2); // not pruned until the next emit
        assert_eq!(s.emit(5), 1);
        assert_eq!(s.len(), 1);
        assert_eq!(a.borrow().0, 15);
        assert_eq!(Rc::weak_count(&a), 1);
    }

    #[test]
    fn subject_does_not_keep_observers_alive() {
        let mut s = Subject::default();
        let a = Rc::new(RefCell::new(Sum::default()));
        s.attach(&a);
        assert_eq!(Rc::strong_count(&a), 1);
        drop(a);
        assert_eq!(s.emit(1), 0);
        assert!(s.is_empty());
    }

    #[test]
    fn temporary_observer_is_pruned_at_once() {
        let mut s = Subject::default();
        s.attach(&Rc::new(RefCell::new(Sum::default())));
        assert_eq!(s.emit(3), 0);
        assert_eq!(s.len(), 0);
    }

    #[test]
    fn same_observer_twice() {
        let mut s = Subject::default();
        let a = Rc::new(RefCell::new(Sum::default()));
        s.attach(&a);
        s.attach(&a);
        assert_eq!(s.emit(4), 2);
        assert_eq!(a.borrow().0, 8);
    }
}

mod ex3 {
    use super::ex3_tokens::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    fn logger(log: &Rc<RefCell<Vec<String>>>, name: &'static str) -> impl FnMut(&str) + 'static {
        let l = Rc::clone(log);
        move |e| l.borrow_mut().push(format!("{name}:{e}"))
    }

    #[test]
    fn order_and_unsubscribe() {
        let log = Rc::new(RefCell::new(Vec::<String>::new()));
        let mut bus = Bus::new();
        let first = bus.subscribe(logger(&log, "first"));
        let _second = bus.subscribe(logger(&log, "second"));

        bus.publish("a");
        drop(first);
        bus.publish("b");

        assert_eq!(*log.borrow(), ["first:a", "second:a", "second:b"]);
        assert_eq!(bus.len(), 1);
    }

    #[test]
    fn dropping_the_second_keeps_the_first() {
        let log = Rc::new(RefCell::new(Vec::<String>::new()));
        let mut bus = Bus::new();
        let _first = bus.subscribe(logger(&log, "first"));
        let second = bus.subscribe(logger(&log, "second"));
        drop(second);
        bus.publish("x");
        assert_eq!(*log.borrow(), ["first:x"]);
    }

    #[test]
    fn token_outlives_bus() {
        let log = Rc::new(RefCell::new(Vec::<String>::new()));
        let mut bus = Bus::new();
        let token = bus.subscribe(logger(&log, "only"));
        bus.publish("a");
        drop(bus); // the token outlives the bus
        drop(token); // upgrade fails, nothing happens
        assert_eq!(*log.borrow(), ["only:a"]);
        assert_eq!(Rc::strong_count(&log), 1); // the closure was freed with the bus
    }

    #[test]
    fn ids_are_not_reused_after_unsubscribe() {
        let log = Rc::new(RefCell::new(Vec::<String>::new()));
        let mut bus = Bus::new();
        let a = bus.subscribe(logger(&log, "a"));
        drop(a);
        let _b = bus.subscribe(logger(&log, "b"));
        let _c = bus.subscribe(logger(&log, "c"));
        bus.publish("e");
        assert_eq!(*log.borrow(), ["b:e", "c:e"]);
        assert_eq!(bus.len(), 2);
    }
}

mod ex4 {
    use super::ex4_reentrant::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    #[derive(Debug, Clone, PartialEq)]
    enum Ev {
        Ping(u32),
        Hello,
    }

    #[test]
    fn reentrant_emit_is_queued() {
        let bus = Bus::new();
        let log = Rc::new(RefCell::new(Vec::new()));
        bus.subscribe(|bus: &Bus<Ev>, e: &Ev| {
            if let Ev::Ping(n) = e
                && *n > 0
            {
                bus.emit(Ev::Ping(n - 1)); // re-entrant emit: queued
            }
        });
        let l = Rc::clone(&log);
        bus.subscribe(move |_: &Bus<Ev>, e: &Ev| l.borrow_mut().push(e.clone()));

        bus.emit(Ev::Ping(2));
        assert_eq!(*log.borrow(), [Ev::Ping(2), Ev::Ping(1), Ev::Ping(0)]);
        assert!(!bus.is_dispatching());
    }

    #[test]
    fn breadth_first_order() {
        // Handler 1 emits a follow-up; handler 2 logs. Breadth-first means handler 2
        // sees the original event before the follow-up.
        let bus = Bus::new();
        let log = Rc::new(RefCell::new(Vec::new()));
        let l1 = Rc::clone(&log);
        bus.subscribe(move |bus: &Bus<u32>, e: &u32| {
            l1.borrow_mut().push(format!("h1 {e}"));
            if *e == 1 {
                bus.emit(2);
            }
        });
        let l2 = Rc::clone(&log);
        bus.subscribe(move |_: &Bus<u32>, e: &u32| l2.borrow_mut().push(format!("h2 {e}")));
        bus.emit(1);
        assert_eq!(*log.borrow(), ["h1 1", "h2 1", "h1 2", "h2 2"]);
    }

    #[test]
    fn subscribe_during_dispatch_starts_next_event() {
        let bus = Bus::new();
        let late = Rc::new(RefCell::new(0));
        let late2 = Rc::clone(&late);
        bus.subscribe(move |bus: &Bus<Ev>, e: &Ev| {
            if *e == Ev::Hello && *late2.borrow() == 0 {
                *late2.borrow_mut() = 1;
                let l3 = Rc::clone(&late2);
                bus.subscribe(move |_: &Bus<Ev>, _: &Ev| *l3.borrow_mut() += 10);
            }
        });

        bus.emit(Ev::Hello); // late handler added, but not called for this event
        assert_eq!(*late.borrow(), 1);
        bus.emit(Ev::Hello); // now it runs once
        assert_eq!(*late.borrow(), 11);
        assert!(!bus.is_dispatching());
    }

    #[test]
    fn deep_chain_does_not_recurse() {
        // 10_000 nested emits would overflow the stack if emit recursed.
        let bus = Bus::new();
        let count = Rc::new(RefCell::new(0u32));
        let c = Rc::clone(&count);
        bus.subscribe(move |bus: &Bus<u32>, e: &u32| {
            *c.borrow_mut() += 1;
            if *e > 0 {
                bus.emit(e - 1);
            }
        });
        bus.emit(10_000);
        assert_eq!(*count.borrow(), 10_001);
    }
}
