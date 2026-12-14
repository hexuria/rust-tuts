use advanced_02_traits_generics::exercises::*;
use std::f64::consts::PI;
use std::mem::size_of;
use std::rc::Rc;

// Exercise 1

#[test]
fn ex1_circle_uses_the_default_describe() {
    let c = Circle { r: 1.0 };
    assert_eq!(c.name(), "circle");
    assert!((c.area() - PI).abs() < 1e-12);
    assert_eq!(c.describe(), "circle with area 3.14");
    assert_eq!(Circle { r: 2.0 }.describe(), "circle with area 12.57");
}

#[test]
fn ex1_rect_overrides_describe() {
    let r = Rect { w: 2.0, h: 3.0 };
    assert_eq!(r.name(), "rect");
    assert_eq!(r.area(), 6.0);
    assert_eq!(r.describe(), "2x3 rect");
    assert_eq!(Rect { w: 1.5, h: 4.0 }.describe(), "1.5x4 rect");
}

struct Square(f64);

impl Shape for Square {
    fn area(&self) -> f64 {
        self.0 * self.0
    }
    fn name(&self) -> String {
        "square".into()
    }
}

#[test]
fn ex1_default_describe_works_for_any_implementor() {
    assert_eq!(Square(2.0).describe(), "square with area 4.00");
}

#[test]
fn ex1_total_area_of_different_types() {
    let c = Circle { r: 1.0 };
    let r = Rect { w: 2.0, h: 3.0 };
    assert!((total_area(&c, &r) - (PI + 6.0)).abs() < 1e-9);
    assert_eq!(total_area(&r, &Square(1.0)), 7.0);
}

// Exercise 2

#[test]
fn ex2_add_and_add_assign() {
    let a = Vec2 { x: 1.0, y: 2.0 };
    let mut b = Vec2 { x: 0.5, y: 0.5 };
    assert_eq!(a + b, Vec2 { x: 1.5, y: 2.5 });
    b += a;
    assert_eq!(b, Vec2 { x: 1.5, y: 2.5 });
    assert_eq!(a, Vec2 { x: 1.0, y: 2.0 }); // Copy: a is still usable
}

#[test]
fn ex2_sum_all_vectors() {
    let a = Vec2 { x: 1.0, y: 2.0 };
    let b = Vec2 { x: 1.5, y: 2.5 };
    assert_eq!(sum_all(vec![a, b, a]), Vec2 { x: 3.5, y: 6.5 });
    assert_eq!(sum_all(Vec::<Vec2>::new()), Vec2::default());
}

#[test]
fn ex2_sum_all_other_types() {
    assert_eq!(sum_all([1, 2, 3]), 6);
    assert_eq!(sum_all(1..=4u64), 10);
    assert_eq!(sum_all(vec![0.5, 0.25]), 0.75);
    assert_eq!(sum_all(std::iter::empty::<i32>()), 0);
}

// Exercise 3

#[test]
fn ex3_build_after_url() {
    let req = RequestBuilder::new()
        .header("accept", "json")
        .url("https://example.com")
        .header("x-id", "1")
        .build();
    assert_eq!(req.url, "https://example.com");
    assert_eq!(
        req.headers,
        [
            ("accept".to_string(), "json".to_string()),
            ("x-id".to_string(), "1".to_string())
        ]
    );
}

#[test]
fn ex3_no_headers_and_default() {
    let req = RequestBuilder::default().url("http://a").build();
    assert_eq!(
        req,
        Request {
            url: "http://a".into(),
            headers: vec![]
        }
    );
}

#[test]
fn ex3_state_costs_nothing() {
    assert_eq!(size_of::<std::marker::PhantomData<HasUrl>>(), 0);
    assert_eq!(
        size_of::<RequestBuilder<NoUrl>>(),
        size_of::<RequestBuilder<HasUrl>>()
    );
    // build() before url() does not compile:
    // see snippets/s09c_build_before_url.rs (E0599).
    let _ = RequestBuilder::new().header("k", "v");
}

// Exercise 4

#[test]
fn ex4_push_pop_peek_with_strings() {
    let mut s: Stack<String, 2> = Stack::new();
    assert_eq!(Stack::<String, 2>::CAPACITY, 2);
    assert!(s.is_empty());
    assert!(s.push("a".to_string()).is_ok());
    assert!(s.push("b".to_string()).is_ok());
    assert!(s.is_full());
    assert_eq!(s.push("c".to_string()), Err("c".to_string()));
    assert_eq!(s.peek().map(|x| x.as_str()), Some("b"));
    assert_eq!(s.pop().as_deref(), Some("b"));
    assert_eq!(s.len(), 1);
    assert!(!s.is_full());
    assert_eq!(s.pop().as_deref(), Some("a"));
    assert_eq!(s.pop(), None);
    assert_eq!(s.peek(), None);
    assert!(s.is_empty());
}

#[test]
fn ex4_zero_capacity_rejects_everything() {
    let mut z: Stack<u8, 0> = Stack::new();
    assert_eq!(Stack::<u8, 0>::CAPACITY, 0);
    assert!(z.is_full());
    assert_eq!(z.push(1), Err(1));
    assert_eq!(z.pop(), None);
}

#[test]
fn ex4_reuse_after_pop() {
    let mut s: Stack<i32, 3> = Stack::default();
    for i in 0..3 {
        s.push(i).unwrap();
    }
    assert_eq!(s.pop(), Some(2));
    s.push(9).unwrap();
    assert_eq!(s.peek(), Some(&9));
    assert_eq!(s.len(), 3);
}

#[test]
fn ex4_never_drops_or_leaks_values() {
    let rc = Rc::new(());
    {
        let mut s: Stack<Rc<()>, 1> = Stack::new();
        s.push(Rc::clone(&rc)).unwrap();
        let rejected = s.push(Rc::clone(&rc)).unwrap_err(); // given back, not dropped
        assert_eq!(Rc::strong_count(&rc), 3);
        drop(rejected);
        assert_eq!(Rc::strong_count(&rc), 2);
    } // the stack drops what it still holds
    assert_eq!(Rc::strong_count(&rc), 1);
}

#[test]
fn ex4_is_inline() {
    // No heap pointer: the size grows with N.
    assert!(size_of::<Stack<u64, 8>>() >= size_of::<[u64; 8]>());
}
