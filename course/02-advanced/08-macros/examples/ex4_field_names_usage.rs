// Lesson section 9: Exercises (exercise 4)
// The reference #[derive(FieldNames)] from derive/src/lib.rs in use.

use advanced_08_macros_derive::FieldNames;
use std::marker::PhantomData;

#[derive(FieldNames)]
#[allow(dead_code)]
struct User {
    id: u64,
    name: String,
}

#[derive(FieldNames)]
#[allow(dead_code)]
struct Tagged<'a, T: Clone> where T: Default {
    label: &'a str,
    value: T,
    _p: PhantomData<T>,
}

#[derive(FieldNames)]
#[allow(dead_code)]
struct Pair(i32, i32);

#[derive(FieldNames)]
struct Unit;

fn main() {
    assert_eq!(User::field_names(), &["id", "name"]);
    assert_eq!(Tagged::<'static, u8>::field_names(), &["label", "value", "_p"]);
    assert_eq!(Pair::field_names(), &["0", "1"]);
    assert!(Unit::field_names().is_empty());
    println!("{:?}", Tagged::<'static, u8>::field_names());
}

// expect-stdout:
// ["label", "value", "_p"]
