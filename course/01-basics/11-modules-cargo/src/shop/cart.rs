//! Module `shop::cart`.

use super::pricing::{self, Money};

/// A shopping cart. Its list of items is private, so the only way to
/// change it is through the methods below.
#[derive(Debug, Default)]
pub struct Cart {
    items: Vec<(String, Money)>,
}

impl Cart {
    /// An empty cart.
    pub fn new() -> Self {
        Cart::default()
    }

    /// Adds one item.
    pub fn add(&mut self, name: &str, price: Money) {
        self.items.push((name.to_string(), price));
    }

    /// Number of items.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// True if the cart has no items.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Sum of the prices, before tax.
    pub fn subtotal(&self) -> Money {
        Money::from_cents(self.items.iter().map(|(_, p)| p.cents()).sum())
    }

    /// Sum of the prices, tax included.
    pub fn total(&self) -> Money {
        pricing::with_tax(self.subtotal())
    }
}
