//! Tests for the macros lesson exercises.
//!
//! `cargo test -p advanced-08-macros` runs them against your `src/exercises.rs`;
//! `cargo test -p advanced-08-macros --features solutions` against the reference.
//!
//! Exercise 3 (`struct_with_getters!`) is tested by the doctests on the macro
//! in `src/exercises.rs`: a macro that does not expand yet would stop this
//! file from compiling, while a failing doctest only fails itself.
//! The `max!()` compile-error requirement of exercise 1 is a doctest too.

// The exercise stubs expand to `todo!()`, so against them the code after
// each call is unreachable. That is expected until the exercise is solved.
#![allow(unreachable_code, unused_variables, unused_mut)]

use advanced_08_macros::exercises::field_names_impl;
use advanced_08_macros::{hashmap, max};
use quote::quote;
use std::collections::HashMap;

// Exercise 1

#[test]
fn ex1_single_argument() {
    let m: i32 = max!(3);
    assert_eq!(m, 3);
}

#[test]
fn ex1_several_arguments() {
    let m: i32 = max!(1, 5, 2);
    assert_eq!(m, 5);
    let first: i32 = max!(9, 1, 2);
    assert_eq!(first, 9);
    let last: i32 = max!(1, 2, 9);
    assert_eq!(last, 9);
}

#[test]
fn ex1_trailing_comma_and_floats() {
    let m: f64 = max!(1.5, -2.0,);
    assert_eq!(m, 1.5);
}

#[test]
fn ex1_works_with_any_partial_ord() {
    let s: &str = max!("pear", "zucchini", "apple");
    assert_eq!(s, "zucchini");
}

#[test]
fn ex1_each_argument_is_evaluated_once() {
    let mut calls = 0;
    let mut next = |v: i32| {
        calls += 1;
        v
    };
    let m: i32 = max!(next(4), next(9), next(7));
    assert_eq!(m, 9);
    assert_eq!(calls, 3);
}

#[test]
fn ex1_names_inside_do_not_clash_with_the_callers() {
    let a = 1;
    let b = 2;
    let m: i32 = max!(b, a, 0);
    assert_eq!(m, 2);
}

// Exercise 2

#[test]
fn ex2_entries_and_trailing_comma() {
    let m: HashMap<&str, i32> = hashmap! { "a" => 1, "b" => 2, "c" => 3, };
    assert_eq!(m.len(), 3);
    assert_eq!(m["b"], 2);
    assert!(m.capacity() >= 3);
}

#[test]
fn ex2_without_trailing_comma() {
    let m: HashMap<u8, char> = hashmap! { 1 => 'x', 2 => 'y' };
    assert_eq!(m.len(), 2);
    assert_eq!(m[&1], 'x');
}

#[test]
fn ex2_empty_body() {
    let empty: HashMap<u8, u8> = hashmap! {};
    assert!(empty.is_empty());
}

#[test]
fn ex2_macro_locals_are_hygienic() {
    // The macro's own `map` is hygienic: the caller's own `map` is untouched.
    let map = 10;
    let m2: HashMap<&str, i32> = hashmap! { "k" => map };
    assert_eq!(m2["k"], 10);
    assert_eq!(map, 10);
}

#[test]
fn ex2_later_entries_overwrite_earlier_ones() {
    let m: HashMap<&str, i32> = hashmap! { "k" => 1, "k" => 2 };
    assert_eq!(m.len(), 1);
    assert_eq!(m["k"], 2);
}

// Exercise 4

fn expand(input: syn::DeriveInput) -> String {
    field_names_impl(input).expect("expected Ok").to_string()
}

#[test]
fn ex4_named_fields() {
    let got = expand(syn::parse_quote! {
        struct User { id: u64, name: String }
    });
    let want = quote! {
        impl User {
            pub fn field_names() -> &'static [&'static str] {
                &["id", "name"]
            }
        }
    };
    assert_eq!(got, want.to_string());
}

#[test]
fn ex4_tuple_fields() {
    let got = expand(syn::parse_quote! { struct Pair(i32, i32); });
    let want = quote! {
        impl Pair {
            pub fn field_names() -> &'static [&'static str] {
                &["0", "1"]
            }
        }
    };
    assert_eq!(got, want.to_string());
}

#[test]
fn ex4_unit_struct() {
    let got = expand(syn::parse_quote! { struct Unit; });
    let want = quote! {
        impl Unit {
            pub fn field_names() -> &'static [&'static str] {
                &[]
            }
        }
    };
    assert_eq!(got, want.to_string());
}

#[test]
fn ex4_generics_lifetimes_and_where_clause_carry_over() {
    let got = expand(syn::parse_quote! {
        struct Tagged<'a, T: Clone> where T: Default {
            label: &'a str,
            value: T,
            _p: PhantomData<T>,
        }
    });
    let want = quote! {
        impl<'a, T: Clone> Tagged<'a, T> where T: Default {
            pub fn field_names() -> &'static [&'static str] {
                &["label", "value", "_p"]
            }
        }
    };
    assert_eq!(got, want.to_string());
}

#[test]
fn ex4_enum_is_an_error() {
    let err = field_names_impl(syn::parse_quote! { enum E { A, B } }).unwrap_err();
    assert_eq!(err.to_string(), "FieldNames only supports structs");
}

#[test]
fn ex4_union_is_an_error() {
    let err = field_names_impl(syn::parse_quote! { union U { a: u8, b: i8 } }).unwrap_err();
    assert_eq!(err.to_string(), "FieldNames only supports structs");
}
