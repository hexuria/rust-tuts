// Lesson section 6 quiz: matching on &Option<String> binds s: &String

fn main() {
    let name: Option<String> = Some(String::from("Ferris"));
    match &name {
        Some(s) => {
            let typed: &String = s;   // compiles only because s is a &String
            println!("{typed}");
        }
        None => {}
    }
}

// expect-stdout:
// Ferris
