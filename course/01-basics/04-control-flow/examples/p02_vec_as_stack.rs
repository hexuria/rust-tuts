// Primer: Before the exercises
fn main() {
    let mut stack = Vec::new();
    stack.push('(');
    stack.push('[');
    println!("{stack:?}");                // ['(', '[']
    println!("{:?}", stack.last());       // Some('['): peek without removing
    println!("{:?}", stack.pop());        // Some('[')
    println!("{:?}", stack.pop());        // Some('(')
    println!("{:?}", stack.pop());        // None: empty, and no panic
    println!("{}", stack.is_empty());     // true
}

// expect-stdout:
// ['(', '[']
// Some('[')
// Some('[')
// Some('(')
// None
// true
