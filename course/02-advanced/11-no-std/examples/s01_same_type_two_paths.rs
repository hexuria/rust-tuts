// Lesson section 1: core, alloc and std
// std re-exports core and alloc: the two paths name one and the same item.
extern crate alloc; // even a std crate must declare alloc before naming it

fn total(v: &alloc::vec::Vec<i32>) -> i32 {
    v.iter().sum()
}

fn describe(e: &dyn core::error::Error) -> String {
    format!("error: {e}")
}

fn main() {
    let v: std::vec::Vec<i32> = vec![1, 2, 3];
    println!("{}", total(&v)); // a std::vec::Vec is an alloc::vec::Vec

    let parse_err = "x".parse::<u8>().unwrap_err();
    let as_std: &dyn std::error::Error = &parse_err;
    println!("{}", describe(as_std)); // dyn std::error::Error is dyn core::error::Error
}

// expect-stdout:
// 6
// error: invalid digit found in string
