// Lesson section 1: Builder, names and parallelism (output depends on the machine)

use std::thread;

fn main() {
    let n = thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    println!("parallelism: {n}");

    let h = thread::Builder::new()
        .name("worker-1".into())
        .stack_size(64 * 1024)
        .spawn(|| {
            let me = thread::current();
            me.name().unwrap().to_string()
        })
        .expect("failed to spawn");
    let name = h.join().unwrap();
    assert_eq!(name, "worker-1");

    let h = thread::Builder::new()
        .name("worker-2".into())
        .spawn(|| panic!("oops"))
        .unwrap();
    assert!(h.join().is_err());
}
