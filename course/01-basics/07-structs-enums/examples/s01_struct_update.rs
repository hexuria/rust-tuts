// Lesson section 1: struct update syntax moves the fields it takes

#[derive(Debug)]
struct User {
    username: String,
    email: String,
    active: bool,
    sign_in_count: u64,
}

fn build_user(username: String, email: String) -> User {
    User { username, email, active: true, sign_in_count: 1 }
}

fn main() {
    let u1 = build_user(String::from("ferris"), String::from("f@rust.dev"));
    let u2 = User { email: String::from("crab@rust.dev"), ..u1 };

    println!("{}", u1.email);     // ok: email was given explicitly, never moved out of u1
    println!("{}", u1.active);    // ok: bool is Copy
    // println!("{}", u1.username);
    //   error[E0382]: borrow of moved value: `u1.username`
    // println!("{:?}", u1);  (with #[derive(Debug)])
    //   error[E0382]: borrow of partially moved value: `u1`
    println!("{u2:?}");
}

// expect-stdout:
// f@rust.dev
// true
// User { username: "ferris", email: "crab@rust.dev", active: true, sign_in_count: 1 }
