// Lesson section 6 quiz: matching an owned Option<String> moves the String out
// expect-error: E0382

fn main() {
    let name: Option<String> = Some(String::from("Ferris"));
    match name {
        Some(s) => println!("{s}"),
        None => {}
    }
    println!("{:?}", name);
}
