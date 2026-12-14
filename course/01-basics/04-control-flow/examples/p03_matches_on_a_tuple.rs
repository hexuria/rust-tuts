// Primer: Before the exercises
fn pairs(open: char, close: char) -> bool {
    matches!((open, close), ('(', ')') | ('[', ']') | ('{', '}'))
}

fn pairs_longhand(open: char, close: char) -> bool {
    match (open, close) {
        ('(', ')') | ('[', ']') | ('{', '}') => true,
        _ => false,
    }
}

fn main() {
    println!("{} {}", pairs('[', ']'), pairs('(', ']'));                    // true false
    println!("{} {}", pairs_longhand('[', ']'), pairs_longhand('(', ']'));  // true false
}

// expect-stdout:
// true false
// true false
