// Lesson section 4: E0106, a returned reference with nothing to borrow from
// expect-error: E0106

fn dangle() -> &String {   // error[E0106]: missing lifetime specifier
    let s = String::from("hi");
    &s
}

fn main() {
    dangle();
}
