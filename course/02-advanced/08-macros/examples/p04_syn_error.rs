// Primer: Errors are values: syn::Error
// expect-stdout:
// FieldNames only supports structs
// :: core :: compile_error ! { "FieldNames only supports structs" }
use syn::{DeriveInput, parse_quote};

fn main() {
    let input: DeriveInput = parse_quote! { enum E { A, B } };
    // new_spanned takes its span from any tokens: here the type's name.
    let err = syn::Error::new_spanned(&input.ident, "FieldNames only supports structs");
    println!("{err}"); // FieldNames only supports structs
    // What a derive returns instead of an impl when it fails:
    println!("{}", err.to_compile_error()); // :: core :: compile_error ! { "FieldNames only supports structs" }
}
