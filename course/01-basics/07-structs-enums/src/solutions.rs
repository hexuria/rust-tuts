//! Reference solutions for lesson 7, structs, enums and pattern matching.
//!
//! Same API as `src/exercises.rs`. Run the tests against these with
//! `cargo test -p basics-07-structs-enums --features solutions`.

// Exercise 1 (warm-up): temperature newtypes

/// A temperature in degrees Celsius.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Celsius(pub f64);

/// A temperature in degrees Fahrenheit.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Fahrenheit(pub f64);

impl Celsius {
    /// Convert to Fahrenheit: F = C × 9/5 + 32.
    pub fn to_fahrenheit(self) -> Fahrenheit {
        Fahrenheit(self.0 * 9.0 / 5.0 + 32.0)
    }
}

impl Fahrenheit {
    /// Convert to Celsius: C = (F − 32) × 5/9.
    pub fn to_celsius(self) -> Celsius {
        Celsius((self.0 - 32.0) * 5.0 / 9.0)
    }
}

// Exercise 2 (core): traffic light cycle

/// A traffic light.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Light {
    Red,
    Green,
    Yellow,
}

impl Light {
    /// The next light: Red, then Green, then Yellow, then Red again.
    pub fn next(self) -> Self {
        match self {
            Self::Red => Self::Green,
            Self::Green => Self::Yellow,
            Self::Yellow => Self::Red,
        }
    }

    /// How long this light stays on, in seconds.
    pub fn seconds(&self) -> u32 {
        match self {
            Self::Red => 30,
            Self::Green => 25,
            Self::Yellow => 5,
        }
    }
}

// Exercise 3 (stretch): text-adventure command parser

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
pub fn parse(line: &str) -> Option<Command> {
    let words: Vec<&str> = line.split_whitespace().collect();
    match words.as_slice() {
        ["go", dir] => {
            // The scrutinee is &[&str], so `dir` binds as &&str (default binding
            // mode ref); `*dir` gets back to &str for the match on literals.
            let d = match *dir {
                "n" | "north" => Direction::North,
                "s" | "south" => Direction::South,
                "e" | "east" => Direction::East,
                "w" | "west" => Direction::West,
                _ => return None,
            };
            Some(Command::Go(d))
        }
        ["take", item @ ..] if !item.is_empty() => Some(Command::Take(item.join(" "))),
        ["look"] | ["l"] => Some(Command::Look),
        ["quit"] | ["q"] => Some(Command::Quit),
        _ => None,
    }
}

// Exercise 4 (challenge): order lifecycle without illegal states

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
    /// Only a non-empty `Cart` can be paid.
    pub fn pay(self, payment_id: &str) -> Result<Order, Order> {
        match self {
            Order::Cart { items } if !items.is_empty() => Ok(Order::Paid {
                items,
                payment_id: payment_id.to_string(),
            }),
            other => Err(other),
        }
    }

    /// Only a `Paid` order can ship.
    pub fn ship(self, tracking: &str) -> Result<Order, Order> {
        match self {
            Order::Paid { items, .. } => Ok(Order::Shipped {
                items,
                tracking: tracking.to_string(),
            }),
            other => Err(other),
        }
    }

    /// Carts and paid orders can be cancelled; shipped ones can't.
    pub fn cancel(self) -> Result<Order, Order> {
        match self {
            Order::Cart { .. } | Order::Paid { .. } => Ok(Order::Cancelled),
            other => Err(other),
        }
    }

    /// The tracking number of a shipped order.
    pub fn tracking(&self) -> Option<&str> {
        match self {
            Order::Shipped { tracking, .. } => Some(tracking), // &String coerces to &str
            _ => None,
        }
    }
}
