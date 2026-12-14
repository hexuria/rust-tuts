use basics_10_traits_generics::exercises::*;

// Exercise 1
#[test]
fn ex1_areas() {
    assert_eq!(Rect { w: 3.0, h: 4.0 }.area(), 12.0);
    assert!((Circle { r: 1.0 }.area() - std::f64::consts::PI).abs() < 1e-12);
    assert_eq!(Square { side: 2.0 }.area(), 4.0);
}

#[test]
fn ex1_names() {
    assert_eq!(Rect { w: 1.0, h: 1.0 }.name(), "rectangle");
    assert_eq!(Circle { r: 1.0 }.name(), "circle");
    assert_eq!(Square { side: 1.0 }.name(), "square");
}

#[test]
fn ex1_default_describe() {
    assert_eq!(
        Rect { w: 3.0, h: 4.0 }.describe(),
        "rectangle with area 12.00"
    );
    assert_eq!(Circle { r: 1.0 }.describe(), "circle with area 3.14");
    assert_eq!(Circle { r: 2.0 }.describe(), "circle with area 12.57");
}

#[test]
fn ex1_square_overrides_describe() {
    assert_eq!(Square { side: 2.0 }.describe(), "square of side 2");
    assert_eq!(Square { side: 1.5 }.describe(), "square of side 1.5");
}

#[test]
fn ex1_works_through_a_generic_bound() {
    fn total<S: Shape>(shapes: &[S]) -> f64 {
        shapes.iter().map(|s| s.area()).sum()
    }
    let rects = [Rect { w: 1.0, h: 2.0 }, Rect { w: 3.0, h: 4.0 }];
    assert_eq!(total(&rects), 14.0);
}

// Exercise 2
#[test]
fn ex2_positive() {
    assert_eq!(Money { cents: 1234 }.to_string(), "$12.34");
    assert_eq!(Money { cents: 100 }.to_string(), "$1.00");
    assert_eq!(Money { cents: 7 }.to_string(), "$0.07");
    assert_eq!(Money { cents: 123456 }.to_string(), "$1234.56");
}

#[test]
fn ex2_zero_and_negative() {
    assert_eq!(Money { cents: 0 }.to_string(), "$0.00");
    assert_eq!(Money { cents: -5 }.to_string(), "-$0.05");
    assert_eq!(Money { cents: -250 }.to_string(), "-$2.50");
}

#[test]
fn ex2_extremes_do_not_panic() {
    assert_eq!(
        Money { cents: i64::MIN }.to_string(),
        "-$92233720368547758.08"
    );
    assert_eq!(
        Money { cents: i64::MAX }.to_string(),
        "$92233720368547758.07"
    );
}

#[test]
fn ex2_in_format_strings() {
    let m = Money { cents: 999 };
    assert_eq!(format!("total: {m}"), "total: $9.99");
}

// Exercise 3
#[test]
fn ex3_new_and_swap() {
    let p = Pair::new(1, 2);
    assert_eq!(p, Pair { x: 1, y: 2 });
    assert_eq!(p.swap(), Pair { x: 2, y: 1 });
}

#[test]
fn ex3_new_and_swap_need_no_bounds() {
    // Vec<i32> is not Display, yet new and swap are available.
    let p = Pair::new(vec![1], vec![2, 3]).swap();
    assert_eq!(p.x, vec![2, 3]);
    assert_eq!(p.y, vec![1]);
}

#[test]
fn ex3_cmp_display() {
    assert_eq!(Pair::new(7, 3).cmp_display(), "largest member is x = 7");
    assert_eq!(Pair::new(2, 9).cmp_display(), "largest member is y = 9");
    assert_eq!(Pair::new(4, 4).cmp_display(), "largest member is x = 4");
    assert_eq!(
        Pair::new("apple", "pear").cmp_display(),
        "largest member is y = pear"
    );
    assert_eq!(
        Pair::new(1.5, 0.5).cmp_display(),
        "largest member is x = 1.5"
    );
}

// Exercise 4
#[test]
fn ex4_six() {
    let v: Vec<u64> = Collatz::new(6).collect();
    assert_eq!(v, vec![6, 3, 10, 5, 16, 8, 4, 2, 1]);
}

#[test]
fn ex4_one_and_zero() {
    assert_eq!(Collatz::new(1).collect::<Vec<_>>(), vec![1]);
    assert_eq!(Collatz::new(0).count(), 0);
}

#[test]
fn ex4_stays_finished() {
    let mut c = Collatz::new(2);
    assert_eq!(c.next(), Some(2));
    assert_eq!(c.next(), Some(1));
    assert_eq!(c.next(), None);
    assert_eq!(c.next(), None);
}

#[test]
fn ex4_adapters_come_for_free() {
    assert_eq!(Collatz::new(27).count(), 112);
    assert_eq!(Collatz::new(27).max(), Some(9232));
    let odd_terms = Collatz::new(6).filter(|n| n % 2 == 1).count();
    assert_eq!(odd_terms, 3); // 3, 5, 1
}

#[test]
fn ex4_overflow_ends_the_sequence() {
    assert_eq!(Collatz::new(u64::MAX).collect::<Vec<_>>(), vec![u64::MAX]);
}

// Exercise 5
#[test]
fn ex5_longest_word_first_on_tie() {
    let words = ["hi", "hello", "world"];
    assert_eq!(max_by_key(&words, |s| s.len()), Some(&"hello"));
}

#[test]
fn ex5_empty() {
    let empty: [i32; 0] = [];
    assert_eq!(max_by_key(&empty, |n| *n), None);
}

#[test]
fn ex5_negative_keys_and_structs() {
    #[derive(Debug, PartialEq)]
    struct City {
        name: &'static str,
        temp: i32,
    }
    let cities = [
        City {
            name: "Oslo",
            temp: -3,
        },
        City {
            name: "Nuuk",
            temp: -8,
        },
        City {
            name: "Riga",
            temp: -1,
        },
    ];
    let warmest = max_by_key(&cities, |c| c.temp).unwrap();
    assert_eq!(warmest.name, "Riga");
    let coldest = max_by_key(&cities, |c| -c.temp).unwrap();
    assert_eq!(coldest.name, "Nuuk");
}

#[test]
fn ex5_key_can_borrow_or_own() {
    let names = vec![String::from("bob"), String::from("Al"), String::from("bob")];
    // owned key
    assert_eq!(max_by_key(&names, |s| s.to_lowercase()), Some(&names[0]));
    // the result points at the first maximum, not a later equal one
    let first = max_by_key(&names, |s| s.len()).unwrap();
    assert!(std::ptr::eq(first, &names[0]));
}
