# Primer: Macros, from macro_rules to derive

*This primer explains where macros sit in the compiler, why Rust has two kinds, and the syn, quote and doctest machinery the exercises use without the lesson stopping to explain it. The lesson follows.*

## The big picture

Some code is too repetitive to write by hand but cannot be expressed with functions and generics. A function cannot take a variable number of arguments, invent new identifiers, define a struct, or read the field names of a type. Macros can, because they run inside the compiler and produce code rather than values.

Rust has two families:

- **Declarative macros** (`macro_rules!`) match their input against patterns and paste fragments into a template. They live in your own crate and need no dependencies. `vec!`, `println!` and `matches!` are the familiar faces.
- **Procedural macros** are ordinary Rust functions that the compiler loads and runs. They receive tokens and return tokens, and can do anything a program can do in between. They come in three shapes: function-like (`sum_ints!(..)`), attribute (`#[log_calls]`) and derive (`#[derive(Describe)]`). They must live in their own crate with `proc-macro = true`.

Derive macros are how much of the ecosystem works: `serde` generates serialization code, `thiserror` generates `Error` impls, `clap` generates argument parsers. Rust has no run-time reflection over a type's fields, so this code generation at compile time is the substitute.

## Mental model

Macros run early, on tokens, before the compiler knows any types:

```text
 source text
     |  lexer
     v
 token trees      ident  punct  literal  ( group )  [ group ]  { group }
     |
     |  macro expansion   <-- macro_rules!: match a rule, substitute, re-expand
     |                    <-- proc macro:   fn(TokenStream) -> TokenStream
     v
 syntax tree (AST)
     |  name resolution, type checking, borrow checking
     v
 machine code
```

Two things follow from this picture.

First, **a macro cannot see types**. `max!` has no way to check that its arguments implement `PartialOrd`; it pastes them into an `if a >= b` and the type checker complains later, pointing into the expansion. A derive cannot ask whether a field's type implements `Debug`; it can only emit a `where T: Debug` bound and let the compiler decide.

Second, **macro arguments are code, not values**. A function evaluates its arguments once, before the call. A macro pastes the argument's tokens wherever the template mentions them, so a metavariable used twice runs twice:

```rust
fn bump(calls: &mut u32, v: i32) -> i32 {
    *calls += 1;
    v
}

// $a and $b are pasted wherever they appear: the winner runs twice.
macro_rules! max_naive {
    ($a:expr, $b:expr) => { if $a >= $b { $a } else { $b } };
}

// Bind each argument once, then compare the values.
macro_rules! max_once {
    ($a:expr, $b:expr) => {{
        let a = $a;
        let b = $b;
        if a >= b { a } else { b }
    }};
}

fn main() {
    let mut calls = 0;
    let m = max_naive!(bump(&mut calls, 4), bump(&mut calls, 9));
    println!("naive: {m} after {calls} calls"); // naive: 9 after 3 calls

    let mut calls = 0;
    let m = max_once!(bump(&mut calls, 4), bump(&mut calls, 9));
    println!("once: {m} after {calls} calls"); // once: 9 after 2 calls
}
```

▶ Run: `cargo run -p advanced-08-macros --example p01_macro_args_are_code`

Exercise 1 tests exactly this ("each argument is evaluated once"). The `let` bindings are safe to name `a` and `b` because of hygiene (lesson section 5): the caller's `a` and the macro's `a` live in different syntax contexts.

## Why Rust does it this way

- **C and C++ preprocessor macros** work on raw text before the compiler sees it. They have no hygiene (a macro's temporary can capture the caller's variable), they do not respect scopes, and a missing pair of parentheses changes operator precedence. Rust macros work on token trees, so groups stay balanced and an `$e:expr` is always one expression, and hygiene keeps locals apart.
- **Lisp** macros transform the program's own data structures. Rust's are the closest mainstream relative: token trees play the role of s-expressions.
- **Java, C# and Python** lean on run-time reflection and annotations (or decorators) to read a type's fields. Rust keeps no field metadata at run time, so derives generate the code once, at compile time, with no run-time cost.
- **Go** has no macros and uses `go generate` to write source files ahead of time.

The price: macros slow down builds (proc macros especially, since `syn` with `full` features is a large dependency compiled before your crate), errors can point into generated code, and tools such as IDEs have to expand macros to understand the code. The lesson's last section ("Choosing the tool") is the practical rule: reach for generics and traits first.

## Before the exercises

### How the exercises are wired

`src/lib.rs` swaps the exercise module for the solutions with `#[cfg(feature = "solutions")] #[path = "solutions.rs"] pub mod exercises;`. Your `#[macro_export]` macros are placed at the crate root no matter which module defines them, which is why the tests write `use advanced_08_macros::{hashmap, max};` rather than going through `exercises`.

The tests annotate results, as in `let m: i32 = max!(3);`, so that the file still compiles while the stubs expand to `todo!()`. Without the annotation `m` would get the never type `!`, and `assert_eq!(m, 3)` would fail with ``can't compare `!` with `i32` ``.

### Doctests are tests from outside your crate

Exercise 3, and the "`max!()` must not compile" rule of exercise 1, are tested by doctests: the code blocks inside `///` comments on the macros. `cargo test -p advanced-08-macros --doc` runs only those. Three facts matter:

- Each doctest is compiled like a separate crate that depends on yours. A macro must therefore reach its own helpers through `$crate::` and std through `::std::`, which is exactly what an external user needs too.
- A doctest without `fn main` is wrapped in one for you.
- A `compile_fail` doctest passes when compilation fails, for any reason. The error code in `compile_fail,E0599` is only enforced on nightly toolchains; on stable 1.97 it is ignored. So the "no getter for `cache`" doctest already passes against the stub, because the stub's `compile_error!` fails too. Watch the passing tests, not just that one.

```text
/// ```compile_fail
/// let _: i32 = advanced_08_macros::max!();   <- must not compile
/// ```
```

### Forwarding attributes in a muncher

Exercise 3 accepts `#[derive(Debug, Clone)]` before the struct name. The fragment for the inside of an attribute is `meta`, so `$(#[$m:meta])*` captures any number of outer attributes and `$(#[$m])*` writes them back out. Each muncher step has to carry them along unchanged, along with the two accumulators. Field types are captured as `$t:ty`; a `ty` may be followed by `,`, which is what keeps the `$(, $($rest:tt)*)?` tail legal.

### What a DeriveInput looks like

Exercise 4 receives a `syn::DeriveInput`, the parsed form of the item under `#[derive(..)]`. Its shape:

```text
DeriveInput
  attrs     Vec<Attribute>            #[...] on the item
  vis       Visibility                pub, pub(crate), or nothing
  ident     Ident                     the type's name
  generics  Generics                  <'a, T: Clone> plus the where clause
  data      Data
              Struct(DataStruct) -> fields: Fields
                                    Named(FieldsNamed)      named:   Punctuated<Field, Token![,]>
                                    Unnamed(FieldsUnnamed)  unnamed: Punctuated<Field, Token![,]>
                                    Unit
              Enum(DataEnum)     -> variants
              Union(DataUnion)   -> fields
```

A `Field` has `ident: Option<Ident>`: `Some` for named fields, `None` for tuple fields. `Punctuated` is a list with separators that you iterate like a `Vec`. The tests build inputs with `syn::parse_quote!`, which parses tokens into whatever syn type the context asks for (and panics if they do not parse, which is fine in tests):

```rust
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
```

▶ Run: `cargo run -p advanced-08-macros --example p02_derive_input_shape`

### Why the logic is a plain function

`field_names_impl` takes `syn` types and returns `proc_macro2::TokenStream`, not `proc_macro::TokenStream`. The `proc_macro` types only work while the compiler is running a macro; used anywhere else, such as in a test, they panic with "procedural macro API is used outside of a procedural macro". `proc_macro2` mirrors the same API and works everywhere, so the usual design is a thin `#[proc_macro_derive]` entry point that converts with `.into()` and calls a testable function, as `derive/src/lib.rs` does.

### quote! interpolation and token comparison

Inside `quote!`, `#x` inserts any value that implements `ToTokens`, and `#(#xs),*` repeats over an iterator with a separator, like `$(..),*` in `macro_rules!`. What a value turns into depends on its type: a `String` becomes a string literal, an `Ident` becomes a bare identifier. The tests compare your output with `quote!`'s through `to_string()`, which normalizes whitespace but keeps every token:

```rust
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
```

▶ Run: `cargo run -p advanced-08-macros --example p03_quote_interpolation`

So for exercise 4: collect the field names as `String`s (field index `0` becomes `"0"` with `i.to_string()`), use `#(#names),*` with the comma outside the group, and do not add tokens the expected impl lacks. The exact spacing of `to_string()` is an implementation detail of `proc_macro2`: compare two streams' strings, never a string you typed by hand.

### Errors are values: syn::Error

A derive reports problems by returning `Err(syn::Error)`, never by panicking. `syn::Error::new_spanned(tokens, msg)` takes its span from anything that converts to tokens, here the type's name, so the user's editor underlines the right word. `to_string()` gives just the message, which is what the enum and union tests check. `to_compile_error()` turns the error into tokens that invoke `compile_error!`, which the entry point returns instead of an impl:

```rust
use syn::{DeriveInput, parse_quote};

fn main() {
    let input: DeriveInput = parse_quote! { enum E { A, B } };
    // new_spanned takes its span from any tokens: here the type's name.
    let err = syn::Error::new_spanned(&input.ident, "FieldNames only supports structs");
    println!("{err}"); // FieldNames only supports structs
    // What a derive returns instead of an impl when it fails:
    println!("{}", err.to_compile_error()); // :: core :: compile_error ! { "FieldNames only supports structs" }
}
```

▶ Run: `cargo run -p advanced-08-macros --example p04_syn_error`

### Small std facts the tests lean on

- `HashMap::with_capacity(n)` guarantees room for at least `n` entries without reallocating; `capacity()` may report more, which is why the tests check `>= 3` rather than `== 3`.
- An attribute such as `#[allow(unused_mut)]` may sit on a single `let` statement. Exercise 2 needs it because `hashmap!{}` creates a `mut` map that nothing inserts into.
- `>=` needs only `PartialOrd`, which `f64` and `&str` implement (strings compare lexicographically, so `"zucchini"` is the largest of the three in the test).

## Words to know

- **token tree**: a single token, or a balanced `()`, `[]` or `{}` group of token trees. The unit macros work on.
- **metavariable**: a `$name:spec` capture in a `macro_rules!` matcher.
- **fragment specifier**: the `spec` part (`expr`, `ty`, `ident`, `tt`, `meta`, ...), which decides what is captured.
- **transcriber**: the right-hand side of a rule, the template that is pasted out.
- **expansion**: the code a macro call is replaced with.
- **hygiene**: the rule that decides which scope an identifier from a macro resolves in.
- **span**: a token's source location plus its hygiene context; it decides where errors point and what names resolve to.
- **proc-macro crate**: a crate with `proc-macro = true` that may export only macro entry points.
- **TokenStream**: a sequence of token trees; `proc_macro`'s only works inside the compiler, `proc_macro2`'s works everywhere.
- **syn / quote**: the crates that parse tokens into syntax trees and build tokens from templates.
- **doctest**: a code block in a doc comment, compiled and run by `cargo test --doc` as an outside user of the crate.

## Common misconceptions

- **"Macros are like C's `#define`."** They match token trees and respect hygiene; `$e:expr` is always one whole expression, so the classic missing-parentheses bug cannot happen. Double evaluation still can.
- **"A macro argument is a value."** It is a piece of code, pasted each time it is mentioned.
- **"A derive can check field types."** It sees only tokens. It emits bounds and lets the type checker do the checking.
- **"Proc macros run when my program runs."** They run inside the compiler, once per expansion, and leave no trace in the binary.
- **"A passing `compile_fail` test proves the right error."** It proves that some error happened; on stable the code after the comma is not checked.
- **"`#[macro_export]` exports the macro from its module."** It moves the macro to the crate root.

## Where to go next

- [The Book: Macros](https://doc.rust-lang.org/book/ch20-05-macros.html)
- [Reference: Macros by example](https://doc.rust-lang.org/reference/macros-by-example.html)
- [Reference: Procedural macros](https://doc.rust-lang.org/reference/procedural-macros.html)
- [syn on docs.rs](https://docs.rs/syn) and [quote on docs.rs](https://docs.rs/quote)
- [proc-macro2 on docs.rs](https://docs.rs/proc-macro2)
