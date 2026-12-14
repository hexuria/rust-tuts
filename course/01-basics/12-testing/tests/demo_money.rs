//! An integration test: its own crate, which sees only the public API.

mod common;

use basics_12_testing::demo::money::parse_price;

#[test]
fn parses_typical_prices() {
    common::assert_price("12.50", 1250);
    common::assert_price("0.99", 99);
}

#[test]
fn rejects_words() {
    assert_eq!(parse_price("twelve"), None);
}
