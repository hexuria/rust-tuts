// Lesson section 3: Enums, niches, fat pointers and zero-sized types

#[allow(dead_code)]
#[allow(clippy::large_enum_variant)] // the point of this example
enum Command {
    Quit,
    Move { x: i32, y: i32 },
    Upload([u8; 4096]),
}

#[allow(dead_code)]
enum BoxedCommand {
    Quit,
    Move { x: i32, y: i32 },
    Upload(Box<[u8; 4096]>),
}

fn main() {
    println!("{}", size_of::<Command>());
    println!("{}", size_of::<BoxedCommand>());
    // A queue of 1000 moves pays for the largest variant in every slot.
    println!("{}", 1000 * size_of::<Command>());
    println!("{}", 1000 * size_of::<BoxedCommand>());
}

// expect-stdout:
// 4100
// 16
// 4100000
// 16000
