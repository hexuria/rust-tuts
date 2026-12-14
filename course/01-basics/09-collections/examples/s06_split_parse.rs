// Lesson section 6: split, trim, lines and parse

fn main() {
    let csv = "ana,31,lisbon";
    let fields: Vec<&str> = csv.split(',').collect();
    println!("{fields:?}");                        // ["ana", "31", "lisbon"]

    let age: u32 = fields[1].parse().unwrap();
    println!("{}", age + 1);                       // 32

    let messy = "  lots   of\tspace  ";
    println!("{:?}", messy.trim());                // "lots   of\tspace"
    let words: Vec<&str> = messy.split_whitespace().collect();
    println!("{words:?}");                         // ["lots", "of", "space"]

    println!("{:?}", "key=value=x".split_once('=')); // Some(("key", "value=x"))
    println!("{:?}", "user@host".strip_prefix("user@")); // Some("host")
    println!("{}", "report.txt".ends_with(".txt")); // true
    println!("{:?}", "banana".find("an"));         // Some(1)

    let text = "3\n4\n\n5\n";
    let mut sum = 0;
    for line in text.lines() {                     // no trailing "\n" in each line
        if let Ok(n) = line.trim().parse::<i32>() {
            sum += n;
        }
    }
    println!("{sum}");                             // 12
}

// expect-stdout:
// ["ana", "31", "lisbon"]
// 32
// "lots   of\tspace"
// ["lots", "of", "space"]
// Some(("key", "value=x"))
// Some("host")
// true
// Some(1)
// 12
