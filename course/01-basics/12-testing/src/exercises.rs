//! Exercises for lesson 12, Testing and documentation.
//!
//! Replace each `todo!()` and run `cargo test -p basics-12-testing`.
//! The reference solutions are in `src/solutions.rs`.

use std::cell::Cell;
use std::time::Duration;

/// Exercise 1 (warm-up): an integer as a Roman numeral.
///
/// Return `None` for 0 and for numbers above 3999. Use the subtractive forms
/// (IV, IX, XL, XC, CD, CM): 4 is `"IV"`, 1994 is `"MCMXCIV"`, 3999 is
/// `"MMMCMXCIX"`. The tests are one table of cases.
pub fn to_roman(n: u32) -> Option<String> {
    let _ = n;
    todo!("exercise 1")
}

/// Exercise 2 (easy-medium): split `total` into `parts` shares that differ by
/// at most one, larger shares first: `split_evenly(10, 3)` is `[4, 3, 3]`.
///
/// Panic with a message containing `parts must be greater than zero` when
/// `parts` is 0. A test checks it with `#[should_panic(expected = ...)]`.
pub fn split_evenly(total: u32, parts: u32) -> Vec<u32> {
    let _ = (total, parts);
    todo!("exercise 2")
}

/// Exercise 3 (medium): turn a title into a URL slug.
///
/// Keep ASCII letters and digits (letters lowercased). Every run of other
/// characters becomes a single `-`, and the slug never starts or ends with
/// `-`. A title with no letters or digits gives an empty string.
///
/// Then document it: replace this paragraph with an `# Examples` section
/// holding a doctest that calls `slugify` inside `assert_eq!`, and run
/// `cargo test -p basics-12-testing --doc` until it passes.
pub fn slugify(title: &str) -> String {
    let _ = title;
    todo!("exercise 3")
}

/// Exercise 4: why [`parse_duration`] rejected its input. Given.
#[derive(Debug, PartialEq, Eq)]
pub enum DurationError {
    /// The input is empty.
    Empty,
    /// A character other than a digit, `h`, `m` or `s`.
    UnknownUnit(char),
    /// A unit with no digits before it, as in `"h"` or `"1hm"`.
    MissingNumber,
    /// Digits at the end with no unit after them, as in `"90"` or `"1h30"`.
    MissingUnit,
    /// Units not in the order h, m, s, or a unit used twice.
    OutOfOrder,
    /// The total does not fit in a `u64` of seconds.
    Overflow,
}

/// Exercise 4 (medium-hard): parse `"1h30m"`, `"45s"` or `"2h0m5s"` into a
/// [`Duration`].
///
/// The input is one or more groups of digits followed by a unit, `h`, `m` or
/// `s`, with the units in that order and each at most once. No spaces.
/// Check a character in this order: not a digit or unit gives `UnknownUnit`;
/// no digits before it gives `MissingNumber`; a unit out of order or repeated
/// gives `OutOfOrder`. Digits left at the end give `MissingUnit`, an empty
/// string `Empty`, and a number or total that does not fit a `u64` of
/// seconds `Overflow`.
pub fn parse_duration(s: &str) -> Result<Duration, DurationError> {
    let _ = s;
    todo!("exercise 4")
}

/// Exercise 5: a clock that reports seconds since some starting point. Given.
pub trait Clock {
    /// The current time in seconds.
    fn now(&self) -> u64;
}

/// Given: a shared reference to a clock is a clock too, so a test can keep the
/// fake and hand the session `&fake`.
impl<C: Clock + ?Sized> Clock for &C {
    fn now(&self) -> u64 {
        (**self).now()
    }
}

/// Exercise 5 (harder): a fake clock for tests. It only moves when told to.
pub struct FakeClock {
    now: Cell<u64>,
}

impl FakeClock {
    /// A fake clock that reads `start`.
    pub fn new(start: u64) -> FakeClock {
        let _ = start;
        todo!("exercise 5")
    }

    /// Moves the clock forward by `secs`. It takes `&self`, so use the `Cell`.
    pub fn advance(&self, secs: u64) {
        let _ = (secs, &self.now);
        todo!("exercise 5")
    }
}

impl Clock for FakeClock {
    fn now(&self) -> u64 {
        todo!("exercise 5")
    }
}

/// Exercise 5 (harder): a session that expires after `timeout` idle seconds.
pub struct Session<C: Clock> {
    clock: C,
    timeout: u64,
    last_active: u64,
}

impl<C: Clock> Session<C> {
    /// A new session, active as of `clock.now()`.
    pub fn new(clock: C, timeout: u64) -> Session<C> {
        let _ = (clock, timeout);
        todo!("exercise 5")
    }

    /// True once `timeout` seconds or more have passed since the last activity.
    pub fn is_expired(&self) -> bool {
        let _ = (&self.clock, self.timeout, self.last_active);
        todo!("exercise 5")
    }

    /// Seconds left before the session expires (0 once expired).
    pub fn remaining(&self) -> u64 {
        todo!("exercise 5")
    }

    /// Records activity: the session's idle time starts again from now.
    /// Returns `false`, and changes nothing, if the session has already
    /// expired; expired sessions stay expired.
    pub fn touch(&mut self) -> bool {
        todo!("exercise 5")
    }
}
