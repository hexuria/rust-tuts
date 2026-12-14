//! Section 9: testing code that depends on the outside world, through a trait.

use std::time::{SystemTime, UNIX_EPOCH};

/// Something that knows the time of day.
pub trait Clock {
    /// Hours since midnight, 0 to 23.
    fn hour(&self) -> u32;
}

/// The real clock, in UTC.
pub struct SystemClock;

impl Clock for SystemClock {
    fn hour(&self) -> u32 {
        let secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        ((secs / 3600) % 24) as u32
    }
}

/// A greeting for the current time of day.
pub fn greeting(clock: &impl Clock) -> &'static str {
    match clock.hour() {
        5..=11 => "Good morning",
        12..=17 => "Good afternoon",
        _ => "Good evening",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fake clock: always the hour we give it.
    struct FixedClock(u32);

    impl Clock for FixedClock {
        fn hour(&self) -> u32 {
            self.0
        }
    }

    #[test]
    fn greeting_follows_the_hour() {
        assert_eq!(greeting(&FixedClock(5)), "Good morning");
        assert_eq!(greeting(&FixedClock(11)), "Good morning");
        assert_eq!(greeting(&FixedClock(12)), "Good afternoon");
        assert_eq!(greeting(&FixedClock(18)), "Good evening");
        assert_eq!(greeting(&FixedClock(0)), "Good evening");
    }

    #[test]
    fn system_clock_gives_a_valid_hour() {
        assert!(SystemClock.hour() < 24);
    }
}
