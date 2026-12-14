// Lesson section 4: The unit type ()

fn main() {
    let () = println!("unit");   // pattern-matching on () proves the type
    let v = { 1; 2; };              // no tail, so v: ()
    println!("{:?}", v);           // ()
    println!("{}", std::mem::size_of::<()>()); // 0
}

// expect-stdout:
// unit
// ()
// 0
