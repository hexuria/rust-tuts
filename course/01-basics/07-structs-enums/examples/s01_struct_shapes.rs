// Lesson section 1: Defining structs, named, tuple and unit

struct User {
    username: String,
    email: String,
    active: bool,
    sign_in_count: u64,
}
struct Rgb(u8, u8, u8);      // tuple struct
struct Marker;                // unit struct, size_of::<Marker>() == 0

fn build_user(username: String, email: String) -> User {
    // field init shorthand: `username` means `username: username`
    User { username, email, active: true, sign_in_count: 1 }
}

fn main() {
    let black = Rgb(0, 0, 0);
    let Rgb(r, g, b) = black;     // tuple structs destructure like tuples
    let _m = Marker;              // the type name is also its only value
    println!("{r} {g} {b}, size of Marker: {}", std::mem::size_of::<Marker>()); // 0 0 0, size of Marker: 0

    let u = build_user(String::from("ferris"), String::from("f@rust.dev"));
    println!("{} {} {} {}", u.username, u.email, u.active, u.sign_in_count);
}

// expect-stdout:
// 0 0 0, size of Marker: 0
// ferris f@rust.dev true 1
