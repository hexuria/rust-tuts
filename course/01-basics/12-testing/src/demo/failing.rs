//! Tests that fail on purpose, so you can read real failure output.
//!
//! Compiled only with `--features failing-demo`:
//! `cargo test -p basics-12-testing --features failing-demo --lib failing`

use super::asserts::{Point, add, mirror};
use super::panics::percent;

#[test]
fn assert_eq_fails() {
    assert_eq!(add(2, 2), 5, "2 + 2 should be {}", 5);
}

#[test]
fn assert_fails() {
    let items = [1, 2, 3];
    assert!(items.is_empty(), "expected no items, got {items:?}");
}

#[test]
fn structs_differ() {
    assert_eq!(mirror(Point { x: 1, y: 2 }), Point { x: 1, y: 2 });
}

#[test]
#[should_panic(expected = "must not be zero")]
fn did_not_panic() {
    percent(1, 2);
}

#[test]
#[should_panic(expected = "negative")]
fn panicked_with_another_message() {
    percent(1, 0);
}

#[test]
fn returned_err() -> Result<(), std::num::ParseIntError> {
    let n: u32 = "4x".parse()?;
    assert_eq!(n, 4);
    Ok(())
}
