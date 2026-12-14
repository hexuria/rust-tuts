// Lesson section 9: Exercises (starting point: must fail as the README says)
// expect-error: E0499

fn add<'a>(names: &'a mut Vec<&'a str>, name: &'a str) {
    names.push(name);
}

fn main() {
    let alice = String::from("alice");
    let bob = String::from("bob");
    let mut names = Vec::new();
    add(&mut names, &alice);
    add(&mut names, &bob);
    println!("{}", names.len());
}
