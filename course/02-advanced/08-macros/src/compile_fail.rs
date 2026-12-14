//! Compile-fail checks for the procedural macro error demos (lesson sections
//! 7 to 9).
//!
//! Files in `snippets/` are compiled by plain `rustc` without dependencies,
//! so demos that need the `advanced-08-macros-derive` crate are `compile_fail`
//! doctests here instead. `cargo test -p advanced-08-macros --doc` runs them.
//! A `compile_fail` doctest only checks that compilation fails; the expected
//! message is written above each one and was checked against rustc 1.97.
//!
//! ## sum_ints! rejects a non-literal (section 7)
//!
//! `error: sum_ints! only accepts integer literals`, pointing at `x`:
//!
//! ```compile_fail
//! use advanced_08_macros_derive as pm;
//! let x = 2;
//! let _: i32 = pm::sum_ints!(1, x, 3);
//! ```
//!
//! ## sum_ints! grammar errors come from syn (section 7)
//!
//! ``error: expected `,` ``, pointing at the `2`:
//!
//! ```compile_fail
//! use advanced_08_macros_derive as pm;
//! let _: i32 = pm::sum_ints!(1 2);
//! ```
//!
//! ## #[log_calls] takes no arguments (section 7)
//!
//! `error: unexpected token`, pointing at `verbose`:
//!
//! ```compile_fail
//! use advanced_08_macros_derive as pm;
//! #[pm::log_calls(verbose)]
//! fn f() {}
//! ```
//!
//! ## #[log_calls] only applies to functions (section 7)
//!
//! ``error: expected `fn` ``, pointing at `struct`:
//!
//! ```compile_fail
//! use advanced_08_macros_derive as pm;
//! #[pm::log_calls]
//! struct S;
//! ```
//!
//! ## Describe on an enum (section 8)
//!
//! `error: Describe can only be derived for structs`, pointing at `Describe`
//! in the derive list:
//!
//! ```compile_fail
//! use advanced_08_macros_derive::Describe;
//! #[derive(Debug, Describe)]
//! enum E { A }
//! ```
//!
//! ## An unknown #[describe(...)] entry (section 8)
//!
//! ``error: expected `skip` or `rename = "..."` ``, pointing at `hide`:
//!
//! ```compile_fail
//! use advanced_08_macros_derive::Describe;
//! #[derive(Describe)]
//! struct P { #[describe(hide)] x: i32 }
//! ```
//!
//! ## Quiz: a helper attribute without the derive that registers it (section 8)
//!
//! ``error: cannot find attribute `describe` in this scope``:
//!
//! ```compile_fail
//! use advanced_08_macros_derive as pm;
//! #[derive(pm::FieldNames)]
//! struct S { #[describe(skip)] a: i32 }
//! ```
//!
//! ## Quiz: the where clause fails at the call, not in the derive (section 8)
//!
//! ``error[E0599]: the method `describe` exists for struct `W<NoDebug>`, but
//! its trait bounds were not satisfied``:
//!
//! ```compile_fail,E0599
//! use advanced_08_macros_derive as pm;
//! struct NoDebug;
//! #[derive(pm::Describe)]
//! struct W<T> { inner: T }
//! let _ = W { inner: NoDebug }.describe();
//! ```
//!
//! ## Exercise 4: FieldNames on an enum (section 9)
//!
//! `error: FieldNames only supports structs`, pointing at the enum's name:
//!
//! ```compile_fail
//! use advanced_08_macros_derive::FieldNames;
//! #[derive(FieldNames)]
//! enum E { A }
//! ```
