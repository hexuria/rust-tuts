use advanced_05_smart_pointers::exercises::*;

mod ex1 {
    use super::ex1_drop_log::*;
    use std::cell::RefCell;

    #[test]
    fn guard_logs_on_drop() {
        let log = RefCell::new(Vec::new());
        let g = Guard::new("x", &log);
        assert!(log.borrow().is_empty());
        drop(g);
        assert_eq!(*log.borrow(), ["x"]);
    }

    #[test]
    fn prediction_matches_the_real_drop_order() {
        let log = RefCell::new(Vec::new());
        {
            let _a = Guard::new("a", &log);
            let _ = Guard::new("b", &log);
            let _c = Guard::new("c", &log);
            log.borrow_mut().push("end of block");
        }
        assert_eq!(*log.borrow(), ["b", "end of block", "c", "a"]);
        assert_eq!(predicted_log(), *log.borrow());
    }

    #[test]
    fn moved_guard_drops_with_its_new_owner() {
        let log = RefCell::new(Vec::new());
        let keep;
        {
            let g = Guard::new("moved", &log);
            let _other = Guard::new("other", &log);
            keep = g;
        }
        assert_eq!(*log.borrow(), ["other"]);
        drop(keep);
        assert_eq!(*log.borrow(), ["other", "moved"]);
    }
}

mod ex2 {
    use super::ex2_stack::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    #[test]
    fn push_pop_peek() {
        let mut s = Stack::new();
        assert!(s.is_empty());
        assert_eq!(s.pop(), None);
        assert_eq!(s.peek(), None);
        s.push(1);
        s.push(2);
        s.push(3);
        assert_eq!(s.len(), 3);
        assert_eq!(s.peek(), Some(&3));
        assert_eq!(s.pop(), Some(3));
        assert_eq!(s.pop(), Some(2));
        assert_eq!(s.len(), 1);
        assert!(!s.is_empty());
        assert_eq!(s.pop(), Some(1));
        assert_eq!(s.pop(), None);
        assert!(s.is_empty());
        assert_eq!(s.len(), 0);
    }

    #[test]
    fn iter_goes_top_down_and_does_not_consume() {
        let mut s = Stack::new();
        for w in ["a", "b", "c"] {
            s.push(w.to_string());
        }
        let seen: Vec<&String> = s.iter().collect();
        assert_eq!(seen, ["c", "b", "a"]);
        assert_eq!(s.len(), 3);
        assert_eq!(Stack::<u8>::new().iter().next(), None);
    }

    #[test]
    fn dropping_a_million_elements_does_not_overflow() {
        // Test threads have a small stack, so a recursive drop would overflow here.
        let mut big = Stack::new();
        for i in 0..1_000_000 {
            big.push(i);
        }
        assert_eq!(big.len(), 1_000_000);
        drop(big);
    }

    #[test]
    fn values_are_dropped_exactly_once() {
        let counter = Rc::new(RefCell::new(0));
        struct D(Rc<RefCell<u32>>);
        impl Drop for D {
            fn drop(&mut self) {
                *self.0.borrow_mut() += 1;
            }
        }
        let mut s = Stack::new();
        for _ in 0..5 {
            s.push(D(Rc::clone(&counter)));
        }
        drop(s.pop());
        assert_eq!(*counter.borrow(), 1);
        drop(s);
        assert_eq!(*counter.borrow(), 5);
    }
}

mod ex3 {
    use super::ex3_tree::*;
    use std::rc::Rc;

    #[test]
    fn path_walks_up_to_the_root() {
        let root = new_node("root");
        let src = new_node("src");
        let main_rs = new_node("main.rs");
        add_child(&root, Rc::clone(&src));
        add_child(&src, Rc::clone(&main_rs));

        assert_eq!(path_to_root(&main_rs), ["main.rs", "src", "root"]);
        assert_eq!(path_to_root(&root), ["root"]);
        assert_eq!(root.borrow().children.len(), 1);
        assert_eq!(root.borrow().children[0].borrow().name, "src");
    }

    #[test]
    fn only_downward_edges_are_strong() {
        let root = new_node("root");
        let src = new_node("src");
        let main_rs = new_node("main.rs");
        add_child(&root, Rc::clone(&src));
        add_child(&src, Rc::clone(&main_rs));

        assert_eq!(Rc::strong_count(&root), 1); // children hold only Weak refs upward
        assert_eq!(Rc::weak_count(&root), 1);
        assert_eq!(Rc::strong_count(&src), 2); // our handle and root's children
    }

    #[test]
    fn dropping_the_root_frees_it() {
        let root = new_node("root");
        let src = new_node("src");
        let main_rs = new_node("main.rs");
        add_child(&root, Rc::clone(&src));
        add_child(&src, Rc::clone(&main_rs));

        let weak_root = Rc::downgrade(&root);
        drop(root);
        assert!(weak_root.upgrade().is_none()); // no cycle, so the root really was freed
        assert_eq!(path_to_root(&main_rs), ["main.rs", "src"]); // src alive via our handle
        assert_eq!(Rc::strong_count(&src), 1);
    }
}

mod ex4 {
    use super::ex4_memo::*;

    #[test]
    fn small_values() {
        let f = Fib::new();
        assert_eq!(f.get(0), 0);
        assert_eq!(f.get(1), 1);
        assert_eq!(f.computed(), 0);
        assert_eq!(f.get(10), 55);
        assert_eq!(f.computed(), 9); // n = 2..=10
    }

    #[test]
    fn each_value_computed_once() {
        let f = Fib::new();
        assert_eq!(f.get(90), 2_880_067_194_370_816_120);
        assert_eq!(f.computed(), 89); // n = 2..=90, each computed exactly once
        assert_eq!(f.get(90), 2_880_067_194_370_816_120);
        assert_eq!(f.get(50), 12_586_269_025);
        assert_eq!(f.computed(), 89); // pure cache hits
    }

    #[test]
    fn works_through_a_shared_reference() {
        let f = Fib::new();
        let a = &f;
        let b = &f;
        assert_eq!(a.get(20) + b.get(21), b.get(22));
        assert_eq!(f.computed(), 21); // n = 2..=22
    }
}
