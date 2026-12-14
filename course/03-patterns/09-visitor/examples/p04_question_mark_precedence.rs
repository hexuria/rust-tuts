// Primer: Before the exercises
use std::collections::HashMap;

fn lookup(env: &HashMap<String, f64>, name: &str) -> Result<f64, String> {
    // `?` binds tighter than unary `*`, so this reads *(env.get(name).ok_or_else(..)?)
    let v = *env.get(name).ok_or_else(|| format!("unbound variable {name}"))?;
    Ok(v * 2.0)
}

fn main() {
    let env = HashMap::from([("x".to_string(), 4.0)]);
    println!("{:?}", lookup(&env, "x")); // Ok(8.0)
    println!("{:?}", lookup(&env, "y")); // Err("unbound variable y")
}

// expect-stdout:
// Ok(8.0)
// Err("unbound variable y")
