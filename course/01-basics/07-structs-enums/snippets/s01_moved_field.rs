// Lesson section 1: reading a field that struct update moved out
// expect-error: E0382

#[derive(Debug)]
struct User {
    username: String,
    email: String,
    active: bool,
    sign_in_count: u64,
}

fn main() {
    let u1 = User { username: "ferris".into(), email: "f@rust.dev".into(), active: true, sign_in_count: 1 };
    let u2 = User { email: String::from("crab@rust.dev"), ..u1 };
    println!("{}", u1.username);
    println!("{u2:?}");
}
