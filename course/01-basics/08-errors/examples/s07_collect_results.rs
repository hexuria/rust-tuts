// Lesson section 7: collecting an iterator of Results

use std::num::ParseIntError;

fn parse_all(items: &[&str]) -> Result<Vec<i32>, ParseIntError> {
    items.iter().map(|s| s.parse::<i32>()).collect()
}
// parse_all(&["1", "2", "3"]) == Ok([1, 2, 3])
// parse_all(&["1", "x", "y"]) == Err(ParseIntError { kind: InvalidDigit })

fn main() {
    println!("{:?}", parse_all(&["1", "2", "3"]));
    println!("{:?}", parse_all(&["1", "x", "y"]));

    let opts: Option<Vec<u32>> = ["1", "2"].iter().map(|s| s.parse().ok()).collect();
    // Some([1, 2])

    let total: Result<i32, ParseIntError> =
        ["1", "2", "3"].iter().map(|s| s.parse::<i32>()).sum();   // Ok(6)

    // Want to skip failures instead? filter_map + ok():
    let good: Vec<i32> = ["1", "x", "3"].iter().filter_map(|s| s.parse().ok()).collect();
    // [1, 3]

    // Want both sides? partition, then unwrap each half (safe: we just checked):
    let (oks, errs): (Vec<_>, Vec<_>) =
        ["1", "x", "3"].iter().map(|s| s.parse::<i32>()).partition(|r| r.is_ok());
    let oks: Vec<i32> = oks.into_iter().map(Result::unwrap).collect();          // [1, 3]
    let errs: Vec<ParseIntError> = errs.into_iter().map(Result::unwrap_err).collect(); // 1 error

    println!("{opts:?} {total:?} {good:?} {oks:?} {}", errs.len());
}

// expect-stdout:
// Ok([1, 2, 3])
// Err(ParseIntError { kind: InvalidDigit })
// Some([1, 2]) Ok(6) [1, 3] [1, 3] 1
