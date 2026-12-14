// Overview section 12: Memory layout and performance (exercise solution)

#[allow(dead_code)]
enum Command {
    Quit,
    Move { x: i32, y: i32 },
    Upload(Box<[u8; 4096]>), // was [u8; 4096]: every Command took 4100 bytes
}

fn main() {
    assert!(size_of::<Command>() <= 16);
    let queue = vec![Command::Move { x: 1, y: 2 }, Command::Upload(Box::new([0; 4096])), Command::Quit];
    println!("{} bytes per command, {} commands", size_of::<Command>(), queue.len());
}

// expect-stdout:
// 16 bytes per command, 3 commands
