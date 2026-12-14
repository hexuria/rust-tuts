use advanced_03_trait_objects::exercises::*;

mod ex1 {
    use super::ex1_plugins::*;

    #[test]
    fn single_plugins() {
        assert_eq!(Upper.name(), "upper");
        assert_eq!(Upper.apply("abc".into()), "ABC");
        assert_eq!(Suffix("!").name(), "suffix");
        assert_eq!(Suffix("!").apply("hi".into()), "hi!");
        let mut c = Counter { calls: 0 };
        assert_eq!(c.name(), "counter");
        assert_eq!(c.apply("a".into()), "a#1");
        assert_eq!(c.apply("b".into()), "b#2");
        assert_eq!(c.calls, 2);
    }

    #[test]
    fn pipeline_runs_in_order_and_keeps_state() {
        let mut pipe = Pipeline::new();
        pipe.add(Upper).add(Suffix("!")).add(Counter { calls: 0 });
        assert_eq!(pipe.names(), vec!["upper", "suffix", "counter"]);
        assert_eq!(pipe.run("hi"), "HI!#1");
        assert_eq!(pipe.run("yo"), "YO!#2");
    }

    #[test]
    fn order_matters() {
        let mut pipe = Pipeline::new();
        pipe.add(Suffix("x")).add(Upper);
        assert_eq!(pipe.run("a"), "AX");
    }

    #[test]
    fn empty_pipeline_is_identity() {
        let mut pipe = Pipeline::new();
        assert!(pipe.names().is_empty());
        assert_eq!(pipe.run("same"), "same");
    }

    #[test]
    fn user_defined_plugin() {
        struct Reverse;
        impl Plugin for Reverse {
            fn name(&self) -> &str {
                "reverse"
            }
            fn apply(&mut self, input: String) -> String {
                input.chars().rev().collect()
            }
        }
        let mut pipe = Pipeline::new();
        pipe.add(Reverse).add(Upper);
        assert_eq!(pipe.run("abc"), "CBA");
        assert_eq!(pipe.names(), vec!["reverse", "upper"]);
    }
}

mod ex2 {
    use super::ex2_store::*;

    fn sample() -> MapStore {
        let mut m = MapStore::empty();
        m.0.insert("port".into(), "8080".into());
        m.0.insert("name".into(), "svc".into());
        m
    }

    #[test]
    fn empty_store_has_nothing() {
        let m = MapStore::empty();
        assert!(m.0.is_empty());
        assert_eq!(m.raw("port"), None);
        assert_eq!(m.get::<u16>("port"), None);
    }

    #[test]
    fn concrete_typed_get() {
        let m = sample();
        assert_eq!(m.get::<u16>("port"), Some(8080));
        assert_eq!(m.get::<u16>("name"), None); // does not parse
        assert_eq!(m.get::<String>("name"), Some("svc".to_string()));
        assert_eq!(m.get::<u16>("missing"), None);
    }

    #[test]
    fn trait_object_typed_get() {
        let m = sample();
        let d: &dyn Store = &m;
        assert_eq!(d.get_as::<u16>("port"), Some(8080));
        assert_eq!(d.get_as::<u16>("name"), None);
        assert_eq!(d.raw("name").as_deref(), Some("svc"));
        let boxed: Box<dyn Store> = Box::new(sample());
        assert_eq!(boxed.get_as::<u32>("port"), Some(8080));
    }

    #[test]
    fn borrowing_store_works_as_trait_object() {
        let local = String::from("42");
        let b = Borrowing(&local);
        let bd: &dyn Store = &b;
        assert_eq!(bd.get_as::<String>("any"), Some("42".to_string()));
        assert_eq!(bd.get_as::<i64>("other"), Some(42));
        assert_eq!(Borrowing::empty().raw("k").as_deref(), Some(""));
    }
}

mod ex3 {
    use super::ex3_dyn_eq::*;

    #[test]
    fn same_type_compares_values() {
        let a: Box<dyn Shape> = Box::new(Circle { r: 1.0 });
        let b: Box<dyn Shape> = Box::new(Circle { r: 1.0 });
        let c: Box<dyn Shape> = Box::new(Circle { r: 2.0 });
        assert!(*a == *b);
        assert!(*a != *c);
        assert_eq!(c.area(), 12.0);
    }

    #[test]
    fn different_types_never_equal() {
        // Same numbers, different concrete types.
        let a: Box<dyn Shape> = Box::new(Circle { r: 1.0 });
        let s: Box<dyn Shape> = Box::new(Square { side: 1.0 });
        assert!(*a != *s);
        assert!(*s != *a);
        assert!(!a.dyn_eq(&*s));
    }

    #[test]
    fn vectors_of_boxes_compare() {
        let left: Vec<Box<dyn Shape>> =
            vec![Box::new(Circle { r: 1.0 }), Box::new(Square { side: 2.0 })];
        let right: Vec<Box<dyn Shape>> =
            vec![Box::new(Circle { r: 1.0 }), Box::new(Square { side: 2.0 })];
        let swapped: Vec<Box<dyn Shape>> =
            vec![Box::new(Square { side: 2.0 }), Box::new(Circle { r: 1.0 })];
        assert_eq!(left, right);
        assert_ne!(left, swapped);
    }

    #[test]
    fn references_compare_too() {
        let c = Circle { r: 3.0 };
        let d = Circle { r: 3.0 };
        let x: &dyn Shape = &c;
        let y: &dyn Shape = &d;
        assert!(x == y);
    }
}

mod ex4 {
    use super::ex4_event_bus::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    struct UserCreated {
        name: String,
    }
    struct OrderPlaced {
        id: u32,
    }

    #[test]
    fn handlers_run_per_type_in_order() {
        let log = Rc::new(RefCell::new(Vec::<String>::new()));
        let mut bus = EventBus::new();

        let l = Rc::clone(&log);
        bus.subscribe(move |e: &UserCreated| l.borrow_mut().push(format!("welcome {}", e.name)));
        let l = Rc::clone(&log);
        bus.subscribe(move |e: &UserCreated| l.borrow_mut().push(format!("audit {}", e.name)));
        let l = Rc::clone(&log);
        bus.subscribe(move |e: &OrderPlaced| l.borrow_mut().push(format!("order {}", e.id)));

        assert_eq!(bus.publish(&UserCreated { name: "ana".into() }), 2);
        assert_eq!(bus.publish(&OrderPlaced { id: 7 }), 1);
        assert_eq!(*log.borrow(), vec!["welcome ana", "audit ana", "order 7"]);
    }

    #[test]
    fn unknown_type_runs_nothing() {
        let bus = EventBus::new();
        assert_eq!(bus.publish(&42u8), 0);
    }

    #[test]
    fn exact_type_only() {
        let hits = Rc::new(RefCell::new(0));
        let mut bus = EventBus::new();
        let h = Rc::clone(&hits);
        bus.subscribe(move |n: &u32| *h.borrow_mut() += *n);
        assert_eq!(bus.publish(&5u32), 1);
        assert_eq!(bus.publish(&5u64), 0); // u64 is a different TypeId
        assert_eq!(bus.publish(&5i32), 0);
        assert_eq!(*hits.borrow(), 5);
    }
}
