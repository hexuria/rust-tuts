//! Exercises for the Builder lesson (README section 9).
//!
//! Replace each `todo!()` with your solution, then run
//! `cargo test -p patterns-02-builder`.
//! The reference solutions are in `src/solutions.rs`
//! (`cargo test -p patterns-02-builder --features solutions`).
//!
//! The types and signatures are given so the tests can call them. The target
//! types have public fields so the tests can inspect them; the builders keep
//! theirs private. You may change the private fields of a builder.

#![allow(unused_variables, dead_code, unused_imports, unused_mut)]

// ---------------------------------------------------------------------------
// Exercise 1 [Level 1]: kill the telescoping constructors
// ---------------------------------------------------------------------------

/// A `Pizza` has a required `size`, a list of toppings (default empty) and an
/// `extra_cheese` flag (default false). Write an owned `PizzaBuilder` with
/// `new(size)`, `topping(&str)` (appends), `extra_cheese()` and
/// `build(self) -> Pizza`.
pub mod pizza {
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum Size {
        Small,
        Large,
    }

    #[derive(Debug, PartialEq)]
    pub struct Pizza {
        pub size: Size,
        pub toppings: Vec<String>,
        pub extra_cheese: bool,
    }

    #[must_use]
    pub struct PizzaBuilder {
        size: Size,
        toppings: Vec<String>,
        extra_cheese: bool,
    }

    impl PizzaBuilder {
        pub fn new(size: Size) -> Self {
            todo!("Exercise 1: PizzaBuilder::new")
        }

        /// Appends a topping.
        pub fn topping(mut self, t: &str) -> Self {
            todo!("Exercise 1: topping")
        }

        pub fn extra_cheese(mut self) -> Self {
            todo!("Exercise 1: extra_cheese")
        }

        pub fn build(self) -> Pizza {
            todo!("Exercise 1: build")
        }
    }
}

// ---------------------------------------------------------------------------
// Exercise 2 [Level 2]: a reusable borrowed query builder
// ---------------------------------------------------------------------------

/// A borrowed `QueryBuilder` for a tiny SQL-like string:
/// `new(table)`, `filter(&mut self, cond)` (conditions joined with `AND`),
/// `limit(&mut self, n)` and `build(&self) -> String`, which can be called
/// more than once on the same builder.
pub mod query {
    pub struct QueryBuilder {
        table: String,
        filters: Vec<String>,
        limit: Option<usize>,
    }

    impl QueryBuilder {
        pub fn new(table: impl Into<String>) -> Self {
            todo!("Exercise 2: QueryBuilder::new")
        }

        /// Adds a condition; conditions are joined with `AND`.
        pub fn filter(&mut self, cond: impl Into<String>) -> &mut Self {
            todo!("Exercise 2: filter")
        }

        pub fn limit(&mut self, n: usize) -> &mut Self {
            todo!("Exercise 2: limit")
        }

        /// `SELECT * FROM <table>`, then ` WHERE a AND b ...` only if there are
        /// filters, then ` LIMIT n` only if a limit was set.
        pub fn build(&self) -> String {
            todo!("Exercise 2: build")
        }
    }
}

// ---------------------------------------------------------------------------
// Exercise 3 [Level 3]: a validating builder with ergonomic setters
// ---------------------------------------------------------------------------

/// An owned `RetryPolicyBuilder` with `new(name: impl Into<String>)`, setters
/// for the numbers, `retry_on(impl IntoIterator<Item = u16>)`, and
/// `build(self) -> Result<RetryPolicy, PolicyError>`.
pub mod retry {
    use std::fmt;

    #[derive(Debug, PartialEq)]
    pub struct RetryPolicy {
        pub name: String,
        pub max_attempts: u32,
        pub base_delay_ms: u64,
        pub max_delay_ms: u64,
        pub retry_on: Vec<u16>,
    }

    #[derive(Debug, PartialEq)]
    pub enum PolicyError {
        EmptyName,
        ZeroAttempts,
        DelayOrder { base: u64, max: u64 },
    }

    /// Messages (the tests check them):
    /// - `EmptyName`: `policy name must not be empty`
    /// - `ZeroAttempts`: `max_attempts must be at least 1`
    /// - `DelayOrder { base, max }`: `base delay {base}ms exceeds max delay {max}ms`
    impl fmt::Display for PolicyError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            todo!("Exercise 3: Display for PolicyError")
        }
    }

    impl std::error::Error for PolicyError {}

    /// Defaults: 3 attempts, 100 ms base delay, 10 000 ms max delay, retry on
    /// 503. `build` checks, in order: empty (or all-whitespace) name, zero
    /// attempts, base delay greater than max delay (on the effective values,
    /// so an explicit base of 20 000 with the default max fails).
    #[derive(Debug, Clone, Default)]
    #[must_use]
    pub struct RetryPolicyBuilder {
        name: String,
        max_attempts: Option<u32>,
        base_delay_ms: Option<u64>,
        max_delay_ms: Option<u64>,
        retry_on: Option<Vec<u16>>,
    }

    impl RetryPolicyBuilder {
        pub fn new(name: impl Into<String>) -> Self {
            todo!("Exercise 3: RetryPolicyBuilder::new")
        }

        pub fn max_attempts(mut self, n: u32) -> Self {
            todo!("Exercise 3: max_attempts")
        }

        pub fn base_delay_ms(mut self, ms: u64) -> Self {
            todo!("Exercise 3: base_delay_ms")
        }

        pub fn max_delay_ms(mut self, ms: u64) -> Self {
            todo!("Exercise 3: max_delay_ms")
        }

        /// Replaces the list of status codes to retry on.
        pub fn retry_on(mut self, codes: impl IntoIterator<Item = u16>) -> Self {
            todo!("Exercise 3: retry_on")
        }

        pub fn build(self) -> Result<RetryPolicy, PolicyError> {
            todo!("Exercise 3: validate and build")
        }
    }
}

// ---------------------------------------------------------------------------
// Exercise 4 [Level 4]: a fixture builder with a `&mut self` terminal
// ---------------------------------------------------------------------------

/// An `OrderFixture` with borrowed setters (`customer`, `item` which appends,
/// `paid`) and a terminal `build(&mut self) -> Order` that gives every order a
/// fresh id (1, 2, 3, ...) from a counter inside the fixture.
pub mod fixture {
    #[derive(Debug, Clone, PartialEq)]
    pub struct Order {
        pub id: u32,
        pub customer: String,
        pub items: Vec<(String, u32)>,
        pub paid: bool,
        pub total_cents: u32,
    }

    /// Unpaid and a total of at least 1000 cents.
    pub fn needs_invoice(o: &Order) -> bool {
        todo!("Exercise 4: needs_invoice")
    }

    /// Defaults: customer `"test-customer"`, one `("widget", 500)` item if
    /// none were added, unpaid.
    pub struct OrderFixture {
        next_id: u32,
        customer: String,
        items: Vec<(String, u32)>,
        paid: bool,
    }

    impl OrderFixture {
        pub fn new() -> Self {
            todo!("Exercise 4: OrderFixture::new")
        }

        pub fn customer(&mut self, c: impl Into<String>) -> &mut Self {
            todo!("Exercise 4: customer")
        }

        /// Appends an item.
        pub fn item(&mut self, name: impl Into<String>, cents: u32) -> &mut Self {
            todo!("Exercise 4: item")
        }

        pub fn paid(&mut self, p: bool) -> &mut Self {
            todo!("Exercise 4: paid")
        }

        /// Hands out the next id and builds an `Order` from the current
        /// configuration, leaving the configuration as it is.
        pub fn build(&mut self) -> Order {
            todo!("Exercise 4: build")
        }
    }

    impl Default for OrderFixture {
        fn default() -> Self {
            todo!("Exercise 4: same as OrderFixture::new")
        }
    }
}
