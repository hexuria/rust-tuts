// Primer: Before the exercises
// expect-stdout:
// ["ada", "grace", "linus", "ken"]

fn push_name<'a>(names: &mut Vec<&'a str>, name: &'a str) {
    names.push(name);
}

fn main() {
    let owned = String::from("ada");
    let more = ["grace", "linus"];
    let mut names = Vec::new();
    let v = &mut names; // a &mut Vec, which is not Copy

    push_name(v, &owned); // &String coerces to &str
    for name in &more {
        push_name(v, name); // `name` is a &&str; it coerces to &str
        // `v` is not moved: the compiler passes a reborrow, &mut *v
    }
    push_name(&mut *v, "ken"); // the same reborrow, written out
    println!("{names:?}"); // ["ada", "grace", "linus", "ken"]
}
