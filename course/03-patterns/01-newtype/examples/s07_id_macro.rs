// Lesson section 7: Phantom-typed IDs

macro_rules! id_type {
    ($($name:ident),* $(,)?) => {$(
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(u64);

        impl $name {
            pub const fn new(raw: u64) -> Self { Self(raw) }
            pub const fn get(self) -> u64 { self.0 }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "{}#{}", stringify!($name), self.0)
            }
        }
    )*};
}

id_type!(UserId, OrderId, InvoiceId);

fn main() {
    let u = UserId::new(7);
    let i = InvoiceId::new(7);
    println!("{u} {i}"); // UserId#7 InvoiceId#7
    assert_eq!(u.get(), i.get()); // same raw value, different types
}

// expect-stdout:
// UserId#7 InvoiceId#7
