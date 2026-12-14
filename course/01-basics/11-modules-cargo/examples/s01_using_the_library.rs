// Lesson section 1: Packages, crates and modules (an example uses the library by its crate name)

// examples/s01_using_the_library.rs: a separate binary crate
use basics_11_modules_cargo::{Cart, Money};

fn main() {
    let mut cart = Cart::new();
    cart.add("keyboard", Money::from_cents(4999));
    cart.add("cable", Money::from_cents(899));
    println!("{} items, subtotal {}", cart.len(), cart.subtotal());
    println!("total with tax {}", cart.total());
}

// expect-stdout:
// 2 items, subtotal $58.98
// total with tax $66.06
