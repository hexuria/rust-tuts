// Primer: Before the exercises
enum Dl {
    Running { url: String, bytes: u64 },
    Done,
}

fn describe(d: &Dl) -> String {
    // `d` is a &Dl but the patterns are written for a Dl: the bindings
    // become references (url: &String, bytes: &u64) and nothing is moved
    match d {
        Dl::Running { url, bytes } => format!("{url}: {bytes} bytes"),
        Dl::Done => "done".to_string(),
    }
}

fn add(d: &mut Dl, n: u64) {
    // Through a &mut, the bindings are &mut: bytes is a &mut u64
    if let Dl::Running { bytes, .. } = d {
        *bytes += n;
    }
}

fn main() {
    let mut d = Dl::Running {
        url: "a.bin".to_string(),
        bytes: 10,
    };
    add(&mut d, 5);
    println!("{}", describe(&d)); // a.bin: 15 bytes
    println!("{}", describe(&Dl::Done)); // done
}

// expect-stdout:
// a.bin: 15 bytes
// done
