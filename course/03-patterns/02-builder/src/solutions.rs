//! Reference solutions for the Builder exercises (lesson section 9).
//!
//! Same public API as `src/exercises.rs`. Run the tests against this file with
//! `cargo test -p patterns-02-builder --features solutions`.

/// Exercise 1 [Level 1]: kill the telescoping constructors.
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

    /// Owned builder: the required size goes into `new`, the rest has defaults
    /// (no toppings, no extra cheese).
    #[must_use]
    pub struct PizzaBuilder {
        size: Size,
        toppings: Vec<String>,
        extra_cheese: bool,
    }

    impl PizzaBuilder {
        pub fn new(size: Size) -> Self {
            PizzaBuilder {
                size,
                toppings: Vec::new(),
                extra_cheese: false,
            }
        }

        /// Appends a topping.
        pub fn topping(mut self, t: &str) -> Self {
            self.toppings.push(t.to_string());
            self
        }

        pub fn extra_cheese(mut self) -> Self {
            self.extra_cheese = true;
            self
        }

        pub fn build(self) -> Pizza {
            Pizza {
                size: self.size,
                toppings: self.toppings,
                extra_cheese: self.extra_cheese,
            }
        }
    }
}

/// Exercise 2 [Level 2]: a reusable borrowed query builder.
pub mod query {
    /// Borrowed builder: setters take `&mut self`, and `build(&self)` leaves the
    /// builder intact so it can produce several variants.
    pub struct QueryBuilder {
        table: String,
        filters: Vec<String>,
        limit: Option<usize>,
    }

    impl QueryBuilder {
        pub fn new(table: impl Into<String>) -> Self {
            QueryBuilder {
                table: table.into(),
                filters: Vec::new(),
                limit: None,
            }
        }

        /// Adds a condition; conditions are joined with `AND`.
        pub fn filter(&mut self, cond: impl Into<String>) -> &mut Self {
            self.filters.push(cond.into());
            self
        }

        pub fn limit(&mut self, n: usize) -> &mut Self {
            self.limit = Some(n);
            self
        }

        /// `SELECT * FROM <table>[ WHERE a AND b ...][ LIMIT n]`.
        pub fn build(&self) -> String {
            let mut q = format!("SELECT * FROM {}", self.table);
            if !self.filters.is_empty() {
                q.push_str(" WHERE ");
                q.push_str(&self.filters.join(" AND "));
            }
            if let Some(n) = self.limit {
                q.push_str(&format!(" LIMIT {n}"));
            }
            q
        }
    }
}

/// Exercise 3 [Level 3]: a validating builder with ergonomic setters.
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

    impl fmt::Display for PolicyError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match self {
                PolicyError::EmptyName => write!(f, "policy name must not be empty"),
                PolicyError::ZeroAttempts => write!(f, "max_attempts must be at least 1"),
                PolicyError::DelayOrder { base, max } => {
                    write!(f, "base delay {base}ms exceeds max delay {max}ms")
                }
            }
        }
    }

    impl std::error::Error for PolicyError {}

    /// Defaults: 3 attempts, 100 ms base delay, 10 000 ms max delay, retry on
    /// 503. `build` checks, in order: empty (or all-whitespace) name, zero
    /// attempts, base delay greater than max delay (on the effective values).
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
            RetryPolicyBuilder {
                name: name.into(),
                ..Default::default()
            }
        }

        pub fn max_attempts(mut self, n: u32) -> Self {
            self.max_attempts = Some(n);
            self
        }

        pub fn base_delay_ms(mut self, ms: u64) -> Self {
            self.base_delay_ms = Some(ms);
            self
        }

        pub fn max_delay_ms(mut self, ms: u64) -> Self {
            self.max_delay_ms = Some(ms);
            self
        }

        /// Replaces the list of status codes to retry on.
        pub fn retry_on(mut self, codes: impl IntoIterator<Item = u16>) -> Self {
            self.retry_on = Some(codes.into_iter().collect());
            self
        }

        pub fn build(self) -> Result<RetryPolicy, PolicyError> {
            if self.name.trim().is_empty() {
                return Err(PolicyError::EmptyName);
            }
            let max_attempts = self.max_attempts.unwrap_or(3);
            let base = self.base_delay_ms.unwrap_or(100);
            let max = self.max_delay_ms.unwrap_or(10_000);
            if max_attempts == 0 {
                return Err(PolicyError::ZeroAttempts);
            }
            if base > max {
                return Err(PolicyError::DelayOrder { base, max });
            }
            Ok(RetryPolicy {
                name: self.name,
                max_attempts,
                base_delay_ms: base,
                max_delay_ms: max,
                retry_on: self.retry_on.unwrap_or_else(|| vec![503]),
            })
        }
    }
}

/// Exercise 4 [Level 4]: a fixture builder with a `&mut self` terminal.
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
        !o.paid && o.total_cents >= 1000
    }

    /// Borrowed test-data builder. Defaults: customer `"test-customer"`, one
    /// `("widget", 500)` item if none were added, unpaid. Each `build` hands
    /// out the next id (1, 2, 3, ...).
    pub struct OrderFixture {
        next_id: u32,
        customer: String,
        items: Vec<(String, u32)>,
        paid: bool,
    }

    impl OrderFixture {
        pub fn new() -> Self {
            OrderFixture {
                next_id: 1,
                customer: "test-customer".into(),
                items: Vec::new(),
                paid: false,
            }
        }

        pub fn customer(&mut self, c: impl Into<String>) -> &mut Self {
            self.customer = c.into();
            self
        }

        /// Appends an item.
        pub fn item(&mut self, name: impl Into<String>, cents: u32) -> &mut Self {
            self.items.push((name.into(), cents));
            self
        }

        pub fn paid(&mut self, p: bool) -> &mut Self {
            self.paid = p;
            self
        }

        /// Needs `&mut self` for the id counter; the configuration is left as is.
        pub fn build(&mut self) -> Order {
            let id = self.next_id;
            self.next_id += 1;
            let items = if self.items.is_empty() {
                vec![("widget".to_string(), 500)]
            } else {
                self.items.clone()
            };
            let total_cents = items.iter().map(|(_, c)| c).sum();
            Order {
                id,
                customer: self.customer.clone(),
                items,
                paid: self.paid,
                total_cents,
            }
        }
    }

    impl Default for OrderFixture {
        fn default() -> Self {
            OrderFixture::new()
        }
    }
}
