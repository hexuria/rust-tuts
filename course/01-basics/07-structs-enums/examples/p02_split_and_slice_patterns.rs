// Primer: Before the exercises

fn main() {
    let line = "  take   old    map ";
    let parts: Vec<&str> = line.split(' ').collect();
    println!("{}", parts.len());   // 11: empty strings between the spaces
    let words: Vec<&str> = line.split_whitespace().collect();
    println!("{words:?}");         // ["take", "old", "map"]
    match words.as_slice() {
        ["drop", ..] => println!("dropping"),
        [verb, rest @ ..] => println!("{verb}: {}", rest.join("+")), // take: old+map
        [] => println!("nothing"),
    }
}

// expect-stdout:
// 11
// ["take", "old", "map"]
// take: old+map
