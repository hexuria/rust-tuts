// Lesson section 10: Errors as values: collecting every error

use std::num::ParseIntError;

#[derive(Debug)]
struct LineError {
    line: usize,
    source: ParseIntError,
}

/// Parses every line; reports every bad line, not just the first.
fn parse_all(text: &str) -> Result<Vec<i64>, Vec<LineError>> {
    let mut values = Vec::new();
    let mut errors = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        match raw.trim().parse::<i64>() {
            Ok(v) => values.push(v),
            Err(source) => errors.push(LineError { line: i + 1, source }),
        }
    }
    if errors.is_empty() { Ok(values) } else { Err(errors) }
}

fn main() {
    // Short-circuiting: collect() into Result stops at the first Err.
    let first: Result<Vec<i64>, ParseIntError> =
        "1\nx\n3\n\n".lines().map(|l| l.trim().parse::<i64>()).collect();
    println!("collect: {first:?}");

    // Accumulating: every error, each with its line number.
    match parse_all("1\nx\n3\n\n") {
        Ok(v) => println!("all good: {v:?}"),
        Err(errors) => {
            for e in &errors {
                println!("line {}: {}", e.line, e.source);
            }
        }
    }
    println!("{:?}", parse_all("10\n-20\n"));
}

// expect-stdout:
// collect: Err(ParseIntError { kind: InvalidDigit })
// line 2: invalid digit found in string
// line 4: cannot parse integer from empty string
// Ok([10, -20])
