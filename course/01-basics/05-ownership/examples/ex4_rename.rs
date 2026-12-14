// Exercise 4: Replace and return the old value (solution as a runnable program)

struct User { name: String }

fn rename(u: &mut User, new_name: String) -> String {
    std::mem::replace(&mut u.name, new_name)
}

fn main() {
    let mut u = User { name: "old".into() };
    let old = rename(&mut u, "new".into());
    println!("{old} -> {}", u.name);   // old -> new
}

// expect-stdout:
// old -> new
