// Lesson section 7: Function-like and attribute proc macros
// Why sum_ints! uses Literal::i128_unsuffixed: quote! interpolates a Rust
// integer as a suffixed literal. Runs outside the compiler, with proc_macro2.

use proc_macro2::Literal;
use quote::quote;

fn main() {
    let total: i128 = 6;
    let suffixed = quote!(#total);
    let lit = Literal::i128_unsuffixed(total);
    let unsuffixed = quote!(#lit);
    println!("quote!(#total): {suffixed}");
    println!("i128_unsuffixed: {unsuffixed}");
}

// expect-stdout:
// quote!(#total): 6i128
// i128_unsuffixed: 6
