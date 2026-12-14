//! Reference solutions for lesson 12, Testing and documentation.
//!
//! Same API as `src/exercises.rs`. Run the tests against these with
//! `cargo test -p basics-12-testing --features solutions`, which also runs the
//! doctests below.

use std::cell::Cell;
use std::time::Duration;

/// Exercise 1: an integer as a Roman numeral.
pub fn to_roman(n: u32) -> Option<String> {
    if n == 0 || n > 3999 {
        return None;
    }
    const TABLE: [(u32, &str); 13] = [
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ];
    let mut rest = n;
    let mut out = String::new();
    for (value, symbol) in TABLE {
        while rest >= value {
            out.push_str(symbol);
            rest -= value;
        }
    }
    Some(out)
}

/// Exercise 2: split `total` into `parts` shares that differ by at most one.
pub fn split_evenly(total: u32, parts: u32) -> Vec<u32> {
    assert!(parts > 0, "parts must be greater than zero");
    let share = total / parts;
    let extra = total % parts;
    (0..parts)
        .map(|i| if i < extra { share + 1 } else { share })
        .collect()
}

/// Exercise 3: turn a title into a URL slug.
///
/// ASCII letters and digits are kept (letters lowercased). Every run of other
/// characters becomes a single `-`, and the slug never starts or ends with `-`.
///
/// # Examples
///
/// ```
/// use basics_12_testing::exercises::slugify;
///
/// assert_eq!(slugify("Hello, World!"), "hello-world");
/// assert_eq!(slugify("  Rust 2024 -- edition "), "rust-2024-edition");
/// assert_eq!(slugify("?!"), "");
/// ```
pub fn slugify(title: &str) -> String {
    let mut slug = String::new();
    let mut pending_dash = false;
    for c in title.chars() {
        if c.is_ascii_alphanumeric() {
            if pending_dash && !slug.is_empty() {
                slug.push('-');
            }
            pending_dash = false;
            slug.push(c.to_ascii_lowercase());
        } else {
            pending_dash = true;
        }
    }
    slug
}

/// Exercise 4: why [`parse_duration`] rejected its input.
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

/// Exercise 4: parse `"1h30m"`, `"45s"` or `"2h0m5s"` into a [`Duration`].
pub fn parse_duration(s: &str) -> Result<Duration, DurationError> {
    if s.is_empty() {
        return Err(DurationError::Empty);
    }
    let mut total: u64 = 0;
    let mut digits = String::new();
    let mut last_rank = 0; // 0 = nothing yet, then h = 1, m = 2, s = 3
    for c in s.chars() {
        if c.is_ascii_digit() {
            digits.push(c);
            continue;
        }
        let (rank, unit_secs) = match c {
            'h' => (1, 3600),
            'm' => (2, 60),
            's' => (3, 1),
            other => return Err(DurationError::UnknownUnit(other)),
        };
        if digits.is_empty() {
            return Err(DurationError::MissingNumber);
        }
        if rank <= last_rank {
            return Err(DurationError::OutOfOrder);
        }
        last_rank = rank;
        let n: u64 = digits.parse().map_err(|_| DurationError::Overflow)?;
        digits.clear();
        total = n
            .checked_mul(unit_secs)
            .and_then(|secs| total.checked_add(secs))
            .ok_or(DurationError::Overflow)?;
    }
    if !digits.is_empty() {
        return Err(DurationError::MissingUnit);
    }
    Ok(Duration::from_secs(total))
}

/// Exercise 5: a clock that reports seconds since some starting point.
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

/// Exercise 5: a fake clock for tests. It only moves when told to.
pub struct FakeClock {
    now: Cell<u64>,
}

impl FakeClock {
    /// A fake clock that reads `start`.
    pub fn new(start: u64) -> FakeClock {
        FakeClock {
            now: Cell::new(start),
        }
    }

    /// Moves the clock forward by `secs`. Takes `&self`, thanks to `Cell`.
    pub fn advance(&self, secs: u64) {
        self.now.set(self.now.get() + secs);
    }
}

impl Clock for FakeClock {
    fn now(&self) -> u64 {
        self.now.get()
    }
}

/// Exercise 5: a session that expires after `timeout` idle seconds.
pub struct Session<C: Clock> {
    clock: C,
    timeout: u64,
    last_active: u64,
}

impl<C: Clock> Session<C> {
    /// A new session, active as of now.
    pub fn new(clock: C, timeout: u64) -> Session<C> {
        let last_active = clock.now();
        Session {
            clock,
            timeout,
            last_active,
        }
    }

    /// Seconds since the last activity.
    fn idle(&self) -> u64 {
        self.clock.now().saturating_sub(self.last_active)
    }

    /// True once `timeout` seconds or more have passed since the last activity.
    pub fn is_expired(&self) -> bool {
        self.idle() >= self.timeout
    }

    /// Seconds left before the session expires (0 once expired).
    pub fn remaining(&self) -> u64 {
        self.timeout.saturating_sub(self.idle())
    }

    /// Records activity. Returns `false`, and changes nothing, if the session
    /// has already expired.
    pub fn touch(&mut self) -> bool {
        if self.is_expired() {
            return false;
        }
        self.last_active = self.clock.now();
        true
    }
}
