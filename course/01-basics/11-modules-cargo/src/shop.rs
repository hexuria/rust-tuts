//! Module `shop`. Its children live in the `src/shop/` directory.

pub mod cart; // src/shop/cart.rs
mod pricing; // src/shop/pricing.rs, private to shop

// `pricing` is private, but `Money` is part of the public API, so re-export it.
pub use pricing::Money;
