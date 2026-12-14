// Lesson section 4: "fixing" E0106 with 'static reveals the real problem
// expect-error: E0515

fn dangle() -> &'static String {
    let s = String::from("hi");
    &s                     // error[E0515]: cannot return reference to local variable `s`
}

fn main() {
    dangle();
}
