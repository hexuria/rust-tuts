//! Procedural macros for the macros lesson (`../README.md`, sections 7 to 9).
//!
//! The code of each macro is the code shown in the lesson. Examples in
//! `../examples/` use these macros through the lesson crate's dependency on
//! this one, imported as `pm` (`use advanced_08_macros_derive as pm;`).
//!
//! This crate uses syn 2. syn 3.0 is out on crates.io, but this code has not
//! been ported to it.

// ---------------------------------------------------------------------------
// Section 7: shared imports and the function-like macro `sum_ints!`
// ---------------------------------------------------------------------------

use proc_macro::TokenStream;
use proc_macro2::{Literal, Span};
use quote::quote;
use syn::{
    parse::{Nothing, Parse, ParseStream},
    parse_macro_input,
    punctuated::Punctuated,
    Data, DeriveInput, Expr, ExprLit, Fields, ItemFn, Lit, LitStr, Token,
};

struct IntList(Punctuated<Expr, Token![,]>);

impl Parse for IntList {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        Ok(IntList(Punctuated::parse_terminated(input)?))
    }
}

#[proc_macro]
pub fn sum_ints(input: TokenStream) -> TokenStream {
    let IntList(items) = parse_macro_input!(input as IntList);
    let mut total: i128 = 0;
    for item in &items {
        match item {
            Expr::Lit(ExprLit { lit: Lit::Int(n), .. }) => match n.base10_parse::<i128>() {
                Ok(v) => total += v,
                Err(e) => return e.to_compile_error().into(),
            },
            other => {
                return syn::Error::new_spanned(other, "sum_ints! only accepts integer literals")
                    .to_compile_error()
                    .into();
            }
        }
    }
    // Unsuffixed, so the caller's context picks the integer type.
    let lit = Literal::i128_unsuffixed(total);
    quote!(#lit).into()
}

// ---------------------------------------------------------------------------
// Section 7: the attribute macros `#[log_calls]` and `#[log_calls_naive]`
// ---------------------------------------------------------------------------

#[proc_macro_attribute]
pub fn log_calls(attr: TokenStream, item: TokenStream) -> TokenStream {
    // Reject arguments: #[log_calls(anything)] is an error.
    parse_macro_input!(attr as Nothing);
    let func = parse_macro_input!(item as ItemFn);
    let ItemFn { attrs, vis, sig, block } = func;
    let fn_name = sig.ident.to_string();
    // mixed_site: these locals cannot clash with names in the user's body.
    let name = syn::Ident::new("name", Span::mixed_site());
    let result = syn::Ident::new("result", Span::mixed_site());
    quote! {
        #(#attrs)*
        #vis #sig {
            let #name = #fn_name;
            println!("enter {}", #name);
            let #result = #block;
            println!("exit {}", #name);
            #result
        }
    }
    .into()
}

/// `log_calls` without the hygiene: `name` and `result` are written directly in
/// `quote!`, so they get call-site spans and can collide with the user's names.
/// Used by the "Spans decide hygiene" quiz.
#[proc_macro_attribute]
pub fn log_calls_naive(attr: TokenStream, item: TokenStream) -> TokenStream {
    parse_macro_input!(attr as Nothing);
    let func = parse_macro_input!(item as ItemFn);
    let ItemFn { attrs, vis, sig, block } = func;
    let fn_name = sig.ident.to_string();
    quote! {
        #(#attrs)*
        #vis #sig {
            let name = #fn_name;
            println!("enter {}", name);
            let result = #block;
            println!("exit {}", name);
            result
        }
    }
    .into()
}

// ---------------------------------------------------------------------------
// Section 8: `#[derive(Describe)]` with the helper attribute `#[describe(...)]`
// ---------------------------------------------------------------------------

#[proc_macro_derive(Describe, attributes(describe))]
pub fn derive_describe(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match describe_impl(input) {
        Ok(ts) => ts.into(),
        Err(e) => e.to_compile_error().into(),
    }
}

fn describe_impl(mut input: DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let name = &input.ident;
    let fields = match &input.data {
        Data::Struct(s) => match &s.fields {
            Fields::Named(f) => &f.named,
            _ => {
                return Err(syn::Error::new_spanned(
                    &input.ident,
                    "Describe needs a struct with named fields",
                ));
            }
        },
        _ => {
            return Err(syn::Error::new(
                Span::call_site(),
                "Describe can only be derived for structs",
            ));
        }
    };

    let mut parts = Vec::new();
    for field in fields {
        let ident = field.ident.as_ref().unwrap();
        let mut label = ident.to_string();
        let mut skip = false;
        for attr in &field.attrs {
            if !attr.path().is_ident("describe") {
                continue;
            }
            attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("skip") {
                    skip = true;
                    Ok(())
                } else if meta.path.is_ident("rename") {
                    let s: LitStr = meta.value()?.parse()?;
                    label = s.value();
                    Ok(())
                } else {
                    Err(meta.error("expected `skip` or `rename = \"...\"`"))
                }
            })?;
        }
        if !skip {
            parts.push(quote! { format!("{}: {:?}", #label, self.#ident) });
        }
    }

    // Every type parameter must be Debug for the generated impl to compile.
    let type_params: Vec<_> = input.generics.type_params().map(|t| t.ident.clone()).collect();
    let where_clause = input.generics.make_where_clause();
    for t in type_params {
        where_clause.predicates.push(syn::parse_quote!(#t: ::std::fmt::Debug));
    }
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    let name_str = name.to_string();

    Ok(quote! {
        impl #impl_generics #name #ty_generics #where_clause {
            pub fn describe(&self) -> ::std::string::String {
                let parts: ::std::vec::Vec<::std::string::String> = ::std::vec![#(#parts),*];
                format!("{} {{ {} }}", #name_str, parts.join(", "))
            }
        }
    })
}

// ---------------------------------------------------------------------------
// Exercise 4 (section 9): `#[derive(FieldNames)]`. The same logic, as a
// testable function, is `field_names_impl` in ../src/solutions.rs.
// ---------------------------------------------------------------------------

#[proc_macro_derive(FieldNames)]
pub fn derive_field_names(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match field_names_impl(input) {
        Ok(ts) => ts.into(),
        Err(e) => e.to_compile_error().into(),
    }
}

fn field_names_impl(input: DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let names: Vec<String> = match &input.data {
        Data::Struct(s) => match &s.fields {
            Fields::Named(f) => f
                .named
                .iter()
                .map(|f| f.ident.as_ref().unwrap().to_string())
                .collect(),
            Fields::Unnamed(f) => (0..f.unnamed.len()).map(|i| i.to_string()).collect(),
            Fields::Unit => Vec::new(),
        },
        _ => {
            return Err(syn::Error::new_spanned(
                &input.ident,
                "FieldNames only supports structs",
            ));
        }
    };
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    Ok(quote! {
        impl #impl_generics #name #ty_generics #where_clause {
            pub fn field_names() -> &'static [&'static str] {
                &[#(#names),*]
            }
        }
    })
}
