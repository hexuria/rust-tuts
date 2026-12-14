// Overview lesson 11: Error handling patterns (exercise solution)

fn validate(name: &str, age: &str) -> Result<(String, u8), Vec<String>> {
    let mut errors = Vec::new();
    if name.trim().is_empty() {
        errors.push("name: is empty".to_string());
    }
    let age = match age.trim().parse::<u8>() {
        Ok(a) if a >= 13 => Some(a),
        Ok(_) => { errors.push("age: must be at least 13".to_string()); None }
        Err(_) => { errors.push("age: must be a whole number".to_string()); None }
    };
    match age {
        Some(age) if errors.is_empty() => Ok((name.trim().to_string(), age)),
        _ => Err(errors),
    }
}

fn main() {
    println!("{:?}", validate("Ada", "36"));
    println!("{:?}", validate("", "9"));
    println!("{:?}", validate("Bo", "old"));
}

// expect-stdout:
// Ok(("Ada", 36))
// Err(["name: is empty", "age: must be at least 13"])
// Err(["age: must be a whole number"])
