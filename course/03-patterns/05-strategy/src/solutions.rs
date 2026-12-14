//! Reference solutions for the Strategy exercises (lesson section 9).
//!
//! Same public API as `src/exercises.rs`. Run the tests against this file with
//! `cargo test -p patterns-05-strategy --features solutions`.

/// Exercise 1: shipping as an enum strategy.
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
            match self {
                Shipping::Flat(c) => c,
                Shipping::PerKg(c) => c * grams.div_ceil(1000),
                Shipping::FreeOver {
                    threshold,
                    otherwise,
                } => {
                    if subtotal >= threshold {
                        0
                    } else {
                        otherwise
                    }
                }
            }
        }
    }
}

/// Exercise 2: backoff factories with closures.
pub mod backoff {
    /// Every attempt waits `ms`.
    pub fn fixed(ms: u64) -> impl Fn(u32) -> u64 {
        move |_| ms
    }

    /// Attempt 0 waits `step`, attempt 1 waits `2 * step`, ...
    pub fn linear(step: u64) -> impl Fn(u32) -> u64 {
        move |n| step * (u64::from(n) + 1)
    }

    /// A decorator over any backoff strategy: never waits more than `cap`.
    pub fn capped<B: Fn(u32) -> u64>(inner: B, cap: u64) -> impl Fn(u32) -> u64 {
        move |n| inner(n).min(cap)
    }

    /// The delays for attempts `0..n`.
    pub fn delays(b: impl Fn(u32) -> u64, n: u32) -> Vec<u64> {
        (0..n).map(b).collect()
    }

    /// A boxed backoff strategy: one nameable type for any closure.
    pub type Backoff = Box<dyn Fn(u32) -> u64>;

    /// Two different policies in one `Vec`: `("fixed", fixed(50))` and
    /// `("capped", capped(linear(100), 250))`.
    pub fn policies() -> Vec<(&'static str, Backoff)> {
        // Different closure types: one nameable type means boxing.
        vec![
            ("fixed", Box::new(fixed(50))),
            ("capped", Box::new(capped(linear(100), 250))),
        ]
    }
}

/// Exercise 3: cloneable trait-object strategies.
pub mod chain {
    /// Helper supertrait: a dyn-compatible way to clone a strategy.
    pub trait DiscountClone {
        fn clone_box(&self) -> Box<dyn Discount>;
    }

    // Written once, covers every cloneable strategy.
    impl<T: Discount + Clone + 'static> DiscountClone for T {
        fn clone_box(&self) -> Box<dyn Discount> {
            Box::new(self.clone())
        }
    }

    pub trait Discount: DiscountClone {
        fn apply(&self, c: u64) -> u64;
    }

    impl Clone for Box<dyn Discount> {
        fn clone(&self) -> Self {
            (**self).clone_box()
        }
    }

    #[derive(Clone)]
    pub struct Percent(pub u64);
    #[derive(Clone)]
    pub struct Flat(pub u64);

    impl Discount for Percent {
        fn apply(&self, c: u64) -> u64 {
            c - c * self.0 / 100
        }
    }
    impl Discount for Flat {
        fn apply(&self, c: u64) -> u64 {
            c.saturating_sub(self.0)
        }
    }

    /// Applies its discounts in order.
    #[derive(Clone)]
    pub struct Chain(pub Vec<Box<dyn Discount>>);

    impl Chain {
        pub fn apply(&self, c: u64) -> u64 {
            self.0.iter().fold(c, |acc, d| d.apply(acc))
        }
    }
}

/// Exercise 4: built-in enum plus a custom escape hatch.
pub mod rule {
    use std::fmt;
    use std::sync::Arc;
    use std::thread;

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
            Rule::Custom {
                name,
                f: Arc::new(f),
            }
        }

        pub fn apply(&self, c: u64) -> u64 {
            match self {
                Rule::None => c,
                Rule::Percent(p) => c - c * u64::from(*p) / 100,
                Rule::Custom { f, .. } => f(c),
            }
        }
    }

    impl fmt::Debug for Rule {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match self {
                Rule::None => f.write_str("None"),
                Rule::Percent(p) => f.debug_tuple("Percent").field(p).finish(),
                Rule::Custom { name, .. } => write!(f, "Custom({name})"),
            }
        }
    }

    /// Applies every rule to `cents`, one scoped thread per rule, results in
    /// rule order.
    pub fn apply_parallel(rules: &[Rule], cents: u64) -> Vec<u64> {
        thread::scope(|s| {
            let handles: Vec<_> = rules
                .iter()
                .map(|r| s.spawn(move || r.apply(cents)))
                .collect();
            handles.into_iter().map(|h| h.join().unwrap()).collect()
        })
    }
}
