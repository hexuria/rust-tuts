// Overview section 4: Closures and iterators

fn make_counter() -> impl FnMut() -> u32 {
    let mut n = 0;
    move || { n += 1; n }      // the closure owns n
}

fn main() {
    let mut next = make_counter();
    println!("{} {} {}", next(), next(), next()); // 1 2 3

    let evens: Vec<u32> = (1..=10)
        .filter(|n| n % 2 == 0)  // nothing runs yet: adapters are lazy
        .map(|n| n * n)
        .collect();              // collect drives the whole chain
    println!("{evens:?}");       // [4, 16, 36, 64, 100]
}

// expect-stdout:
// 1 2 3
// [4, 16, 36, 64, 100]
