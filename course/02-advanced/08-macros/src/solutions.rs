//! Reference solutions for the macros lesson exercises (section 9 of
//! `README.md`). Same public API as `src/exercises.rs`.

use quote::quote;
use syn::{Data, Fields};

// ---------------------------------------------------------------------------
// Exercise 1: A variadic max!
// ---------------------------------------------------------------------------

/// `max!(a, b, ...)`: one or more expressions, with an optional trailing
/// comma, returning the largest. Each argument is evaluated exactly once.
/// Only `PartialOrd` is needed, so floats work.
///
/// `max!()` must be a compile error:
///
/// ```compile_fail
/// let _: i32 = advanced_08_macros::max!();
/// ```
#[macro_export]
macro_rules! max {
    ($x:expr $(,)?) => { $x };
    ($x:expr, $($rest:expr),+ $(,)?) => {{
        let a = $x;
        let b = $crate::max!($($rest),+);
        if a >= b { a } else { b }
    }};
}

// ---------------------------------------------------------------------------
// Exercise 2: hashmap! with pre-sized capacity
// ---------------------------------------------------------------------------

/// `hashmap!{ k => v, ... }`: builds a `HashMap`, accepting an optional
/// trailing comma and an empty body, and calls `HashMap::with_capacity` with
/// the exact number of entries, computed at compile time without recursion.
///
/// ```
/// use std::collections::HashMap;
/// // No `use` of HashMap is needed by the macro itself, and a big map does
/// // not hit the recursion limit:
/// let m: HashMap<u32, u32> = advanced_08_macros::hashmap! {
///     0 => 0, 1 => 1, 2 => 2, 3 => 3, 4 => 4, 5 => 5, 6 => 6, 7 => 7, 8 => 8, 9 => 9,
///     10 => 10, 11 => 11, 12 => 12, 13 => 13, 14 => 14, 15 => 15, 16 => 16, 17 => 17,
///     18 => 18, 19 => 19, 20 => 20, 21 => 21, 22 => 22, 23 => 23, 24 => 24, 25 => 25,
///     26 => 26, 27 => 27, 28 => 28, 29 => 29, 30 => 30, 31 => 31, 32 => 32, 33 => 33,
///     34 => 34, 35 => 35, 36 => 36, 37 => 37, 38 => 38, 39 => 39, 40 => 40, 41 => 41,
///     42 => 42, 43 => 43, 44 => 44, 45 => 45, 46 => 46, 47 => 47, 48 => 48, 49 => 49,
///     50 => 50, 51 => 51, 52 => 52, 53 => 53, 54 => 54, 55 => 55, 56 => 56, 57 => 57,
///     58 => 58, 59 => 59, 60 => 60, 61 => 61, 62 => 62, 63 => 63, 64 => 64, 65 => 65,
///     66 => 66, 67 => 67, 68 => 68, 69 => 69, 70 => 70, 71 => 71, 72 => 72, 73 => 73,
///     74 => 74, 75 => 75, 76 => 76, 77 => 77, 78 => 78, 79 => 79, 80 => 80, 81 => 81,
///     82 => 82, 83 => 83, 84 => 84, 85 => 85, 86 => 86, 87 => 87, 88 => 88, 89 => 89,
///     90 => 90, 91 => 91, 92 => 92, 93 => 93, 94 => 94, 95 => 95, 96 => 96, 97 => 97,
///     98 => 98, 99 => 99, 100 => 100, 101 => 101, 102 => 102, 103 => 103, 104 => 104,
///     105 => 105, 106 => 106, 107 => 107, 108 => 108, 109 => 109, 110 => 110,
///     111 => 111, 112 => 112, 113 => 113, 114 => 114, 115 => 115, 116 => 116,
///     117 => 117, 118 => 118, 119 => 119, 120 => 120, 121 => 121, 122 => 122,
///     123 => 123, 124 => 124, 125 => 125, 126 => 126, 127 => 127, 128 => 128,
///     129 => 129, 130 => 130, 131 => 131, 132 => 132, 133 => 133, 134 => 134,
/// };
/// assert_eq!(m.len(), 135);
/// assert!(m.capacity() >= 135);
/// ```
#[macro_export]
macro_rules! hashmap {
    (@unit $_t:tt) => { () };
    (@count $($k:expr),*) => { <[()]>::len(&[$($crate::hashmap!(@unit $k)),*]) };
    ($($k:expr => $v:expr),* $(,)?) => {{
        #[allow(unused_mut)]
        let mut map = ::std::collections::HashMap::with_capacity($crate::hashmap!(@count $($k),*));
        $( map.insert($k, $v); )*
        map
    }};
}

// ---------------------------------------------------------------------------
// Exercise 3: A tt muncher that writes getters
// ---------------------------------------------------------------------------

/// Defines a struct and a getter `fn f(&self) -> &T` for every field written
/// as `get f: T`. Fields written as `f: T` get no getter. A field literally
/// named `get` must still work. Outer attributes such as
/// `#[derive(Debug, Clone)]` go on the struct.
///
/// The tests for this exercise are these doctests (a macro that does not
/// expand yet would stop `tests/exercises.rs` from compiling at all, while a
/// doctest fails on its own). Run them with `cargo test -p advanced-08-macros --doc`.
///
/// ```
/// use advanced_08_macros::struct_with_getters;
///
/// struct_with_getters! {
///     #[derive(Debug, Clone)]
///     Point { get x: i32, get y: i32, cache: Vec<u8>, get: bool }
/// }
///
/// let p = Point { x: 3, y: 4, cache: vec![], get: true };
/// assert_eq!(*p.x() + *p.y(), 7);
/// assert!(p.cache.is_empty() && p.get);
/// let q = p.clone();
/// assert_eq!(format!("{q:?}"), "Point { x: 3, y: 4, cache: [], get: true }");
/// ```
///
/// Generic field types, a trailing comma, and a struct with no getters:
///
/// ```
/// use advanced_08_macros::struct_with_getters;
///
/// struct_with_getters! { Bag { get items: Vec<String>, get count: usize, } }
/// struct_with_getters! { Plain { a: u8 } }
/// struct_with_getters! { Empty {} }
///
/// let b = Bag { items: vec!["x".to_string()], count: 1 };
/// assert_eq!(b.items().len(), *b.count());
/// let p = Plain { a: 1 };
/// assert_eq!(p.a, 1);
/// let _ = Empty {};
/// ```
///
/// A field without `get` has no getter:
///
/// ```compile_fail,E0599
/// use advanced_08_macros::struct_with_getters;
///
/// struct_with_getters! { Point { get x: i32, cache: Vec<u8> } }
/// let p = Point { x: 3, cache: vec![] };
/// let _ = p.cache();
/// ```
#[macro_export]
macro_rules! struct_with_getters {
    // Done: emit the struct and the impl from the two accumulators.
    (@munch $(#[$m:meta])* $name:ident [$($fields:tt)*] [$($getters:tt)*]) => {
        $(#[$m])*
        struct $name { $($fields)* }
        impl $name { $($getters)* }
    };
    // `get field: Type`: add the field and a getter.
    (@munch $(#[$m:meta])* $name:ident [$($fields:tt)*] [$($getters:tt)*]
        get $f:ident : $t:ty $(, $($rest:tt)*)?) => {
        $crate::struct_with_getters!(@munch $(#[$m])* $name
            [$($fields)* $f: $t,]
            [$($getters)* pub fn $f(&self) -> &$t { &self.$f }]
            $($($rest)*)?);
    };
    // `field: Type`: add the field only.
    (@munch $(#[$m:meta])* $name:ident [$($fields:tt)*] [$($getters:tt)*]
        $f:ident : $t:ty $(, $($rest:tt)*)?) => {
        $crate::struct_with_getters!(@munch $(#[$m])* $name
            [$($fields)* $f: $t,]
            [$($getters)*]
            $($($rest)*)?);
    };
    // Entry point.
    ($(#[$m:meta])* $name:ident { $($body:tt)* }) => {
        $crate::struct_with_getters!(@munch $(#[$m])* $name [] [] $($body)*);
    };
}

// ---------------------------------------------------------------------------
// Exercise 4: derive(FieldNames) with generics
// ---------------------------------------------------------------------------

/// The logic of `#[derive(FieldNames)]`, as a plain function so it can be
/// unit tested: given the parsed struct, return an inherent impl with
/// `pub fn field_names() -> &'static [&'static str]`.
///
/// Named fields give their names, tuple fields give `"0"`, `"1"` and so on,
/// unit structs give an empty slice. Enums and unions are an error spanned on
/// the type's name, with the message `FieldNames only supports structs`.
/// Generics (lifetimes, bounds, where clauses) must carry over to the impl.
///
/// The real derive is in `derive/src/lib.rs`. Its entry point calls an
/// identical copy of this function (a proc-macro crate cannot export it for
/// this crate to reuse) and turns an `Err` into `e.to_compile_error()`.
pub fn field_names_impl(input: syn::DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let names: Vec<String> = match &input.data {
        Data::Struct(s) => match &s.fields {
            Fields::Named(f) => f
                .named
                .iter()
                .map(|f| f.ident.as_ref().unwrap().to_string())
                .collect(),
            Fields::Unnamed(f) => (0..f.unnamed.len()).map(|i| i.to_string()).collect(),
            Fields::Unit => Vec::new(),
        },
        _ => {
            return Err(syn::Error::new_spanned(
                &input.ident,
                "FieldNames only supports structs",
            ));
        }
    };
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    Ok(quote! {
        impl #impl_generics #name #ty_generics #where_clause {
            pub fn field_names() -> &'static [&'static str] {
                &[#(#names),*]
            }
        }
    })
}
