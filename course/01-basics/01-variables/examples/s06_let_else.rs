// Lesson section 6: Destructuring in `let`

fn parse_port(s: &str) -> u16 {
    let Ok(port) = s.parse::<u16>() else {
        return 0;                      // must diverge
    };
    port                               // port is in scope for the rest of the function
}

fn main() {
    println!("{} {}", parse_port("8080"), parse_port("nope"));   // 8080 0
}

// expect-stdout:
// 8080 0
