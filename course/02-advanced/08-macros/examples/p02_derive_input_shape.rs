// Primer: What a DeriveInput looks like
// expect-stdout:
// User: named fields [id, name], 0 generic params
// Pair: 2 tuple fields, 0 generic params
// Unit: unit struct, 0 generic params
// Tagged: named fields [label, value], 2 generic params
// E: enum with 2 variants, 0 generic params
use syn::{Data, DeriveInput, Fields, parse_quote};

fn shape(input: &DeriveInput) -> String {
    let body = match &input.data {
        Data::Struct(s) => match &s.fields {
            Fields::Named(f) => {
                // Named fields always have Some(ident).
                let names: Vec<String> =
                    f.named.iter().map(|f| f.ident.as_ref().unwrap().to_string()).collect();
                format!("named fields [{}]", names.join(", "))
            }
            Fields::Unnamed(f) => format!("{} tuple fields", f.unnamed.len()),
            Fields::Unit => "unit struct".to_string(),
        },
        Data::Enum(e) => format!("enum with {} variants", e.variants.len()),
        Data::Union(_) => "union".to_string(),
    };
    format!("{}: {body}, {} generic params", input.ident, input.generics.params.len())
}

fn main() {
    // parse_quote! parses tokens into whatever syn type the context asks for.
    let inputs: Vec<DeriveInput> = vec![
        parse_quote! { struct User { id: u64, name: String } },
        parse_quote! { struct Pair(i32, i32); },
        parse_quote! { struct Unit; },
        parse_quote! { struct Tagged<'a, T> where T: Clone { label: &'a str, value: T } },
        parse_quote! { enum E { A, B } },
    ];
    for input in &inputs {
        println!("{}", shape(input));
    }
}
