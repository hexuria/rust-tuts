// Lesson section 5: Hygiene, scoping and export
// The binary side of the $crate demo. The lesson crate (src/lib.rs) plays the
// library `mylib`: it defines `helper`, `__private` and the exported macros
// `scaled!` and `uses_private!`. Here it is imported under two other names.

use advanced_08_macros as mylib; // stands in for the `mylib` dependency
use advanced_08_macros as renamed; // the same crate under another name
use mylib::{scaled, uses_private};

fn main() {
    assert_eq!(scaled!(4), 40);
    assert_eq!(uses_private!(), "secret");
    assert_eq!(renamed::scaled!(1), 10);
    println!("ok");
}

// expect-stdout:
// ok
