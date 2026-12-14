//! Helpers shared by the integration tests.
//!
//! This is `tests/common/mod.rs`, not `tests/common.rs`, so Cargo does not
//! compile it as a test crate of its own. A test file uses it with `mod common;`.

use basics_12_testing::demo::money::parse_price;

/// Asserts that `input` parses to `cents`, naming the input on failure.
pub fn assert_price(input: &str, cents: u64) {
    assert_eq!(parse_price(input), Some(cents), "parse_price({input:?})");
}
