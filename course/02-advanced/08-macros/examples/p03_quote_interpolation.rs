// Primer: quote! interpolation and token comparison
// expect-stdout:
// & ["id" , "name"]
// & [id , name]
// true
// false
use proc_macro2::{Ident, Span};
use quote::quote;

fn main() {
    let names = vec!["id".to_string(), "name".to_string()];
    let idents: Vec<Ident> = names.iter().map(|n| Ident::new(n, Span::call_site())).collect();

    // A String becomes a string literal; an Ident becomes a bare identifier.
    println!("{}", quote! { &[#(#names),*] }); // & ["id" , "name"]
    println!("{}", quote! { &[#(#idents),*] }); // & [id , name]

    // to_string() normalizes spacing, but every token counts: a trailing comma too.
    let want = quote! { &["id", "name"] };
    let spaced = quote! { &[ "id" ,"name" ] };
    let trailing = quote! { &[#(#names,)*] };
    println!("{}", want.to_string() == spaced.to_string()); // true
    println!("{}", want.to_string() == trailing.to_string()); // false
}
