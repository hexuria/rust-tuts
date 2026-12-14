// Lesson section 1 quiz: which of these lives in alloc?
use std::any::type_name;

fn main() {
    println!("{}", type_name::<std::collections::BTreeMap<u8, u8>>());
    println!("{}", type_name::<std::sync::Arc<u8>>());
    println!("{}", type_name::<std::sync::Mutex<u8>>());
}

// expect-stdout:
// alloc::collections::btree::map::BTreeMap<u8, u8>
// alloc::sync::Arc<u8>
// std::sync::poison::mutex::Mutex<u8>
