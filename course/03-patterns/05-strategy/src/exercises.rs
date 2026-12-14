//! Strategy exercises (lesson section 9).
//!
//! Replace every `todo!()` and run `cargo test -p patterns-05-strategy`.
//! Reference solutions: `src/solutions.rs`.

// Stubs leave fields and arguments unused until you fill them in.
#![allow(dead_code, unused_variables)]

/// Exercise 1: shipping as an enum strategy.
///
/// `Flat(cents)`, `PerKg(cents)` (charged per started kilogram, so 2500 g costs
/// 3 kg) and `FreeOver { threshold, otherwise }` (free when the subtotal is at
/// least `threshold`, else `otherwise`). Derive whatever makes it plain data.
pub mod shipping {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Shipping {
        /// Always this many cents.
        Flat(u64),
        /// This many cents per started kilogram.
        PerKg(u64),
        /// Free when the subtotal is at least `threshold`, else `otherwise` cents.
        FreeOver { threshold: u64, otherwise: u64 },
    }

    impl Shipping {
        pub fn cost(self, subtotal: u64, grams: u64) -> u64 {
            todo!()
        }
    }
}

/// Exercise 2: backoff factories with closures.
///
/// Each factory returns a strategy `impl Fn(u32) -> u64` (attempt number to
/// delay in ms).
pub mod backoff {
    /// Every attempt waits `ms`.
    pub fn fixed(ms: u64) -> impl Fn(u32) -> u64 {
        |_| todo!()
    }

    /// Attempt 0 waits `step`, attempt 1 waits `2 * step`, ...
    pub fn linear(step: u64) -> impl Fn(u32) -> u64 {
        |_| todo!()
    }

    /// A decorator over any backoff strategy: never waits more than `cap`.
    pub fn capped<B: Fn(u32) -> u64>(inner: B, cap: u64) -> impl Fn(u32) -> u64 {
        |_| todo!()
    }

    /// The delays for attempts `0..n`.
    pub fn delays(b: impl Fn(u32) -> u64, n: u32) -> Vec<u64> {
        todo!()
    }

    /// A boxed backoff strategy: one nameable type for any closure.
    pub type Backoff = Box<dyn Fn(u32) -> u64>;

    /// Two different policies in one `Vec`: `("fixed", fixed(50))` and
    /// `("capped", capped(linear(100), 250))`.
    pub fn policies() -> Vec<(&'static str, Backoff)> {
        todo!()
    }
}

/// Exercise 3: cloneable trait-object strategies.
///
/// `Chain` applies its discounts in order. Make `Chain` cloneable (ideally
/// with `#[derive(Clone)]`) without adding `Clone` as a supertrait of
/// `Discount` (not dyn compatible) and without writing a `clone_box` body in
/// every strategy: a strategy author should only need `#[derive(Clone)]`.
pub mod chain {
    // TODO: you may add a supertrait here.
    pub trait Discount {
        fn apply(&self, c: u64) -> u64;
    }

    #[derive(Clone)]
    pub struct Percent(pub u64);
    #[derive(Clone)]
    pub struct Flat(pub u64);

    impl Discount for Percent {
        fn apply(&self, c: u64) -> u64 {
            todo!()
        }
    }
    impl Discount for Flat {
        fn apply(&self, c: u64) -> u64 {
            todo!()
        }
    }

    /// Applies its discounts in order.
    pub struct Chain(pub Vec<Box<dyn Discount>>);

    // TODO: replace this impl with #[derive(Clone)] on Chain once
    // Box<dyn Discount> is Clone.
    impl Clone for Chain {
        fn clone(&self) -> Self {
            todo!()
        }
    }

    impl Chain {
        pub fn apply(&self, c: u64) -> u64 {
            todo!()
        }
    }
}

/// Exercise 4: built-in enum plus a custom escape hatch.
///
/// `Rule` is `Clone` (cheaply: `Custom` shares its closure), `Debug` prints
/// `Custom(name)` for custom rules, and `apply_parallel` evaluates a slice of
/// rules with `std::thread::scope`, one thread per rule.
pub mod rule {
    use std::fmt;
    use std::sync::Arc;

    #[derive(Clone)]
    pub enum Rule {
        None,
        Percent(u8),
        Custom {
            name: &'static str,
            f: Arc<dyn Fn(u64) -> u64 + Send + Sync>,
        },
    }

    impl Rule {
        /// Wraps a user closure, so users never see the `Arc`.
        pub fn custom(name: &'static str, f: impl Fn(u64) -> u64 + Send + Sync + 'static) -> Self {
            todo!()
        }

        pub fn apply(&self, c: u64) -> u64 {
            todo!()
        }
    }

    impl fmt::Debug for Rule {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            todo!("None, Percent(20), Custom(name)")
        }
    }

    /// Applies every rule to `cents`, one scoped thread per rule, results in
    /// rule order.
    pub fn apply_parallel(rules: &[Rule], cents: u64) -> Vec<u64> {
        todo!()
    }
}
