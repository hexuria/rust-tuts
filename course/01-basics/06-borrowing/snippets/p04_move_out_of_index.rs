// Primer: Common misconceptions
// expect-error: E0507

fn main() {
    let names = vec![String::from("Ann"), String::from("Bo")];
    let first = names[0]; // error[E0507]: cannot move out of index of `Vec<String>`
    println!("{first} {names:?}");
}
