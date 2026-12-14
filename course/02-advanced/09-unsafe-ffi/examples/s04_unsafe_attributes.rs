// Lesson section 4: Unsafe attributes

#[unsafe(no_mangle)]
pub extern "C" fn answer() -> i32 { 42 }

#[unsafe(export_name = "rust_double")]
pub extern "C" fn double(x: i32) -> i32 { x * 2 }

fn main() { println!("{} {}", answer(), double(4)); }

// expect-stdout:
// 42 8
