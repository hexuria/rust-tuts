// Lesson section 3: Enums, niches, fat pointers and zero-sized types

use std::num::NonZeroU32;

#[allow(dead_code)]
enum Direction { North, East, South, West }

#[allow(dead_code)]
enum Shape { Circle(f64), Rect(f64, f64), Empty }

#[allow(dead_code)]
enum Token { Word(String), Number(u32) }

fn main() {
    println!("Direction          {}", size_of::<Direction>());
    println!("Option<Direction>  {}", size_of::<Option<Direction>>());
    println!("Shape              {}", size_of::<Shape>());
    println!("Option<u32>        {}", size_of::<Option<u32>>());
    println!("Option<NonZeroU32> {}", size_of::<Option<NonZeroU32>>());
    println!("Option<bool>       {}", size_of::<Option<bool>>());
    println!("Option<char>       {}", size_of::<Option<char>>());
    println!("Option<String>     {}", size_of::<Option<String>>());
    println!("Token              {}", size_of::<Token>());
}

// expect-stdout:
// Direction          1
// Option<Direction>  1
// Shape              24
// Option<u32>        8
// Option<NonZeroU32> 4
// Option<bool>       1
// Option<char>       4
// Option<String>     24
// Token              24
