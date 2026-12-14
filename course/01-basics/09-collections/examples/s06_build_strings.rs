// Lesson section 6: Building and parsing strings

fn main() {
    let mut s = String::new();
    s.push('R');                       // one char
    s.push_str("ust");                 // a &str
    s += " 2024";                      // += takes a &str too
    println!("{s}");                   // Rust 2024

    let a = String::from("tic");
    let b = String::from("tac");
    let c = String::from("toe");
    let joined = format!("{a}-{b}-{c}");   // borrows all three
    println!("{joined} {a}");          // tic-tac-toe tic

    let plus = a + "-" + &b + "-" + &c;    // a is moved into the result
    println!("{plus}");                // tic-tac-toe
    // println!("{a}");                // error[E0382]: borrow of moved value: `a`

    let parts = ["x", "y", "z"];
    println!("{}", parts.join(", "));  // x, y, z
    println!("{}", "ab".repeat(3));    // ababab
    println!("{}", "Hello".to_uppercase()); // HELLO
    println!("{}", "a-b-c".replace('-', "+")); // a+b+c
}

// expect-stdout:
// Rust 2024
// tic-tac-toe tic
// tic-tac-toe
// x, y, z
// ababab
// HELLO
// a+b+c
