use advanced_09_unsafe_ffi::exercises::*;
use std::cell::Cell;
use std::panic::{self, AssertUnwindSafe};
use std::rc::Rc;

// Exercise 1

#[test]
fn ex1_swaps_strings() {
    let mut x = String::from("left");
    let mut y = String::from("right");
    swap_raw(&mut x, &mut y);
    assert_eq!((x.as_str(), y.as_str()), ("right", "left"));
}

#[test]
fn ex1_swaps_copy_values() {
    let (mut a, mut b) = (1, 2);
    swap_raw(&mut a, &mut b);
    assert_eq!((a, b), (2, 1));
}

#[test]
fn ex1_no_double_drop_or_leak() {
    let first = Rc::new("first");
    let second = Rc::new("second");
    let mut a = Rc::clone(&first);
    let mut b = Rc::clone(&second);
    swap_raw(&mut a, &mut b);
    assert_eq!((*a, *b), ("second", "first"));
    // Each Rc is still owned exactly twice: no clone leaked, none dropped early.
    assert_eq!(Rc::strong_count(&first), 2);
    assert_eq!(Rc::strong_count(&second), 2);
    drop((a, b));
    assert_eq!(Rc::strong_count(&first), 1);
    assert_eq!(Rc::strong_count(&second), 1);
}

#[test]
fn ex1_swaps_vectors_in_a_slice() {
    let mut v = vec![vec![1], vec![2, 2]];
    let (l, r) = v.split_at_mut(1);
    swap_raw(&mut l[0], &mut r[0]);
    assert_eq!(v, [vec![2, 2], vec![1]]);
}

// Exercise 2

#[test]
fn ex2_returns_elements_in_argument_order() {
    let mut v = vec![1, 2, 3, 4];
    let (a, b) = get_two_mut(&mut v, 3, 0);
    assert_eq!((*a, *b), (4, 1));
    std::mem::swap(a, b);
    assert_eq!(v, [4, 2, 3, 1]);
}

#[test]
fn ex2_adjacent_indices() {
    let mut v = [10, 20];
    let (a, b) = get_two_mut(&mut v, 0, 1);
    *a += 1;
    *b += 2;
    assert_eq!(v, [11, 22]);
}

#[test]
#[should_panic]
fn ex2_same_index_panics() {
    let mut w = [0u8; 2];
    let _ = get_two_mut(&mut w, 1, 1);
}

#[test]
#[should_panic]
fn ex2_out_of_bounds_panics() {
    let mut w = [0u8; 2];
    let _ = get_two_mut(&mut w, 0, 2);
}

#[test]
#[should_panic]
fn ex2_empty_slice_panics() {
    let mut w: [u8; 0] = [];
    let _ = get_two_mut(&mut w, 0, 1);
}

// Exercise 3

struct Noisy<'a>(&'a Cell<u32>);

impl Drop for Noisy<'_> {
    fn drop(&mut self) {
        self.0.set(self.0.get() + 1);
    }
}

#[test]
fn ex3_push_pop_lifo() {
    let mut v: ArrayVec<String, 3> = ArrayVec::new();
    assert!(v.is_empty());
    v.push("a".into()).unwrap();
    v.push("b".into()).unwrap();
    assert_eq!(v.len(), 2);
    assert_eq!(v.pop().as_deref(), Some("b"));
    assert_eq!(v.pop().as_deref(), Some("a"));
    assert_eq!(v.pop(), None);
    assert!(v.is_empty());
}

#[test]
fn ex3_full_returns_the_value() {
    let mut full: ArrayVec<u8, 1> = ArrayVec::new();
    full.push(1).unwrap();
    assert_eq!(full.push(2), Err(2));
    assert_eq!(full.len(), 1);
    assert_eq!(full.pop(), Some(1));
    assert_eq!(full.pop(), None);
}

#[test]
fn ex3_zero_capacity() {
    let mut v: ArrayVec<String, 0> = ArrayVec::new();
    assert_eq!(v.push("x".into()), Err("x".to_string()));
    assert_eq!(v.pop(), None);
}

#[test]
fn ex3_drops_each_live_element_once() {
    let drops = Cell::new(0);
    {
        let mut v: ArrayVec<Noisy, 4> = ArrayVec::new();
        for _ in 0..3 {
            assert!(v.push(Noisy(&drops)).is_ok());
        }
        assert_eq!(v.len(), 3);
        let popped = v.pop().unwrap();
        assert_eq!(drops.get(), 0); // moved out, not dropped yet
        drop(popped);
        assert_eq!(drops.get(), 1);
        // v drops here with 2 live elements; the 2 uninit slots are untouched
    }
    assert_eq!(drops.get(), 3);
}

#[test]
fn ex3_rejected_push_is_dropped_by_caller() {
    let drops = Cell::new(0);
    {
        let mut v: ArrayVec<Noisy, 1> = ArrayVec::default();
        assert!(v.push(Noisy(&drops)).is_ok());
        let rejected = v.push(Noisy(&drops));
        assert!(rejected.is_err());
        assert_eq!(drops.get(), 0);
    } // the rejected value and the stored one are dropped once each
    assert_eq!(drops.get(), 2);
}

// Exercise 4

#[test]
fn ex4_stops_when_closure_returns_false() {
    let mut seen = Vec::new();
    let n = for_each_until(&[1, 2, 3, 4], |x| {
        seen.push(x);
        x < 3
    });
    assert_eq!(n, 2);
    assert_eq!(seen, [1, 2, 3]);
}

#[test]
fn ex4_visits_everything_and_handles_empty() {
    let mut sum = 0;
    assert_eq!(
        for_each_until(&[5, 10, 20], |x| {
            sum += x;
            true
        }),
        3
    );
    assert_eq!(sum, 35);
    assert_eq!(for_each_until(&[], |_| true), 0);
}

#[test]
fn ex4_panic_reaches_the_caller_with_its_payload() {
    let calls = Cell::new(0);
    let r = panic::catch_unwind(AssertUnwindSafe(|| {
        for_each_until(&[1, 2, 3], |x| {
            calls.set(calls.get() + 1);
            if x == 2 {
                panic!("inside callback");
            }
            true
        })
    }));
    let payload = r.expect_err("the panic must reach the caller");
    assert_eq!(payload.downcast_ref::<&str>(), Some(&"inside callback"));
    assert_eq!(calls.get(), 2, "no element is visited after the panic");
}

#[test]
fn ex4_works_with_two_closure_types() {
    let evens = for_each_until(&[2, 4, 5, 6], |x| x % 2 == 0);
    let small = for_each_until(&[1, 2, 30], |x| x < 10);
    assert_eq!((evens, small), (2, 2));
}
