// Lesson section 7: a re-export is another name for the same item

use basics_11_modules_cargo::Cart;            // the re-export in src/lib.rs
use basics_11_modules_cargo::shop::cart;      // the module where Cart is defined

fn count(c: &cart::Cart) -> usize {
    c.len()
}

fn main() {
    let c = Cart::new();          // made through one path...
    println!("{}", count(&c));    // ...accepted through the other: 0
    println!("{}", std::any::type_name::<Cart>());
}

// expect-stdout:
// 0
// basics_11_modules_cargo::shop::cart::Cart
