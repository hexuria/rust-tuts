//! Exercises for lesson 7, structs, enums and pattern matching.
//!
//! Replace each `todo!()` and run `cargo test -p basics-07-structs-enums`.
//! The type definitions are given (with the derives the tests need); you write
//! the methods and functions. The reference solutions are in `src/solutions.rs`.

// ---------------------------------------------------------------------------
// Exercise 1 (warm-up): temperature newtypes
// ---------------------------------------------------------------------------

/// A temperature in degrees Celsius.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Celsius(pub f64);

/// A temperature in degrees Fahrenheit.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Fahrenheit(pub f64);

impl Celsius {
    /// Convert to Fahrenheit: F = C × 9/5 + 32.
    /// `Celsius(100.0).to_fahrenheit()` is `Fahrenheit(212.0)`.
    pub fn to_fahrenheit(self) -> Fahrenheit {
        todo!("exercise 1")
    }
}

impl Fahrenheit {
    /// Convert to Celsius. `Fahrenheit(32.0).to_celsius()` is `Celsius(0.0)`.
    pub fn to_celsius(self) -> Celsius {
        todo!("exercise 1")
    }
}

// ---------------------------------------------------------------------------
// Exercise 2 (core): traffic light cycle
// ---------------------------------------------------------------------------

/// A traffic light.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Light {
    Red,
    Green,
    Yellow,
}

impl Light {
    /// The next light: Red, then Green, then Yellow, then Red again.
    /// Use no wildcard arms.
    pub fn next(self) -> Self {
        todo!("exercise 2")
    }

    /// How long this light stays on: Red 30, Green 25, Yellow 5 seconds.
    pub fn seconds(&self) -> u32 {
        todo!("exercise 2")
    }
}

// ---------------------------------------------------------------------------
// Exercise 3 (stretch): text-adventure command parser
// ---------------------------------------------------------------------------

/// A compass direction.
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Direction {
    North,
    South,
    East,
    West,
}

/// A parsed command.
#[derive(Debug, PartialEq)]
pub enum Command {
    Go(Direction),
    Take(String),
    Look,
    Quit,
}

/// Parse one line of input.
///
/// Accept `go n|north|s|south|e|east|w|west`, `take <one or more words>`,
/// `look` or `l`, and `quit` or `q`. Words are separated by any whitespace.
/// `"take rusty key"` gives `Some(Command::Take("rusty key".into()))`;
/// `"take"`, `"go up"` and `"dance"` give `None`.
pub fn parse(line: &str) -> Option<Command> {
    let _ = line;
    todo!("exercise 3")
}

// ---------------------------------------------------------------------------
// Exercise 4 (challenge): order lifecycle without illegal states
// ---------------------------------------------------------------------------

/// An order. Each state carries exactly the data that makes sense in it.
#[derive(Debug, Clone, PartialEq)]
pub enum Order {
    Cart {
        items: Vec<String>,
    },
    Paid {
        items: Vec<String>,
        payment_id: String,
    },
    Shipped {
        items: Vec<String>,
        tracking: String,
    },
    Cancelled,
}

impl Order {
    /// Pay for the order. Only a non-empty `Cart` can be paid; it becomes
    /// `Paid` with the same items. Anything else is returned unchanged in `Err`.
    pub fn pay(self, payment_id: &str) -> Result<Order, Order> {
        let _ = payment_id;
        todo!("exercise 4")
    }

    /// Ship the order. Only a `Paid` order can ship; it becomes `Shipped` with
    /// the same items. Anything else is returned unchanged in `Err`.
    pub fn ship(self, tracking: &str) -> Result<Order, Order> {
        let _ = tracking;
        todo!("exercise 4")
    }

    /// Cancel the order. Carts and paid orders become `Cancelled`; shipped and
    /// already cancelled orders are returned unchanged in `Err`.
    pub fn cancel(self) -> Result<Order, Order> {
        todo!("exercise 4")
    }

    /// The tracking number of a shipped order, `None` in every other state.
    pub fn tracking(&self) -> Option<&str> {
        todo!("exercise 4")
    }
}
