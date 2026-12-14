// Lesson section 10: Errors as values: collecting every error (quiz)

fn check_name(name: &str) -> Result<(), String> {
    if name.is_empty() { Err("name: is empty".into()) } else { Ok(()) }
}

fn check_age(age: u32) -> Result<(), String> {
    if age < 13 { Err("age: must be at least 13".into()) } else { Ok(()) }
}

fn validate(name: &str, age: u32) -> Result<(), Vec<String>> {
    let mut errors = Vec::new();
    check_name(name).map_err(|e| vec![e])?;
    if let Err(e) = check_age(age) {
        errors.push(e);
    }
    if errors.is_empty() { Ok(()) } else { Err(errors) }
}

fn main() {
    println!("{:?}", validate("", 9));
}

// expect-stdout:
// Err(["name: is empty"])
