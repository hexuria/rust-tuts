// Lesson section 6: Builders in std

use std::thread;

fn main() {
    let main_name = thread::current().name().map(str::to_owned);
    let plain = thread::spawn(|| thread::current().name().map(str::to_owned));
    let named = thread::Builder::new()
        .name("io".into())
        .spawn(|| thread::current().name().map(str::to_owned))
        .unwrap();
    println!("{main_name:?} {:?} {:?}", plain.join().unwrap(), named.join().unwrap());
}

// expect-stdout:
// Some("main") None Some("io")
