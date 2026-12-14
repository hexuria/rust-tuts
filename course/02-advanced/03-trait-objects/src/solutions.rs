//! Reference solutions for the trait objects exercises (lesson section 9).
//!
//! Same public API as `src/exercises.rs`; the tests in `tests/exercises.rs` run against both.

/// Exercise 1: a plugin pipeline built on `Vec<Box<dyn Plugin>>`.
pub mod ex1_plugins {
    /// A string transformation step. `apply` takes `&mut self` so a plugin can keep state.
    pub trait Plugin {
        fn name(&self) -> &str;
        fn apply(&mut self, input: String) -> String;
    }

    /// Uppercases its input.
    pub struct Upper;
    impl Plugin for Upper {
        fn name(&self) -> &str {
            "upper"
        }
        fn apply(&mut self, input: String) -> String {
            input.to_uppercase()
        }
    }

    /// Appends a fixed suffix.
    pub struct Suffix(pub &'static str);
    impl Plugin for Suffix {
        fn name(&self) -> &str {
            "suffix"
        }
        fn apply(&mut self, input: String) -> String {
            input + self.0
        }
    }

    /// Appends `#n`, where `n` counts how many times this plugin has run.
    pub struct Counter {
        pub calls: u32,
    }
    impl Plugin for Counter {
        fn name(&self) -> &str {
            "counter"
        }
        fn apply(&mut self, input: String) -> String {
            self.calls += 1;
            format!("{input}#{}", self.calls)
        }
    }

    /// Runs a string through every plugin, in the order they were added.
    #[derive(Default)]
    pub struct Pipeline {
        plugins: Vec<Box<dyn Plugin>>,
    }

    impl Pipeline {
        pub fn new() -> Self {
            Pipeline {
                plugins: Vec::new(),
            }
        }

        /// Adds a plugin by value (boxing is an internal detail) and allows chaining.
        pub fn add(&mut self, p: impl Plugin + 'static) -> &mut Self {
            self.plugins.push(Box::new(p));
            self
        }

        /// Feeds `input` through every plugin in order.
        pub fn run(&mut self, input: &str) -> String {
            let mut s = input.to_string();
            for p in self.plugins.iter_mut() {
                s = p.apply(s);
            }
            s
        }

        /// The plugin names, in order.
        pub fn names(&self) -> Vec<&str> {
            self.plugins.iter().map(|p| p.name()).collect()
        }
    }
}

/// Exercise 2: rescue a trait that is not dyn compatible.
pub mod ex2_store {
    use std::collections::HashMap;
    use std::str::FromStr;

    /// A key/value store. `empty` and `get` are opted out of the vtable with
    /// `where Self: Sized`, so `dyn Store` is allowed while concrete stores keep both.
    pub trait Store {
        fn raw(&self, key: &str) -> Option<String>;

        fn empty() -> Self
        where
            Self: Sized;

        fn get<T: FromStr>(&self, key: &str) -> Option<T>
        where
            Self: Sized,
        {
            self.raw(key)?.parse().ok()
        }
    }

    // A generic helper for trait objects: an inherent method on the trait object type.
    // `+ '_` makes it available on non-'static objects too.
    impl dyn Store + '_ {
        pub fn get_as<T: FromStr>(&self, key: &str) -> Option<T> {
            self.raw(key)?.parse().ok()
        }
    }

    /// A store backed by a `HashMap`.
    pub struct MapStore(pub HashMap<String, String>);

    impl Store for MapStore {
        fn raw(&self, key: &str) -> Option<String> {
            self.0.get(key).cloned()
        }
        fn empty() -> Self {
            MapStore(HashMap::new())
        }
    }

    /// A store that borrows local data and answers every key with it.
    pub struct Borrowing<'a>(pub &'a str);

    impl Store for Borrowing<'_> {
        fn raw(&self, _key: &str) -> Option<String> {
            Some(self.0.to_string())
        }
        fn empty() -> Self {
            Borrowing("")
        }
    }
}

/// Exercise 3: `PartialEq` across trait objects.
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
        fn dyn_eq(&self, other: &dyn Shape) -> bool {
            // Upcast dyn Shape to dyn Any, then try to recover a &T.
            let other: &dyn Any = other;
            other.downcast_ref::<T>().is_some_and(|o| self == o)
        }
    }

    impl PartialEq for dyn Shape {
        fn eq(&self, other: &Self) -> bool {
            self.dyn_eq(other)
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

/// Exercise 4: a typed event bus over type-erased storage.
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
            Self::default()
        }

        /// Registers a handler for events of type `E`.
        pub fn subscribe<E: 'static>(&mut self, f: impl Fn(&E) + 'static) {
            let wrapped: Handler = Box::new(move |ev: &dyn Any| {
                // Keyed by TypeId::of::<E>(), so this downcast cannot fail.
                if let Some(e) = ev.downcast_ref::<E>() {
                    f(e);
                }
            });
            self.handlers
                .entry(TypeId::of::<E>())
                .or_default()
                .push(wrapped);
        }

        /// Calls every handler registered for exactly `E`, in registration order,
        /// and returns how many ran.
        pub fn publish<E: 'static>(&self, event: &E) -> usize {
            match self.handlers.get(&TypeId::of::<E>()) {
                Some(list) => {
                    for h in list {
                        h(event); // &E coerces to &dyn Any
                    }
                    list.len()
                }
                None => 0,
            }
        }
    }
}
