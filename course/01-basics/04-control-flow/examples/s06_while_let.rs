// Lesson section 6: while let

fn main() {
    let mut stack = vec![1, 2, 3];
    while let Some(top) = stack.pop() {
        print!("{top} ");               // 3 2 1
    }
    println!();

    let mut it = [10, 20, 30].into_iter();
    while let Some(x) = it.next() {
        if x == 20 { break; }
        print!("{x} ");                 // 10
    }
    println!();
    println!("rest {:?}", it.collect::<Vec<_>>()); // rest [30]: the iterator kept its place
}

// expect-stdout:
// 3 2 1
// 10
// rest [30]
