// Lesson section 2: The module tree and the file layout (the shop modules of this crate's library)

use basics_11_modules_cargo::shop;

fn main() {
    // shop::cart is declared with `pub mod cart;` in src/shop.rs,
    // so its code lives in src/shop/cart.rs.
    let mut cart = shop::cart::Cart::new();
    cart.add("mug", shop::Money::from_cents(1250));
    println!("{} item(s), total {}", cart.len(), cart.total());
}

// expect-stdout:
// 1 item(s), total $14.00
