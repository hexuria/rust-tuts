*Advanced Rust · Deep dive 8 of 9*

# Macros: from macro\_rules to derive

How the compiler matches and expands `macro_rules!`, why hygiene behaves the way it does, and how to write function-like, attribute and derive procedural macros that give good errors. The `macro_rules!` snippets were compiled with rustc 1.97 on the 2024 edition (paste them into the [Rust Playground](https://play.rust-lang.org/?edition=2024)); the proc macros were built against syn 2.0.119, quote 1.0.47 and proc-macro2 1.0.107.

**Sections:** [1 · Matching](#s1) · [2 · Fragments](#s2) · [3 · Repetition](#s3) · [4 · Munchers](#s4) · [5 · Hygiene](#s5) · [6 · Built-ins](#s6) · [7 · Proc macros](#s7) · [8 · Derives](#s8) · [9 · Exercises](#s9) · [10 · Cheat sheet](#s10)

<a id="s1"></a>

## How macro\_rules matching works

A `macro_rules!` macro is an ordered list of rules, each written `(matcher) => { transcriber }`. By the time a macro sees its input, the source has already been lexed into *token trees*: single tokens, or a balanced `()`, `[]` or `{}` group holding more token trees. The macro never sees characters, only tokens.

Expansion tries the rules from top to bottom and uses the first one whose matcher accepts the *whole* input. There is no scoring and no search for the most specific rule.

**Quiz:** Both macros have the same two rules in a different order. What does this print?

```rust
macro_rules! which {
    ($e:expr) => { "expr" };
    ($i:ident) => { "ident" };
}
macro_rules! which_rev {
    ($i:ident) => { "ident" };
    ($e:expr) => { "expr" };
}
fn main() {
    let x = 1;
    let _ = x;
    println!("{} {}", which!(x), which_rev!(x));
}
```

- **A.** `expr ident`
- **B.** `ident ident`, because `ident` is the more specific rule
- **C.** It fails to compile: `x` matches both rules, so the call is ambiguous

<details>
<summary>Answer</summary>

**A.** `expr ident`

Right. `x` is a valid expression, so `which!` stops at its first rule. Only `which_rev!`, which lists `ident` first, reaches the ident rule. Order specific rules before general ones.

</details>

### No backtracking once a fragment parser starts

Matching a literal token, an `ident`, a `lifetime` or a `tt` is a cheap check. Matching `expr`, `ty`, `pat` and the other syntax fragments hands the tokens to the real Rust parser. The matcher first asks whether the next token *can begin* that fragment. If it can, the parser commits, and a parse failure is a hard error rather than a reason to try the next rule.

```rust
macro_rules! m {
    ($e:expr) => { "expr" };
    (match) => { "keyword" };
}
fn main() {
    println!("{}", m!(match));
}
```

```text
error: expected expression, found end of macro arguments
 --> 02_no_backtrack.rs:7:28
  |
3 |     ($e:expr) => { "expr" };
  |      ------- while parsing argument for this `expr` macro fragment
...
7 |     println!("{}", m!(match));
  |                       -----^ expected expression
  |                       |
  |                       while parsing this `match` expression
```

`match` can begin an expression, so the parser starts a `match` expression, runs out of tokens and errors. The `(match)` rule is never tried. Change the keyword to `struct`, which cannot begin an expression, and the same macro returns `"keyword"`, because the `expr` rule is rejected before any parsing happens. The fix in both cases is to put literal-token rules first.

### Local ambiguity

Inside one matcher the engine moves through the input once, left to right, without lookahead past the current token. If a token could be consumed by two different matcher positions, it gives up:

```rust
macro_rules! last {
    ($($i:ident)* $j:ident) => { stringify!($j) };
}
fn main() {
    println!("{}", last!(a b c));
}
```

```text
error: local ambiguity when calling macro `last`: multiple parsing options: built-in NTs ident ('i') or ident ('j').
```

Matching the last element of a list is a job for recursion (Section 4), or for a syntax where the special element comes first.

### Delimiters and position

The matcher does not care whether you call `m!(..)`, `m![..]` or `m!{..}`. The surrounding parser does. At item position, a parenthesised or bracketed call needs a trailing semicolon; a braced one does not:

```rust
macro_rules! make_fn { ($n:ident) => { fn $n() -> i32 { 1 } }; }
make_fn!(one)
make_fn!{two}
fn main() { println!("{}", one() + two()); }
```

```text
error: macros that expand to items must be delimited with braces or followed by a semicolon
```

The output of a macro is parsed according to where the call sits: as an expression, a pattern, a type, one or more statements, or one or more items. In expression position the expansion must be exactly one expression. A transcriber that emits `let a = 1; a + 1` fails there with `` error: macro expansion ignores `a` and any tokens following `` (plus a deny-by-default `semicolon_in_expressions_from_macros` error). Wrap the body in an extra pair of braces so it expands to a block expression:

```rust
macro_rules! two_stmts { () => {{ let a = 1; a + 1 }}; }
fn main() {
    let x = two_stmts!();
    assert_eq!(x, 2);
    println!("{x}");
}
```

**Quiz:** `two!` expands to the literal `2`. What happens with `f`?

```rust
macro_rules! two { () => { 2 } }
fn f() -> i32 { two!{} - 1 }
```

- **A.** `f()` returns `1`
- **B.** `f()` returns `-1`: the macro is a statement and `- 1` is the tail expression
- **C.** It does not compile: `error[E0308]: mismatched types`, expected `()`, found integer

<details>
<summary>Answer</summary>

**C.** It does not compile: `error[E0308]: mismatched types`, expected `()`, found integer

Right. A braced macro call at the start of a statement is parsed as a statement on its own, just like a `{ 2 }` block would be. A non-tail expression statement must have type `()`, so `2` is rejected. `two!() - 1` or `(two!{}) - 1` both return 1.

</details>

### Pitfalls

- A catch-all rule such as `($($t:tt)*)` placed first shadows every rule after it. Put it last.
- A rule with a syntax fragment (`expr`, `ty`, `pat`) before a literal-token rule can turn a would-be match into a hard parse error.
- Expression macros that need statements must emit a block: `{{ ... }}` in the transcriber (one pair for the rule, one for the block).
- Use parentheses or brackets for expression-like macros; braces change how the call is parsed at statement start.

<a id="s2"></a>

## Fragment specifiers and follow sets

A metavariable is written `$name:spec`. The specifier decides what the matcher accepts and also what may legally follow it in the matcher. The second part exists so that future additions to Rust syntax cannot change how existing macros parse.

| Specifier | Matches | May be followed by |
|---|---|---|
| `expr`, `expr_2021` | An expression. In edition 2024 `expr` also matches `_` and `const { .. }`. | `=>` `,` `;` |
| `stmt` | A statement without its trailing semicolon | `=>` `,` `;` |
| `pat` | A pattern, including top-level `a \| b` | `=>` `,` `=` `if` `in` |
| `pat_param` | A pattern without top-level `\|` | as `pat`, plus `\|` |
| `ty`, `path` | A type; a path such as `std::vec::Vec<u8>` | `{` `[` `=>` `,` `>` `=` `:` `;` `\|` `as` `where` |
| `ident`, `lifetime`, `literal`, `tt`, `block`, `item`, `meta` | An identifier; `'a`; a literal, including `-1`; any single token tree; `{ .. }`; an item; attribute contents | Anything |
| `vis` | A visibility such as `pub(crate)`, possibly empty | `,`, an identifier, or a type |

Break a follow-set rule and the error comes at the definition, whether or not the macro is ever called. The note lists exactly what is allowed:

```rust
macro_rules! pair { ($a:expr $b:expr) => { ($a, $b) }; }
```

```text
error: `$a:expr` is followed by `$b:expr`, which is not allowed for `expr` fragments
 --> 07_follow_set.rs:1:30
  |
1 | macro_rules! pair { ($a:expr $b:expr) => { ($a, $b) }; }
  |                              ^^^^^^^ not allowed after `expr` fragments
  |
  = note: allowed there are: `=>`, `,` or `;`
```

The usual fixes are a separator (`$a:expr, $b:expr`), a different fragment (`$a:tt` if a single token is enough), or wrapping the fragment in a group (`($a:expr) $b:expr`, since a group may be followed by anything).

### Patterns: pat versus pat\_param

Since edition 2021, `pat` swallows `|` alternatives, so it cannot be followed by `|`. The compiler suggests the fix itself:

```rust
macro_rules! bad { ($($p:pat)|+) => {}; }
```

```text
error: `$p:pat` is followed by `|`, which is not allowed for `pat` fragments
 --> 10b_pat_follow.rs:1:30
  |
1 | macro_rules! bad { ($($p:pat)|+) => {}; }
  |                       ------ ^ not allowed after `pat` fragments
  |                       |
  |                       help: try a `pat_param` fragment specifier instead: `$p:pat_param`
```

```rust
macro_rules! is_any { ($v:expr, $($p:pat_param)|+) => { matches!($v, $($p)|+) }; }
macro_rules! is_pat { ($v:expr, $p:pat) => { matches!($v, $p) }; }
fn main() {
    assert!(is_any!(3, 1 | 2 | 3));
    assert!(is_pat!(3, 1 | 2 | 3));
    assert!(!is_pat!(4, 1..=3));
    println!("ok");
}
```

### The edition 2024 change to expr

In edition 2024, `expr` also matches the underscore expression `_` and inline `const { .. }` blocks. If an existing macro relied on those tokens falling through to a later rule, switch the fragment to `expr_2021`, which keeps the old behaviour. The migration lint `edition_2024_expr_fragment_specifier` (part of the `rust_2024_compatibility` group that `cargo fix --edition` uses) suggests exactly that rewrite for every `$e:expr` in a 2021 crate, whether or not the behaviour would actually change, so review its edits.

**Quiz:** This file is compiled with edition 2024. What does it print?

```rust
macro_rules! new_expr { ($e:expr) => { "expr" }; (_) => { "underscore" }; }
macro_rules! old_expr { ($e:expr_2021) => { "expr" }; (_) => { "underscore" }; }
fn main() {
    println!("{} {}", new_expr!(_), old_expr!(_));
}
```

- **A.** `underscore underscore`
- **B.** `expr expr`
- **C.** `expr underscore`

<details>
<summary>Answer</summary>

**C.** `expr underscore`

Right. Under 2024 rules `_` is an expression, so `new_expr!` takes its first rule. `expr_2021` rejects `_`, so `old_expr!` falls through to the literal `(_)` rule.

</details>

### Captured fragments are opaque

Once tokens are captured as `expr`, `ty`, `literal` or another syntax fragment, they travel as a single sealed node. A macro that receives it can match it with a fragment of the same kind, but not with literal tokens. Only `ident`, `lifetime` and `tt` captures stay transparent.

**Quiz:** `inner!` has a special rule for the token `1`. What do the two forwarding macros return?

```rust
macro_rules! inner { (1) => { "literal one" }; ($e:expr) => { "some expr" }; }
macro_rules! via_expr { ($e:expr) => { inner!($e) }; }
macro_rules! via_tt { ($t:tt) => { inner!($t) }; }
```

- **A.** `via_expr!(1)` gives `"literal one"` and `via_tt!(1)` gives `"literal one"`
- **B.** `via_expr!(1)` gives `"some expr"` and `via_tt!(1)` gives `"literal one"`
- **C.** Both give `"some expr"`

<details>
<summary>Answer</summary>

**B.** `via_expr!(1)` gives `"some expr"` and `via_tt!(1)` gives `"literal one"`

Right. The `expr` capture is forwarded as an opaque expression node, which no longer looks like the token `1`, so only the `$e:expr` rule fits. A `tt` capture forwards the raw token. A `$l:literal` capture behaves like `expr` here: it also gives `"some expr"`.

</details>

A few more fragments in action. Note that `vis` can match nothing, and `literal` accepts a leading minus sign:

```rust
macro_rules! lit { ($l:literal) => { stringify!($l) }; }
macro_rules! vis_fn { ($v:vis fn $n:ident) => { $v fn $n() {} }; }
macro_rules! meta_attr { (#[$m:meta] $i:item) => { #[$m] $i }; }
macro_rules! path_ { ($p:path) => { <$p>::default() }; }
mod inner { vis_fn!(pub fn visible); vis_fn!(fn private); pub fn call() { private() } }
meta_attr!(#[derive(Debug, Default)] struct S { a: u8 });
fn main() {
    assert_eq!(lit!(-1), "-1");
    inner::visible();
    let s: S = path_!(S);
    assert_eq!(format!("{s:?}"), "S { a: 0 }");
    let v: Vec<u8> = path_!(std::vec::Vec<u8>);
    assert!(v.is_empty());
}
```

### Pitfalls

- Follow-set errors are reported at the definition, so an unused macro can still break the build.
- `$t:ty` cannot be followed by `+`. To accept a bound list, put an allowed token after the type and capture the bounds as tokens: `($t:ty : $($bound:tt)+)`.
- Forwarding an `expr` to a macro that matches literal tokens silently picks a different rule. Forward `tt` instead.
- Edition upgrades can change which rule a call hits. Use `expr_2021` if `_` or `const {}` must fall through.

<a id="s3"></a>

## Repetition

A repetition is written `$( ... ) sep op`. The operator is `*` (zero or more), `+` (one or more) or `?` (zero or one). The optional separator is a single token; `?` takes none, and `$($x:ident),?` is rejected with `` the `?` macro repetition operator does not take a separator ``.

In the transcriber, every metavariable must be used at the same repetition depth it was captured at. Use a repeated variable outside its repetition and you get `` error: variable `x` is still repeating at this depth ``. Write a repetition that contains no repeated variable and you get `error: attempted to repeat an expression containing no syntax variables matched as repeating at this depth`: the compiler needs at least one variable to know how many times to loop.

**Quiz:** Two lists are zipped in one repetition. What happens with this call?

```rust
macro_rules! zip { ($($a:ident),* ; $($b:ident),*) => { [$(($a, $b)),*] }; }
fn main() { let (x, y, z, p, q) = (1, 2, 3, 4, 5); let _ = zip!(x, y ; p, q, z); }
```

- **A.** It compiles; the extra `z` is dropped, like `Iterator::zip`
- **B.** Compile error: `` meta-variable `a` repeats 2 times, but `b` repeats 3 times ``

<details>
<summary>Answer</summary>

**B.** Compile error: `` meta-variable `a` repeats 2 times, but `b` repeats 3 times ``

Right. Variables in the same repetition advance in lockstep and must have the same count. The error points at the transcriber repetition. Note this is checked per call, so `zip!(x, y ; p, q)` works fine.

</details>

### Nesting, and outer variables inside inner repetitions

Repetitions nest. A variable captured at depth 1 may be used inside a depth 2 transcriber repetition, where it is repeated for every inner item:

```rust
macro_rules! matrix {
    ($([$($x:expr),* $(,)?]),* $(,)?) => { vec![$(vec![$($x),*]),*] };
}
macro_rules! tag_all {
    ($($tag:ident: $($v:expr),+);+) => { vec![$($( (stringify!($tag), $v) ),+),+] };
}
fn main() {
    let m = matrix!([1, 2], [3, 4,],);
    assert_eq!(m, vec![vec![1, 2], vec![3, 4]]);
    let t = tag_all!(a: 1, 2; b: 3);
    assert_eq!(t, vec![("a", 1), ("a", 2), ("b", 3)]);
    println!("{m:?} {t:?}");
}
```

```text
[[1, 2], [3, 4]] [("a", 1), ("a", 2), ("b", 3)]
```

### Trailing separators

**Quiz:** Does this call compile?

```rust
macro_rules! strict { ($($x:expr),*) => { [$($x),*] }; }
fn main() { let _ = strict![1, 2, 3,]; }
```

- **A.** Yes: the trailing comma is ignored, as in a function call
- **B.** No: `unexpected end of macro invocation`, while trying to match `$x:expr`

<details>
<summary>Answer</summary>

**B.** No: `unexpected end of macro invocation`, while trying to match `$x:expr`

Right. `$(...),*` means items separated by commas. After the third comma the matcher expects another expression and hits the end. Add `$(,)?` after the repetition to accept an optional trailing comma.

</details>

Writing the separator inside the group, as `$($x:expr,)*`, is a different grammar: a comma is then required after *every* item, so `every![1, 2]` fails while `every![1, 2,]` works. The `?` operator is handy for optional pieces; here an optional port overrides a default:

```rust
macro_rules! addr {
    ($host:literal $(: $port:literal)?) => {
        format!("{}:{}", $host, [80u16 $(, $port)?].last().unwrap())
    };
}
fn main() {
    assert_eq!(addr!("example.org"), "example.org:80");
    assert_eq!(addr!("localhost": 8080), "localhost:8080");
}
```

### Counting

Stable Rust has no built-in count. The `${count(x)}` metavariable expression exists but is unstable (`error[E0658]: meta-variable expressions are unstable`). Two idioms cover it. The recursive one is easy to read but uses one level of recursion per token. The slice one replaces each token with `()` and asks for the slice length, which is a constant expression and does not recurse at all:

```rust
macro_rules! count_rec {
    () => { 0usize };
    ($head:tt $($tail:tt)*) => { 1usize + count_rec!($($tail)*) };
}
macro_rules! replace_expr { ($_t:tt $sub:expr) => { $sub }; }
macro_rules! count_slice {
    ($($t:tt)*) => { <[()]>::len(&[$(replace_expr!($t ())),*]) };
}
const N: usize = count_slice!(a b c d);
fn main() {
    assert_eq!(count_rec!(a b c), 3);
    assert_eq!(count_slice!(a b c d e), 5);
    assert_eq!(N, 4);
    let arr = [0u8; count_slice!(x y)];
    assert_eq!(arr.len(), 2);
}
```

`count_slice!` handles 200 tokens without complaint; `count_rec!` hits the recursion limit on the same input (next section).

### Pitfalls

- `$($x:expr),*` rejects a trailing comma. Add `$(,)?` to every list-like macro.
- Two variables in one transcriber repetition must have identical counts on every call.
- A transcriber repetition with no repeated variable inside is an error even if it is meant to emit fixed tokens. Mention a variable (as `replace_expr!` does) to drive it.
- Recursive counting is limited by `recursion_limit`; prefer the slice idiom for long inputs.

<a id="s4"></a>

## Recursion and tt munchers

A macro may call itself. Each nested call counts toward the crate's `recursion_limit`, which defaults to 128. Exceed it and the compiler tells you how to raise it:

```text
error: recursion limit reached while expanding `count_rec!`
```

The help line suggests `#![recursion_limit = "256"]` at the crate root, which makes `count_rec!` work on 200 tokens. Raising the limit is fine for a known input size, but it is better to design macros whose depth does not grow with input length.

### The incremental tt muncher

When the input is too irregular for a single repetition, peel off one piece at a time: match a known prefix, emit or accumulate something for it, and recurse on the rest captured as `$($rest:tt)*`. Because `tt` matches anything, the remainder never has to be parsed until the next step.

The macro below accepts `key = value` pairs where the value is a literal or a bracketed list. The accumulator lives in a `[...]` group that each step appends to. Rules that begin with a marker such as `@munch` are *internal rules*: implementation details that share the macro's name.

```rust
macro_rules! config {
    // Internal rules come first so that the catch-all entry rule cannot steal them.
    (@munch [$($acc:tt)*]) => { vec![$($acc)*] };
    (@munch [$($acc:tt)*] $k:ident = $v:literal $(, $($rest:tt)*)?) => {
        config!(@munch [$($acc)* (stringify!($k), $v.to_string()),] $($($rest)*)?)
    };
    (@munch [$($acc:tt)*] $k:ident = [$($item:literal),* $(,)?] $(, $($rest:tt)*)?) => {
        config!(@munch [$($acc)* (stringify!($k), [$($item.to_string()),*].join(",")),] $($($rest)*)?)
    };
    // Public entry point.
    ($($input:tt)*) => { config!(@munch [] $($input)*) };
}
fn main() {
    let c: Vec<(&str, String)> = config! {
        name = "server",
        port = 8080,
        tags = ["a", "b"],
        debug = true,
    };
    println!("{c:?}");
    assert_eq!(c[2], ("tags", "a,b".to_string()));
}
```

```text
[("name", "server"), ("port", "8080"), ("tags", "a,b"), ("debug", "true")]
```

Two details carry the design. `$(, $($rest:tt)*)?` after each value consumes the comma when there is one, so a trailing comma simply leaves an empty remainder. And every pair costs one recursion level, with the accumulator re-matched each time, so a muncher is quadratic in token count and bounded by the recursion limit. That is fine for configuration-sized inputs, not for thousands of items.

**Quiz:** The internal rule is listed after the entry rule. What happens?

```rust
macro_rules! bad {
    ($($input:tt)*) => { bad!(@munch $($input)*) };
    (@munch) => { 0 };
}
fn main() { let _ = bad!(); }
```

- **A.** Recursion limit error: `` recursion limit reached while expanding `bad!` ``
- **B.** It returns `0`: the `@munch` rule is more specific
- **C.** Compile error at the definition: the rules overlap

<details>
<summary>Answer</summary>

**A.** Recursion limit error: `` recursion limit reached while expanding `bad!` ``

Right. `bad!(@munch)` is matched by the first rule again (`$($input:tt)*` accepts anything), which produces `bad!(@munch @munch)`, and so on until the limit. Overlapping rules are legal; order is the only tie-breaker.

</details>

### A small DSL without recursion

Not every DSL needs a muncher. When each line has the same shape, one repetition is enough. Matching is on tokens, so arrow-like syntax works as long as the input lexes the same way as the matcher:

```rust
macro_rules! state_machine {
    (
        $name:ident { $($state:ident),+ $(,)? }
        $( $from:ident --$event:ident--> $to:ident; )*
    ) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        enum $name { $($state),+ }
        impl $name {
            fn on(self, event: &str) -> Option<Self> {
                match (self, event) {
                    $( ($name::$from, stringify!($event)) => Some($name::$to), )*
                    _ => None,
                }
            }
        }
    };
}
state_machine! {
    Door { Closed, Open, Locked }
    Closed --open--> Open;
    Open --close--> Closed;
    Closed --lock--> Locked;
    Locked --unlock--> Closed;
}
fn main() {
    let d = Door::Closed;
    assert_eq!(d.on("open"), Some(Door::Open));
    assert_eq!(d.on("lock").and_then(|d| d.on("open")), None);
}
```

### Pitfalls

- Put internal `@rules` before any catch-all rule, or every internal call re-enters the entry point.
- Internal rules are reachable by users (`config!(@munch [] ...)` compiles). Treat them as unstable API or move them to a `#[doc(hidden)]` helper macro.
- Muncher depth equals input length. Long inputs need a higher `recursion_limit` in the *caller's* crate, which is a poor experience for library users.
- Error messages from deep munchers point at the innermost failing step. Add a final rule that matches leftovers and emits `compile_error!` (Section 6).

<a id="s5"></a>

## Hygiene, scoping and export

`macro_rules!` uses *mixed-site* hygiene. Local variables, labels and `$crate` are resolved where the macro is *defined*. Everything else (functions, types, modules, fields, methods, other macros) is resolved where it is *invoked*. Each expansion gets its own syntax context, so a `let x` in a transcriber is a different `x` from any `x` the caller writes:

```rust
macro_rules! make_x { () => { let x = 1; }; }
fn main() {
    make_x!();
    println!("{x}");
}
```

```text
error[E0425]: cannot find value `x` in this scope
 --> 18_hygiene_local.rs:4:16
  |
4 |     println!("{x}");
  |                ^ not found in this scope
  |
help: an identifier with the same name is defined here, but is not accessible due to macro hygiene
```

To share a name, let the caller supply it. An identifier that arrives through `$name:ident` carries the caller's context. Items and fields are not hygienic, so a `fn` defined in a macro is visible to the caller. Hygiene also protects the caller's expressions from the macro's own locals:

```rust
macro_rules! make_var { ($name:ident) => { let $name = 1; }; }
macro_rules! make_fn { () => { fn helper() -> i32 { 42 } }; }
macro_rules! shadow_safe {
    ($e:expr) => {{ let x = 10; x + $e }};
}
fn main() {
    make_var!(x);
    make_fn!();
    assert_eq!(x, 1);
    assert_eq!(helper(), 42);
    // The macro's own `x` does not capture the caller's `x` inside $e.
    let x = 1;
    assert_eq!(shadow_safe!(x * 2), 12);
}
```

**Quiz:** The macro body mentions `y`, and the caller has a `y` in scope at the call site. What happens?

```rust
macro_rules! double_y { () => { y * 2 }; }
fn main() {
    let y = 3;
    println!("{}", double_y!());
}
```

- **A.** Compile error: `` error[E0425]: cannot find value `y` in this scope ``
- **B.** It prints `6`

<details>
<summary>Answer</summary>

**A.** Compile error: `` error[E0425]: cannot find value `y` in this scope ``

Right. Local variables resolve at the definition site, and at the definition (crate top level) there is no `y`. The compiler even adds `help: an identifier with the same name exists, but is not accessible due to macro hygiene`. Define the macro inside `main` after `let y`, or pass `y` in as an `ident`, and it prints 6.

</details>

### $crate

Function and type paths resolve at the call site, so an exported macro that calls `helper()` breaks in any crate that has not imported `helper` (`` error[E0425]: cannot find function `helper` in this scope ``). Write `$crate::helper` instead. `$crate` expands to the defining crate whatever name the user gave it in `Cargo.toml`, which is also how `#[doc(hidden)] pub mod __private` helpers are reached:

```rust
// Library crate `mylib`
pub fn helper(x: i32) -> i32 { x * 10 }
#[doc(hidden)]
pub mod __private { pub fn secret() -> &'static str { "secret" } }

#[macro_export]
macro_rules! scaled { ($e:expr) => { $crate::helper($e) }; }

#[macro_export]
macro_rules! uses_private { () => { $crate::__private::secret() }; }
```

```rust
// Binary crate, linked with mylib under its own name and again as `renamed`
use mylib::{scaled, uses_private};
fn main() {
    assert_eq!(scaled!(4), 40);
    assert_eq!(uses_private!(), "secret");
    assert_eq!(renamed::scaled!(1), 10);
}
```

### Textual scope, macro\_use and macro\_export

A `macro_rules!` definition is visible from the point it appears to the end of the enclosing module, textually, like a `let`. Use it earlier in the file and you get `` error: cannot find macro `early` in this scope ``, with a note that a macro of that name appears later. The scope ends with the module unless the module is marked `#[macro_use]`, which extends it into the rest of the parent:

```rust
#[macro_use]
mod macros {
    macro_rules! hello { () => { "hello" }; }
}
mod later {
    pub fn f() -> &'static str { hello!() }
}
mod util {
    macro_rules! twice { ($e:expr) => { $e * 2 }; }
    pub(crate) use twice;
}
mod other {
    pub fn f() -> i32 { crate::util::twice!(21) }
}
fn main() {
    assert_eq!(later::f(), "hello");
    assert_eq!(other::f(), 42);
}
```

The `pub(crate) use twice;` line gives the macro an ordinary path, so it can be imported and named like any item. `#[macro_export]` does something more drastic: it places the macro at the crate root, for this crate and for dependents, no matter how deeply it is defined.

**Quiz:** `exported` is defined inside `mod deep` with `#[macro_export]`. Does the call compile?

```rust
mod deep {
    #[macro_export]
    macro_rules! exported { () => { "exported" }; }
}
fn main() { let _ = deep::exported!(); }
```

- **A.** Yes, `deep::exported!()` is its path
- **B.** No: `` error[E0433]: cannot find `exported` in `deep` ``

<details>
<summary>Answer</summary>

**B.** No: `` error[E0433]: cannot find `exported` in `deep` ``

Right. `#[macro_export]` puts the macro at the crate root, so its path is `crate::exported!` (or `mylib::exported!` from outside), and it is not reachable through `deep`.

</details>

Declarative macros 2.0 (`pub macro m() { .. }`), with real module scoping and definition-site hygiene, are still unstable: `` error[E0658]: `macro` is experimental ``.

### Pitfalls

- A macro that should introduce a variable for the caller must take its name as `$name:ident`.
- Every function, type or module path in an exported macro should start with `$crate::` or `::std::`; a bare path is resolved in the user's scope.
- `#[macro_export]` flattens to the crate root, so two exported macros with the same name in different modules fail with `` error[E0428]: the name `same` is defined multiple times ``.
- Order matters within a file: define (or `#[macro_use]`-import) a macro before the first use.

<a id="s6"></a>

## Built-in macros worth knowing

A handful of compiler built-ins do jobs that ordinary code cannot, and they combine well with your own macros.

```rust
const GREETING: &str = include_str!("greeting.txt");
macro_rules! show { ($e:expr) => { format!("{} = {:?}", stringify!($e), $e) }; }
fn main() {
    assert_eq!(stringify!(1   +   2), "1 + 2");
    assert_eq!(concat!("a", 1, 2.5, true, 'c'), "a12.5truec");
    assert_eq!(show!(2 * 21), "2 * 21 = 42");
    assert_eq!(GREETING, "hello from a file");
    assert!(matches!(Some(3), Some(n) if n > 2));
    debug_assert!(1 + 1 == 2, "never fails");
    let s = std::fmt::format(format_args!("{}-{}", 1, 2));
    assert_eq!(s, "1-2");
}
```

- `stringify!` turns tokens into a string without evaluating them; whitespace is normalized, and the exact spacing is not guaranteed across compiler versions, so do not compare it in tests you care about.
- `concat!` takes literals only. `concat!("x = ", x)` fails with `error: expected a literal`.
- `include_str!` and `include_bytes!` read a file relative to the current source file, at compile time.
- `format_args!` is the allocation-free core under `format!`, `println!` and `write!`: it produces a `fmt::Arguments` that borrows its arguments.

**Quiz:** `here!()` is defined on line 1 and called on line 3, column 21. What does it report?

```rust
macro_rules! here { () => { (file!(), line!(), column!()) }; }
fn main() {
    let (f, l, c) = here!();
    println!("{f}:{l}:{c}");
}
```

- **A.** `(1, ...)`: the line where `line!()` is written
- **B.** `(3, 21)`: the location of the outermost call

<details>
<summary>Answer</summary>

**B.** `(3, 21)`: the location of the outermost call

Right. `line!`, `column!` and `file!` report the location of the first macro invocation leading up to them, which is what makes them useful inside logging and assertion macros.

</details>

### compile\_error! for custom diagnostics

A rule that emits `compile_error!` turns an unsupported input into a clear message instead of an obscure type error deep in the expansion:

```rust
macro_rules! bits {
    (8) => { u8 };
    (16) => { u16 };
    ($other:literal) => { compile_error!(concat!("unsupported width: ", stringify!($other))) };
}
fn main() {
    let _a: bits!(8) = 1;
    let _b: bits!(12) = 1;
}
```

```text
error: unsupported width: 12
```

The span points at the `compile_error!` in the rule and notes the invocation. Follow-on errors can still appear (here an E0308, because the failed expansion stands in for a type), but the first message is yours.

### cfg! versus #[cfg]

`#[cfg(..)]` removes code before type checking. `cfg!(..)` is just a boolean expression, so both branches of an `if cfg!(..)` must compile:

```rust
#[cfg(any())]
fn never_compiled() -> i32 { this_does_not_exist() }
fn main() {
    if cfg!(any()) {
        let _: i32 = "not a number";
    }
}
```

The `#[cfg(any())]` function (`any()` with no arguments is always false) is never checked, so its call to a missing function is fine. The `cfg!` branch is dead at run time but still type checked, and fails with `error[E0308]: mismatched types`.

### Pitfalls

- `concat!` and `include_str!` need literals; a `const` or a variable does not work.
- Use `#[cfg]`, not `cfg!`, when the disabled code would not compile on the current target.
- `debug_assert!` disappears in release builds, side effects included.
- Do not assert on the exact output of `stringify!`; the pretty printer's spacing changes between releases.

<a id="s7"></a>

## Function-like and attribute proc macros

A procedural macro is a Rust function that the compiler loads and runs during expansion. It lives in a crate with `proc-macro = true` under `[lib]`, and that crate may export nothing else:

```text
error: `proc-macro` crate types currently cannot export any items other than functions tagged with `#[proc_macro]`, `#[proc_macro_derive]`, or `#[proc_macro_attribute]`
```

The entry points take and return `proc_macro::TokenStream`, which exists only inside the compiler. Everything else uses `proc_macro2::TokenStream`, a mirror type that also works in unit tests; `syn` parses tokens into syntax trees and `quote!` builds tokens back. The examples here use syn 2.0.119 (features `full` and `extra-traits`), quote 1.0.47 and proc-macro2 1.0.107.

### A function-like macro with a custom parser

`sum_ints!(1, 2, 3)` adds integer literals at compile time. A small type implementing `syn::parse::Parse` describes the input grammar, and `parse_macro_input!` turns a parse failure into a compile error and returns early. The import block at the top is shared by every macro in this section and the next (`format_ident!` builds identifiers such as `get_width` from pieces):

```rust
use proc_macro::TokenStream;
use proc_macro2::{Literal, Span};
use quote::{format_ident, quote};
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
```

`syn::Error::new_spanned` attaches the message to the offending tokens, and `to_compile_error()` turns it into a `compile_error!` invocation carrying that span. The user sees an ordinary diagnostic pointing into their own code:

```text
error: sum_ints! only accepts integer literals
 --> play/examples/fail_sum_str.rs:1:43
  |
1 | fn main() { let _: i32 = pm::sum_ints!(1, x, 3); }
  |                                           ^
```

Grammar errors come from syn for free: `sum_ints!(1 2)` reports `` error: expected `,` `` under the `2`. One subtle point: interpolating an `i128` variable directly with `quote!(#total)` emits a *suffixed* literal (`6i128`), so `let small: u8 = ...` fails with `` expected `u8`, found `i128` ``. `Literal::i128_unsuffixed` leaves the type to inference, which is why `let small: u8 = sum_ints!(1, 2, 3);` works.

### An attribute macro: #[log\_calls]

An attribute macro receives two streams: the attribute's arguments and the item it is attached to. Its output *replaces* the item. This one prints on entry and exit:

```rust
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
```

Applied to `fn add(a: i32, b: i32) -> i32 { a + b }`, this roughly expands to the following (minus the hygiene on `name` and `result`, which plain source cannot express). The hand-written version prints the same two lines and returns the same value:

```rust
fn add(a: i32, b: i32) -> i32 {
    let name = "add";
    println!("enter {}", name);
    let result = { a + b };
    println!("exit {}", name);
    result
}
```

Bad input gets precise errors without extra code: `#[log_calls(verbose)]` fails with `error: unexpected token` under `verbose` (from `Nothing`), and putting the attribute on a struct fails with `` error: expected `fn` `` (from parsing `ItemFn`). On an `async fn` the wrapper code becomes part of the async body, so it runs when the future is polled, not when it is created.

**Quiz:** The function returns early. What does `early(5)` print?

```rust
#[log_calls]
fn early(x: i32) -> i32 {
    if x > 0 {
        return x; // leaves the function directly
    }
    0
}
```

- **A.** `enter early` then `exit early`
- **B.** Only `enter early`
- **C.** Nothing: the attribute is not applied to functions containing `return`

<details>
<summary>Answer</summary>

**B.** Only `enter early`

Right. The original body is pasted in as a block expression, and `return` inside a block returns from the enclosing function, skipping the exit line. `?` behaves the same way. To log every exit, run the body in a closure or an inner function, or use a guard value whose `Drop` prints.

</details>

### Spans decide hygiene

Identifiers created by `quote!` get `Span::call_site()`, which behaves as if the user had typed them. That is what you want for items the user will name, and wrong for private locals. The macro above uses `Span::mixed_site()`, which gives locals the same hygiene as `macro_rules!`. Here is the naive version, with plain `name` and `result` written inside `quote!`:

**Quiz:** `log_calls_naive` is identical to `log_calls` except that `name` and `result` are written directly in `quote!`. What does `greet_naive("Ana")` return?

```rust
#[log_calls_naive]
fn greet_naive(name: &str) -> String {
    format!("hi {name}")
}
```

- **A.** `"hi greet_naive"`
- **B.** `"hi Ana"`
- **C.** A compile error: `name` is defined twice

<details>
<summary>Answer</summary>

**A.** `"hi greet_naive"`

Right. The generated `let name = "greet_naive";` has a call-site span, so it shadows the parameter, and the user's body then reads the macro's `name`. The compiler even warns `` unused variable: `name` `` on the parameter. With `Span::mixed_site()` the result is `"hi Ana"`.

</details>

A panic inside a proc macro also surfaces as an error, but a poor one: `error: proc macro panicked` on the whole invocation, with the panic text in a `help: message:` line. Return `syn::Error` instead so the span points at the problem.

### Pitfalls

- Interpolating Rust integers with `quote!` produces suffixed literals; use `proc_macro2::Literal::*_unsuffixed` when the caller should choose the type.
- Private locals in generated code need `Span::mixed_site()` (or a name no user would pick); call-site identifiers can shadow user variables silently.
- Wrapping a function body in a block does not intercept `return` or `?`.
- Write generated paths as `::std::...` or `::your_crate::...`: the user may have a local module called `std` or a different crate name.
- Prefer `syn::Error` with a span over `panic!` or `unwrap`.

<a id="s8"></a>

## Derive macros, and choosing the right tool

A derive macro receives the item it is attached to and returns tokens that are *appended* after it; it cannot change the item. `#[proc_macro_derive(Describe, attributes(describe))]` also registers `describe` as an inert helper attribute, which users may put on fields. This derive adds `fn describe(&self) -> String`, honouring `#[describe(skip)]` and `#[describe(rename = "...")]`:

```rust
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
```

Things worth noticing:

- `parse_nested_meta` walks `#[describe(a, b = "x")]` one entry at a time; `meta.error` produces an error spanned on the bad entry.
- `split_for_impl` returns the three pieces an impl needs: `impl<T>`, `Wrapper<T>` and the where clause. Emit `impl #name` without them and a generic struct fails with `` error[E0107]: missing generics for struct `W` ``.
- `make_where_clause` adds `T: Debug` bounds, the same strategy `#[derive(Debug)]` uses. Bounds on every type parameter are a heuristic: they are too strict for parameters used only in `PhantomData`.
- `{{` and `}}` inside the generated `format!` string are ordinary format escapes; `quote!` passes the string literal through untouched.

```rust
#[derive(Describe)]
struct Point {
    x: i32,
    #[describe(rename = "why")]
    y: i32,
    #[describe(skip)]
    #[allow(dead_code)]
    cache: Vec<u8>,
}

#[derive(Describe)]
struct Wrapper<T> {
    inner: T,
}

fn main() {
    let p = Point { x: 1, y: 2, cache: vec![9] };
    assert_eq!(p.describe(), "Point { x: 1, why: 2 }");
    let w = Wrapper { inner: "s" };
    assert_eq!(w.describe(), "Wrapper { inner: \"s\" }");
}
```

For `Wrapper<T>` the derive roughly expands to the impl below; a hand-written copy returns the same string:

```rust
impl<T> Wrapper<T> where T: ::std::fmt::Debug {
    pub fn describe(&self) -> ::std::string::String {
        let parts: ::std::vec::Vec<::std::string::String> =
            ::std::vec![format!("{}: {:?}", "inner", self.inner)];
        format!("{} {{ {} }}", "Wrapper", parts.join(", "))
    }
}
```

The errors users see: deriving on an enum gives `error: Describe can only be derived for structs` pointing at `Describe` in the derive list (because of `Span::call_site()`), and `#[describe(hide)]` gives `` error: expected `skip` or `rename = "..."` `` pointing at `hide`.

**Quiz:** `FieldNames` is a derive that registers no helper attributes. What happens here?

```rust
#[derive(pm::FieldNames)]
struct S { #[describe(skip)] a: i32 }
```

- **A.** It compiles; unknown attributes on fields are ignored
- **B.** The derive macro reports an error for the unexpected attribute
- **C.** `` error: cannot find attribute `describe` in this scope ``

<details>
<summary>Answer</summary>

**C.** `` error: cannot find attribute `describe` in this scope ``

Right. Helper attributes are only in scope when some derive on that item registers them. The compiler adds a note: `` `describe` is an attribute that can be used by the derive macro `Describe`, you might be missing a `derive` attribute ``.

</details>

**Quiz:** `Describe` adds `where T: Debug` to its impl. `NoDebug` does not implement `Debug`. Where does it fail?

```rust
struct NoDebug;
#[derive(pm::Describe)]
struct W<T> { inner: T }
fn main() { let _ = W { inner: NoDebug }.describe(); }
```

- **A.** At the call: `` error[E0599]: the method `describe` exists for struct `W<NoDebug>`, but its trait bounds were not satisfied ``
- **B.** Inside the derive expansion, at `#[derive(pm::Describe)]`

<details>
<summary>Answer</summary>

**A.** At the call: `` error[E0599]: the method `describe` exists for struct `W<NoDebug>`, but its trait bounds were not satisfied ``

Right. The generated impl is valid for every `T: Debug`, so the derive itself compiles. Calling the method on `W<NoDebug>` finds an impl whose bounds are unmet, and the error points at the call with a note on the bound. This is why derives put bounds on the impl rather than relying on the fields compiling.

</details>

### Choosing the tool

- **Generics and traits first.** If a function generic over a trait can do it, the result type checks once, documents itself, and costs no build time. Macros generate code that is type checked at every use.
- **macro\_rules** for syntax-level repetition, variadic arguments, compile-time literals, small DSLs and test tables. No extra crate, no dependency on syn, works in the same crate.
- **Procedural macros** when you must inspect an item's structure (field names, attributes, generics), parse grammar that `macro_rules` cannot express, or produce high-quality spanned errors. The cost is a separate crate and the build time of syn with `full` enabled, paid by every downstream user.

### Pitfalls

- A helper attribute must be declared in `attributes(...)`, or users get `cannot find attribute`.
- Ignoring generics produces E0107 on any generic struct; always use `split_for_impl`.
- Blanket bounds on every type parameter reject valid uses (for example `PhantomData<T>` fields). Bound field types instead when that matters.
- Derive output is appended next to the item, so generated items share the user's namespace; pick names that will not collide.

<a id="s9"></a>

## Exercises

Ordered from warm-up to harder. Try each in the Playground (or a scratch proc-macro crate for the last one) before opening the solution.

### 1. A variadic max! [Level 1]

Write `max!` taking one or more expressions (with an optional trailing comma) and returning the largest. Each argument must be evaluated exactly once, and `max!()` must be a compile error.

<details>
<summary>Hint</summary>

Two rules: a single expression, and a head followed by `$($rest:expr),+` that recurses. Bind each value with `let` inside a block so side effects run once.

</details>

<details>
<summary>Show solution</summary>

```rust
macro_rules! max {
    ($x:expr $(,)?) => { $x };
    ($x:expr, $($rest:expr),+ $(,)?) => {{
        let a = $x;
        let b = max!($($rest),+);
        if a >= b { a } else { b }
    }};
}
fn main() {
    assert_eq!(max!(3), 3);
    assert_eq!(max!(1, 5, 2), 5);
    assert_eq!(max!(1.5, -2.0,), 1.5);
    // Each argument is evaluated exactly once.
    let mut calls = 0;
    let mut next = |v: i32| { calls += 1; v };
    assert_eq!(max!(next(4), next(9), next(7)), 9);
    assert_eq!(calls, 3);
}
```

The `let` bindings evaluate each argument once, and their hygiene keeps `a` and `b` from clashing across recursion levels or with the caller's names. `max!()` matches no rule and fails with `unexpected end of macro invocation`. Using `>=` needs only `PartialOrd`, so floats work.

</details>

### 2. hashmap! with pre-sized capacity [Level 2]

Write `hashmap!{ k => v, ... }` that accepts an optional trailing comma and an empty body, and calls `HashMap::with_capacity` with the exact number of entries, computed at compile time without recursion.

<details>
<summary>Hint</summary>

Add internal rules: `(@unit $_t:tt)` that expands to `()`, and `(@count ...)` that builds a slice of units and takes its length. List them before the public rule. A captured `expr` is a single token tree, so it can be passed to a `tt` matcher.

</details>

<details>
<summary>Show solution</summary>

```rust
use std::collections::HashMap;
macro_rules! hashmap {
    (@unit $_t:tt) => { () };
    (@count $($k:expr),*) => { <[()]>::len(&[$(hashmap!(@unit $k)),*]) };
    ($($k:expr => $v:expr),* $(,)?) => {{
        #[allow(unused_mut)]
        let mut map = HashMap::with_capacity(hashmap!(@count $($k),*));
        $( map.insert($k, $v); )*
        map
    }};
}
fn main() {
    let m = hashmap! { "a" => 1, "b" => 2, "c" => 3, };
    assert_eq!(m.len(), 3);
    assert!(m.capacity() >= 3);
    let empty: HashMap<u8, u8> = hashmap! {};
    assert!(empty.is_empty());
    // The macro's `map` is hygienic: the caller's own `map` is untouched.
    let map = 10;
    let m2 = hashmap! { "k" => map };
    assert_eq!(m2["k"], 10);
}
```

The count is a constant expression built from the keys, so there is no recursion and no limit on entries. `#[allow(unused_mut)]` silences the warning for the empty case. In real library code, write `::std::collections::HashMap` so the macro does not depend on the caller's imports.

</details>

### 3. A tt muncher that writes getters [Level 3]

Write `struct_with_getters!` so that `struct_with_getters!{ #[derive(Debug, Clone)] Point { get x: i32, get y: i32, cache: Vec<u8> } }` defines the struct with all three fields plus `fn x(&self) -> &i32` and `fn y(&self) -> &i32`, but no getter for `cache`. A field literally named `get` must still work.

<details>
<summary>Hint</summary>

A plain repetition cannot emit a getter only when a bare keyword like `get` is present, because `$(get)?` captures no variable to drive the transcription. Munch one field at a time with two accumulators: `[fields]` and `[getters]`. Try the `get $f:ident : $t:ty` rule before the plain one; for a field named `get`, the `ident` check fails cleanly on `:` and the next rule is tried.

</details>

<details>
<summary>Show solution</summary>

```rust
macro_rules! struct_with_getters {
    // Done: emit the struct and the impl from the two accumulators.
    (@munch $(#[$m:meta])* $name:ident [$($fields:tt)*] [$($getters:tt)*]) => {
        $(#[$m])*
        struct $name { $($fields)* }
        impl $name { $($getters)* }
    };
    // `get field: Type`: add the field and a getter.
    (@munch $(#[$m:meta])* $name:ident [$($fields:tt)*] [$($getters:tt)*]
        get $f:ident : $t:ty $(, $($rest:tt)*)?) => {
        struct_with_getters!(@munch $(#[$m])* $name
            [$($fields)* $f: $t,]
            [$($getters)* pub fn $f(&self) -> &$t { &self.$f }]
            $($($rest)*)?);
    };
    // `field: Type`: add the field only.
    (@munch $(#[$m:meta])* $name:ident [$($fields:tt)*] [$($getters:tt)*]
        $f:ident : $t:ty $(, $($rest:tt)*)?) => {
        struct_with_getters!(@munch $(#[$m])* $name
            [$($fields)* $f: $t,]
            [$($getters)*]
            $($($rest)*)?);
    };
    // Entry point.
    ($(#[$m:meta])* $name:ident { $($body:tt)* }) => {
        struct_with_getters!(@munch $(#[$m])* $name [] [] $($body)*);
    };
}

struct_with_getters! {
    #[derive(Debug, Clone)]
    Point { get x: i32, get y: i32, cache: Vec<u8>, get: bool }
}

fn main() {
    let p = Point { x: 3, y: 4, cache: vec![], get: true };
    assert_eq!(*p.x() + *p.y(), 7);
    assert!(p.cache.is_empty() && p.get);
    let q = p.clone();
    println!("{q:?}");
}
```

Each step moves one field from the input into the accumulators, so the choice between "getter" and "no getter" is made per field by rule selection rather than by a repetition. The `$(, $($rest:tt)*)?` tail accepts a trailing comma, and `ty` may be followed by `,`, so the follow-set rules are satisfied.

</details>

### 4. derive(FieldNames) with generics [Level 4]

In a proc-macro crate, write `#[derive(FieldNames)]` that adds `pub fn field_names() -> &'static [&'static str]`. Named fields give their names, tuple fields give `"0"`, `"1"` and so on, unit structs give an empty slice, and enums get a spanned error. It must work for `struct Tagged<'a, T: Clone> where T: Default { .. }`.

<details>
<summary>Hint</summary>

Match on `input.data` and then on `Fields::Named`, `Fields::Unnamed` and `Fields::Unit`. Collect the names as `String`s, which `quote!` interpolates as string literals with `#(#names),*`. Use `split_for_impl` so lifetimes, bounds and where clauses carry over; no extra bounds are needed because the method does not touch field values.

</details>

<details>
<summary>Show solution</summary>

```rust
#[proc_macro_derive(FieldNames)]
pub fn derive_field_names(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let names: Vec<String> = match &input.data {
        Data::Struct(s) => match &s.fields {
            Fields::Named(f) => f.named.iter().map(|f| f.ident.as_ref().unwrap().to_string()).collect(),
            Fields::Unnamed(f) => (0..f.unnamed.len()).map(|i| i.to_string()).collect(),
            Fields::Unit => Vec::new(),
        },
        _ => {
            return syn::Error::new_spanned(&input.ident, "FieldNames only supports structs")
                .to_compile_error()
                .into();
        }
    };
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    quote! {
        impl #impl_generics #name #ty_generics #where_clause {
            pub fn field_names() -> &'static [&'static str] {
                &[#(#names),*]
            }
        }
    }
    .into()
}
```

```rust
#[derive(FieldNames)]
#[allow(dead_code)]
struct User {
    id: u64,
    name: String,
}

#[derive(FieldNames)]
#[allow(dead_code)]
struct Tagged<'a, T: Clone> where T: Default {
    label: &'a str,
    value: T,
    _p: PhantomData<T>,
}

#[derive(FieldNames)]
#[allow(dead_code)]
struct Pair(i32, i32);

fn main() {
    assert_eq!(User::field_names(), &["id", "name"]);
    assert_eq!(Tagged::<'static, u8>::field_names(), &["label", "value", "_p"]);
    assert_eq!(Pair::field_names(), &["0", "1"]);
}
```

`split_for_impl` reproduces `impl<'a, T: Clone> Tagged<'a, T> where T: Default` exactly, and a `&[".."]` of string literals is promoted to a `'static` slice, so the function needs no allocation.

</details>

<a id="s10"></a>

## Recap cheat sheet

- **Matching:** rules are tried top to bottom; the first full match wins; a syntax fragment parser that starts and fails is a hard error.
- **Fragments:** each specifier has a follow set checked at definition; captured fragments are opaque except `ident`, `lifetime`, `tt`; 2024 `expr` matches `_` and `const {}`, `expr_2021` does not.
- **Repetition:** variables are used at their capture depth and repeat in lockstep; add `$(,)?` for trailing commas; count with the slice idiom.
- **Recursion:** munchers peel tokens off the front; internal `@rules` go first; depth counts against `recursion_limit` (128).
- **Hygiene:** locals, labels and `$crate` resolve at the definition, everything else at the call; pass identifiers in to share names; use `$crate::` paths in exported macros.
- **Proc macros:** parse with syn, build with quote, report with `syn::Error::to_compile_error`; choose spans deliberately (`call_site` for public names, `mixed_site` for private locals); always use `split_for_impl`.

| Need | Tool | Watch out for |
|---|---|---|
| Optional trailing comma | `$($x:expr),* $(,)?` | `$($x:expr,)*` requires a comma after every item |
| Count items | `<[()]>::len(&[$(replace!($x ())),*])` | `${count()}` is unstable |
| Let a downstream macro inspect tokens | Capture and forward as `tt` | `expr` and `literal` captures are opaque |
| Caller-visible binding | Take `$name:ident` | A `let` written in the macro is invisible |
| Path in an exported macro | `$crate::helper` | Bare paths resolve in the caller's crate |
| Use a macro\_rules macro by path | `pub(crate) use m;` or `#[macro_export]` | Export flattens to the crate root |
| Custom error in macro\_rules | `compile_error!(..)` in a fallback rule | Follow-on errors may appear |
| Custom error in a proc macro | `syn::Error::new_spanned(..).to_compile_error()` | Panics give a vague `proc macro panicked` |
| Generic derive | `split_for_impl` plus `make_where_clause` | Missing generics give E0107 |

**Quiz:** This macro is defined but never called anywhere. Does the crate compile?

```rust
macro_rules! t { ($t:ty + $u:ty) => {}; }
fn main() {}
```

- **A.** Yes: macro rules are only checked when a call is expanded
- **B.** No: `` `$t:ty` is followed by `+`, which is not allowed for `ty` fragments ``

<details>
<summary>Answer</summary>

**B.** No: `` `$t:ty` is followed by `+`, which is not allowed for `ty` fragments ``

Right. Follow-set rules are enforced when the macro is defined, and the note lists what may follow a `ty`: `{`, `[`, `=>`, `,`, `>`, `=`, `:`, `;`, `|`, `as` or `where`.

</details>

---

Further reading: [Reference: macros by example](https://doc.rust-lang.org/reference/macros-by-example.html) · [Reference: procedural macros](https://doc.rust-lang.org/reference/procedural-macros.html) · [The Book: macros](https://doc.rust-lang.org/book/ch20-05-macros.html) · [The Little Book of Rust Macros](https://veykril.github.io/tlborm/) · [syn on docs.rs](https://docs.rs/syn) · [quote on docs.rs](https://docs.rs/quote)

[Back to the Advanced Rust overview](../README.md)

[Next: Unsafe Rust and FFI](../09-unsafe-ffi/README.md)
