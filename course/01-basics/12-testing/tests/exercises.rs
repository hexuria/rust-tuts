use basics_12_testing::exercises::*;
use std::time::Duration;

// Exercise 1
#[test]
fn ex1_roman_table() {
    let cases = [
        (1, "I"),
        (3, "III"),
        (4, "IV"),
        (5, "V"),
        (9, "IX"),
        (14, "XIV"),
        (40, "XL"),
        (44, "XLIV"),
        (90, "XC"),
        (400, "CD"),
        (900, "CM"),
        (1994, "MCMXCIV"),
        (2024, "MMXXIV"),
        (3888, "MMMDCCCLXXXVIII"),
        (3999, "MMMCMXCIX"),
    ];
    for (n, expected) in cases {
        assert_eq!(to_roman(n).as_deref(), Some(expected), "to_roman({n})");
    }
}

#[test]
fn ex1_out_of_range() {
    for n in [0, 4000, u32::MAX] {
        assert_eq!(to_roman(n), None, "to_roman({n})");
    }
}

// Exercise 2
#[test]
fn ex2_even_and_uneven() {
    assert_eq!(split_evenly(9, 3), vec![3, 3, 3]);
    assert_eq!(split_evenly(10, 3), vec![4, 3, 3]);
    assert_eq!(split_evenly(11, 3), vec![4, 4, 3]);
    assert_eq!(split_evenly(2, 4), vec![1, 1, 0, 0]);
    assert_eq!(split_evenly(0, 2), vec![0, 0]);
    assert_eq!(split_evenly(7, 1), vec![7]);
}

#[test]
fn ex2_shares_add_up() {
    for total in 0..50 {
        for parts in 1..8 {
            let shares = split_evenly(total, parts);
            assert_eq!(
                shares.len(),
                parts as usize,
                "split_evenly({total}, {parts})"
            );
            assert_eq!(
                shares.iter().sum::<u32>(),
                total,
                "split_evenly({total}, {parts})"
            );
            let (max, min) = (shares.iter().max(), shares.iter().min());
            assert!(max.unwrap() - min.unwrap() <= 1, "{shares:?}");
        }
    }
}

#[test]
#[should_panic(expected = "parts must be greater than zero")]
fn ex2_zero_parts_panics() {
    split_evenly(10, 0);
}

// Exercise 3
#[test]
fn ex3_slugify_cases() {
    let cases = [
        ("Hello, World!", "hello-world"),
        ("  Rust 2024 -- edition ", "rust-2024-edition"),
        ("already-a-slug", "already-a-slug"),
        ("snake_case_name", "snake-case-name"),
        ("Crème brûlée", "cr-me-br-l-e"),
        ("?!", ""),
        ("", ""),
    ];
    for (title, expected) in cases {
        assert_eq!(slugify(title), expected, "slugify({title:?})");
    }
}

/// The doc comment directly above `pub fn slugify`, without the `///`.
fn slugify_doc_lines(src: &str) -> Vec<&str> {
    let lines: Vec<&str> = src.lines().collect();
    let at = lines
        .iter()
        .position(|l| l.trim_start().starts_with("pub fn slugify"))
        .expect("pub fn slugify not found");
    let mut doc: Vec<&str> = lines[..at]
        .iter()
        .rev()
        .take_while(|l| l.trim_start().starts_with("///"))
        .map(|l| l.trim_start().trim_start_matches("///").trim())
        .collect();
    doc.reverse();
    doc
}

#[test]
fn ex3_slugify_has_a_doctest() {
    #[cfg(feature = "solutions")]
    let src = include_str!("../src/solutions.rs");
    #[cfg(not(feature = "solutions"))]
    let src = include_str!("../src/exercises.rs");

    let doc = slugify_doc_lines(src);
    assert!(
        doc.contains(&"# Examples"),
        "add an `# Examples` heading to the doc comment of slugify"
    );
    let mut in_code = false;
    let mut found = false;
    for line in doc {
        if line.starts_with("```") {
            in_code = !in_code;
        } else if in_code && line.contains("assert_eq!") && line.contains("slugify(") {
            found = true;
        }
    }
    assert!(
        found,
        "add a code block to the doc comment of slugify with a line like `assert_eq!(slugify(..), ..)`"
    );
}

// Exercise 4
#[test]
fn ex4_valid_durations() {
    let cases = [
        ("1h30m", 5400),
        ("45s", 45),
        ("2h", 7200),
        ("90m", 5400),
        ("2h0m5s", 7205),
        ("1h1s", 3601),
        ("0s", 0),
        ("007m", 420),
    ];
    for (input, secs) in cases {
        assert_eq!(
            parse_duration(input),
            Ok(Duration::from_secs(secs)),
            "parse_duration({input:?})"
        );
    }
}

#[test]
fn ex4_errors() {
    use DurationError::*;
    let cases = [
        ("", Empty),
        ("1d", UnknownUnit('d')),
        ("1h 30m", UnknownUnit(' ')),
        ("-5s", UnknownUnit('-')),
        ("h", MissingNumber),
        ("1hm", MissingNumber),
        ("90", MissingUnit),
        ("1h30", MissingUnit),
        ("30m1h", OutOfOrder),
        ("1h1h", OutOfOrder),
        ("99999999999999999999s", Overflow),
        ("5124095576030432h", Overflow),
        ("5124095576030431h16s", Overflow),
    ];
    for (input, err) in cases {
        assert_eq!(parse_duration(input), Err(err), "parse_duration({input:?})");
    }
}

#[test]
fn ex4_largest_value() {
    // u64::MAX seconds is 5124095576030431 hours and 15 seconds.
    assert_eq!(
        parse_duration("5124095576030431h15s"),
        Ok(Duration::from_secs(u64::MAX))
    );
}

// Exercise 5
#[test]
fn ex5_fake_clock() {
    let clock = FakeClock::new(100);
    assert_eq!(clock.now(), 100);
    clock.advance(5);
    clock.advance(10);
    assert_eq!(clock.now(), 115);
}

#[test]
fn ex5_session_expires() {
    let clock = FakeClock::new(1_000);
    let session = Session::new(&clock, 60);
    assert!(!session.is_expired());
    assert_eq!(session.remaining(), 60);
    clock.advance(59);
    assert!(!session.is_expired());
    assert_eq!(session.remaining(), 1);
    clock.advance(1);
    assert!(session.is_expired());
    assert_eq!(session.remaining(), 0);
    clock.advance(1_000);
    assert_eq!(session.remaining(), 0);
}

#[test]
fn ex5_touch_extends() {
    let clock = FakeClock::new(0);
    let mut session = Session::new(&clock, 30);
    clock.advance(20);
    assert!(session.touch());
    clock.advance(20);
    assert!(
        !session.is_expired(),
        "touch at 20 should keep it alive until 50"
    );
    assert_eq!(session.remaining(), 10);
    clock.advance(10);
    assert!(session.is_expired());
}

#[test]
fn ex5_expired_stays_expired() {
    let clock = FakeClock::new(0);
    let mut session = Session::new(&clock, 30);
    clock.advance(30);
    assert!(!session.touch());
    assert!(session.is_expired());
    assert_eq!(session.remaining(), 0);
}

#[test]
fn ex5_zero_timeout() {
    let clock = FakeClock::new(7);
    let session = Session::new(&clock, 0);
    assert!(session.is_expired());
}
