// Lesson section 1: core, alloc and std
// type_name shows the path where a type is really defined, not the path you used.
use std::any::type_name;

fn main() {
    println!("{}", type_name::<std::option::Option<u8>>());
    println!("{}", type_name::<std::time::Duration>());
    println!("{}", type_name::<std::vec::Vec<i32>>());
    println!("{}", type_name::<std::string::String>());
    println!("{}", type_name::<std::collections::HashMap<u8, u8>>());
    println!("{}", type_name::<dyn std::error::Error>());
}

// expect-stdout:
// core::option::Option<u8>
// core::time::Duration
// alloc::vec::Vec<i32>
// alloc::string::String
// std::collections::hash::map::HashMap<u8, u8>
// dyn core::error::Error
