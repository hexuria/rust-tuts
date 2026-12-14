//! Tests for the RAII exercises. They fail on the stubs and pass on the
//! reference solutions:
//! `cargo test -p patterns-04-raii` / `cargo test -p patterns-04-raii --features solutions`.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::panic::{self, AssertUnwindSafe};

use patterns_04_raii::exercises::*;

// Exercise 1

#[test]
fn ex1_nested_scopes() {
    let count = Cell::new(0);
    {
        let _a = active::Active::enter(&count);
        assert_eq!(count.get(), 1);
        {
            let _b = active::Active::enter(&count);
            assert_eq!(count.get(), 2);
        }
        assert_eq!(count.get(), 1);
    }
    assert_eq!(count.get(), 0);
}

#[test]
fn ex1_early_return_and_normal_return() {
    let count = Cell::new(0);
    assert_eq!(active::handle(&count, true), 1);
    assert_eq!(count.get(), 0);
    assert_eq!(active::handle(&count, false), 10);
    assert_eq!(count.get(), 0);
}

#[test]
fn ex1_guard_inside_outer_guard() {
    let count = Cell::new(0);
    let _outer = active::Active::enter(&count);
    assert_eq!(active::handle(&count, false), 20);
    assert_eq!(count.get(), 1);
}

#[test]
fn ex1_explicit_drop() {
    let count = Cell::new(0);
    let g = active::Active::enter(&count);
    assert_eq!(count.get(), 1);
    drop(g);
    assert_eq!(count.get(), 0);
}

// Exercise 2

#[test]
fn ex2_full_run() {
    let log = RefCell::new(Vec::new());
    assert_eq!(defer::job(&log, 99), Ok(()));
    assert_eq!(
        *log.borrow(),
        ["step 1", "step 2", "step 3", "undo 2", "undo 1"]
    );
}

#[test]
fn ex2_failures() {
    let log = RefCell::new(Vec::new());
    assert_eq!(defer::job(&log, 1), Err(1));
    assert_eq!(*log.borrow(), ["step 1", "undo 1"]);

    log.borrow_mut().clear();
    assert_eq!(defer::job(&log, 2), Err(2));
    assert_eq!(*log.borrow(), ["step 1", "step 2", "undo 2", "undo 1"]);

    log.borrow_mut().clear();
    assert_eq!(defer::job(&log, 3), Err(3));
    assert_eq!(
        *log.borrow(),
        ["step 1", "step 2", "step 3", "undo 3", "undo 2", "undo 1"]
    );
}

#[test]
fn ex2_defer_runs_at_scope_end_and_cancel_disarms() {
    let ran = Cell::new(0);
    {
        let _g = defer::defer(|| ran.set(ran.get() + 1));
        assert_eq!(ran.get(), 0);
    }
    assert_eq!(ran.get(), 1);
    let g = defer::defer(|| ran.set(ran.get() + 10));
    g.cancel();
    assert_eq!(ran.get(), 1);
}

#[test]
fn ex2_defer_runs_during_unwind() {
    let ran = Cell::new(false);
    let r = panic::catch_unwind(AssertUnwindSafe(|| {
        let _g = defer::defer(|| ran.set(true));
        panic!("boom");
    }));
    assert!(r.is_err());
    assert!(ran.get());
}

// Exercise 3

fn start_map() -> HashMap<String, i32> {
    HashMap::from([("a".to_string(), 1)])
}

#[test]
fn ex3_commit_keeps_changes() {
    let mut map = start_map();
    let mut tx = map_tx::MapTx::begin(&mut map);
    tx.set("a", 2);
    tx.set("b", 3);
    tx.commit();
    assert_eq!(map, HashMap::from([("a".into(), 2), ("b".into(), 3)]));
}

#[test]
fn ex3_drop_rolls_back_including_double_set_and_new_key() {
    let mut map = start_map();
    {
        let mut tx = map_tx::MapTx::begin(&mut map);
        tx.set("a", 100);
        tx.set("a", 200);
        tx.set("c", 5);
    }
    assert_eq!(map, start_map());
}

#[test]
fn ex3_changes_are_visible_before_commit() {
    let mut map = start_map();
    let mut tx = map_tx::MapTx::begin(&mut map);
    tx.set("a", 7);
    tx.commit();
    let mut tx = map_tx::MapTx::begin(&mut map);
    tx.set("z", 9);
    drop(tx);
    assert_eq!(map, HashMap::from([("a".into(), 7)]));
}

#[test]
fn ex3_panic_rolls_back() {
    let mut map = start_map();
    let mut tx = map_tx::MapTx::begin(&mut map);
    tx.set("b", 3);
    tx.commit();
    let r = panic::catch_unwind(AssertUnwindSafe(|| {
        let mut tx = map_tx::MapTx::begin(&mut map);
        tx.set("b", -1);
        tx.set("new", 1);
        panic!("validation bug");
    }));
    assert!(r.is_err());
    assert_eq!(map, HashMap::from([("a".into(), 1), ("b".into(), 3)]));
}

// Exercise 4

fn two_conns() -> pool::Pool<String> {
    pool::Pool::new(vec![String::from("conn-1"), String::from("conn-2")])
}

#[test]
fn ex4_leases_return_on_drop() {
    let pool = two_conns();
    {
        let mut a = pool.lease().unwrap();
        let b = pool.lease().unwrap();
        assert!(pool.lease().is_none());
        assert_eq!(pool.available(), 0);
        a.push_str("+used");
        assert_eq!(*a, "conn-2+used");
        assert_eq!(&*b, "conn-1");
    }
    assert_eq!(pool.available(), 2);
}

#[test]
fn ex4_returned_objects_keep_state_and_detach_is_permanent() {
    let pool = two_conns();
    {
        let mut a = pool.lease().unwrap();
        a.push_str("+used");
    }
    let first = pool.lease().unwrap();
    assert_eq!(&*first, "conn-2+used");
    let owned: String = first.detach();
    assert_eq!(owned, "conn-2+used");
    assert_eq!(pool.available(), 1);
    let last = pool.lease().unwrap();
    assert_eq!(&*last, "conn-1");
    drop(last);
    assert_eq!(pool.available(), 1);
}

#[test]
fn ex4_empty_pool() {
    let pool: pool::Pool<u8> = pool::Pool::new(Vec::new());
    assert!(pool.lease().is_none());
    assert_eq!(pool.available(), 0);
}
