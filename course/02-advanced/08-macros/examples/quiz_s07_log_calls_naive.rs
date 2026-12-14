// Lesson section 7: Function-like and attribute proc macros
// Quiz: with call-site spans, the macro's `let name` shadows the parameter.
// Building this example also shows the compiler's `unused variable: name`
// warning on greet_naive's parameter.

use advanced_08_macros_derive::{log_calls, log_calls_naive};

#[log_calls_naive]
fn greet_naive(name: &str) -> String {
    format!("hi {name}")
}

#[log_calls]
fn greet(name: &str) -> String {
    format!("hi {name}")
}

fn main() {
    let a = greet_naive("Ana");
    let b = greet("Ana");
    println!("naive: {a:?}");
    println!("mixed_site: {b:?}");
}

// expect-stdout:
// enter greet_naive
// exit greet_naive
// enter greet
// exit greet
// naive: "hi greet_naive"
// mixed_site: "hi Ana"
