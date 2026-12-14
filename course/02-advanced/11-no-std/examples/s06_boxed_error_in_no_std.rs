// Lesson section 6: errors in no_std
// With alloc, a no_std crate can box errors too: Box<dyn core::error::Error>
// and the From impl that ? uses both live in alloc. std is linked only for println!.
#![no_std]
extern crate alloc;
extern crate std;
use std::println;

use alloc::boxed::Box;
use core::error::Error;

fn parse_pair(s: &str) -> Result<(u8, u8), Box<dyn Error + Send + Sync>> {
    let (a, b) = s.split_once(',').ok_or("missing comma")?; // &str -> Box<dyn Error>
    Ok((a.trim().parse()?, b.trim().parse()?)) // ParseIntError -> Box<dyn Error>
}

fn main() {
    println!("{:?}", parse_pair("3, 4"));
    println!("{}", parse_pair("3 4").unwrap_err());
    println!("{}", parse_pair("3, 400").unwrap_err());
}

// expect-stdout:
// Ok((3, 4))
// missing comma
// number too large to fit in target type
