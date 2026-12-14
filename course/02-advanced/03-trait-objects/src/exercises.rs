//! Exercises for the trait objects lesson (README section 9).
//!
//! Replace every `todo!()`, then run `cargo test -p advanced-03-trait-objects`.
//! The reference solutions are in `src/solutions.rs`.

// The stubs leave parameters and fields unused until you fill them in.
#![allow(unused_variables, unused_imports, dead_code)]

/// Exercise 1 (Level 1): a plugin pipeline.
///
/// `Plugin` has `fn name(&self) -> &str` and `fn apply(&mut self, input: String) -> String`.
/// `Pipeline` holds a `Vec<Box<dyn Plugin>>`, has a chaining `add` that accepts any plugin
/// by value, and a `run` that feeds the string through every plugin in order.
/// `Counter` keeps internal state, to show that `&mut self` works through the vtable.
pub mod ex1_plugins {
    pub trait Plugin {
        fn name(&self) -> &str;
        fn apply(&mut self, input: String) -> String;
    }

    /// Name `"upper"`: uppercases its input.
    pub struct Upper;
    impl Plugin for Upper {
        fn name(&self) -> &str {
            todo!()
        }
        fn apply(&mut self, input: String) -> String {
            todo!()
        }
    }

    /// Name `"suffix"`: appends `self.0`.
    pub struct Suffix(pub &'static str);
    impl Plugin for Suffix {
        fn name(&self) -> &str {
            todo!()
        }
        fn apply(&mut self, input: String) -> String {
            todo!()
        }
    }

    /// Name `"counter"`: increments `calls`, then appends `#<calls>` (`"HI"` becomes `"HI#1"`).
    pub struct Counter {
        pub calls: u32,
    }
    impl Plugin for Counter {
        fn name(&self) -> &str {
            todo!()
        }
        fn apply(&mut self, input: String) -> String {
            todo!()
        }
    }

    #[derive(Default)]
    pub struct Pipeline {
        plugins: Vec<Box<dyn Plugin>>,
    }

    impl Pipeline {
        pub fn new() -> Self {
            todo!()
        }

        /// Box the plugin inside, so callers never write `Box::new`. Returns `self` for chaining.
        pub fn add(&mut self, p: impl Plugin + 'static) -> &mut Self {
            todo!()
        }

        /// Feed `input` through every plugin, in the order they were added.
        pub fn run(&mut self, input: &str) -> String {
            todo!()
        }

        /// The plugin names, in order.
        pub fn names(&self) -> Vec<&str> {
            todo!()
        }
    }
}

/// Exercise 2 (Level 2): rescue a trait that is not dyn compatible.
///
/// The lesson starts from this trait, which cannot be used as `&dyn Store` (E0038):
///
/// ```text
/// trait Store {
///     fn raw(&self, key: &str) -> Option<String>;
///     fn empty() -> Self;
///     fn get<T: FromStr>(&self, key: &str) -> Option<T> {
///         self.raw(key)?.parse().ok()
///     }
/// }
/// ```
///
/// The signatures below already carry the fix (`where Self: Sized` and `impl dyn Store + '_`),
/// because the tests need them to compile. Implement the bodies, then take the fix apart to
/// see why each piece is needed: remove a `where Self: Sized` and the tests fail with E0038;
/// change `impl dyn Store + '_` to `impl dyn Store` and the `Borrowing` test fails with E0597.
pub mod ex2_store {
    use std::collections::HashMap;
    use std::str::FromStr;

    pub trait Store {
        fn raw(&self, key: &str) -> Option<String>;

        fn empty() -> Self
        where
            Self: Sized;

        /// Parse the raw value for `key` as `T`; `None` if missing or unparsable.
        fn get<T: FromStr>(&self, key: &str) -> Option<T>
        where
            Self: Sized,
        {
            todo!()
        }
    }

    impl dyn Store + '_ {
        /// The same typed getter, for trait objects.
        pub fn get_as<T: FromStr>(&self, key: &str) -> Option<T> {
            todo!()
        }
    }

    /// A store backed by a `HashMap`.
    pub struct MapStore(pub HashMap<String, String>);

    impl Store for MapStore {
        fn raw(&self, key: &str) -> Option<String> {
            todo!()
        }
        fn empty() -> Self {
            todo!()
        }
    }

    /// A store that borrows local data and answers every key with it.
    pub struct Borrowing<'a>(pub &'a str);

    impl Store for Borrowing<'_> {
        fn raw(&self, _key: &str) -> Option<String> {
            todo!()
        }
        fn empty() -> Self {
            todo!()
        }
    }
}

/// Exercise 3 (Level 3): equality across trait objects.
///
/// Implement `PartialEq for dyn Shape`: two shapes are equal only if they have the same
/// concrete type and that type's `PartialEq` says so. Implementors only write
/// `#[derive(PartialEq)]`. A circle never equals a square, and `Vec<Box<dyn Shape>>`
/// supports `assert_eq!`.
pub mod ex3_dyn_eq {
    use std::any::Any;
    use std::fmt::Debug;

    pub trait Shape: DynEq + Debug {
        fn area(&self) -> f64;
    }

    /// Helper supertrait with a blanket impl, the same trick as `clone_box`.
    pub trait DynEq: Any {
        fn dyn_eq(&self, other: &dyn Shape) -> bool;
    }

    impl<T: Shape + PartialEq> DynEq for T {
        /// Hint: upcast `other` to `&dyn Any` and try `downcast_ref::<T>()`.
        fn dyn_eq(&self, other: &dyn Shape) -> bool {
            todo!()
        }
    }

    impl PartialEq for dyn Shape {
        fn eq(&self, other: &Self) -> bool {
            todo!()
        }
    }

    #[derive(Debug, PartialEq)]
    pub struct Circle {
        pub r: f64,
    }

    #[derive(Debug, PartialEq)]
    pub struct Square {
        pub side: f64,
    }

    impl Shape for Circle {
        fn area(&self) -> f64 {
            3.0 * self.r * self.r
        }
    }

    impl Shape for Square {
        fn area(&self) -> f64 {
            self.side * self.side
        }
    }
}

/// Exercise 4 (Level 4): a typed event bus.
///
/// `subscribe::<E>(f)` takes any `Fn(&E)`; `publish(&event)` calls every handler registered
/// for exactly that event type, in registration order, and returns how many ran.
/// Publishing a type with no handlers returns 0. The storage is a single `HashMap`.
pub mod ex4_event_bus {
    use std::any::{Any, TypeId};
    use std::collections::HashMap;

    type Handler = Box<dyn Fn(&dyn Any)>;

    #[derive(Default)]
    pub struct EventBus {
        handlers: HashMap<TypeId, Vec<Handler>>,
    }

    impl EventBus {
        pub fn new() -> Self {
            todo!()
        }

        pub fn subscribe<E: 'static>(&mut self, f: impl Fn(&E) + 'static) {
            todo!()
        }

        pub fn publish<E: 'static>(&self, event: &E) -> usize {
            todo!()
        }
    }
}
