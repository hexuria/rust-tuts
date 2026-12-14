//! Module `shop::pricing`. Private to `shop`: only `shop` and its
//! descendants (such as `shop::cart`) can name it.

use std::fmt;

/// An amount of money in cents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Money {
    cents: u64,
}

impl Money {
    /// Money from a whole number of cents.
    pub fn from_cents(cents: u64) -> Self {
        Money { cents }
    }

    /// The amount in cents.
    pub fn cents(self) -> u64 {
        self.cents
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "${}.{:02}", self.cents / 100, self.cents % 100)
    }
}

/// The tax rate in percent. Visible to the whole crate, not to users of it.
pub(crate) const TAX_PERCENT: u64 = 12;

/// Adds tax, rounding half a cent up. Visible to `shop` and its descendants.
pub(super) fn with_tax(amount: Money) -> Money {
    let cents = amount.cents * (100 + TAX_PERCENT);
    Money::from_cents((cents + 50) / 100)
}
