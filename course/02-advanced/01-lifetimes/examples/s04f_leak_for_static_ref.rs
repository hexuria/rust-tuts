// Lesson section 4: 'static: the bound versus the reference

fn config_name(from_env: String) -> &'static str {
    Box::leak(from_env.into_boxed_str())
}

fn main() {
    let name: &'static str = config_name(String::from("prod"));
    let via_string: &'static mut str = String::from("leaked").leak();
    std::thread::spawn(move || println!("{name}")).join().unwrap();
    println!("{via_string}");
}

// expect-stdout:
// prod
// leaked
