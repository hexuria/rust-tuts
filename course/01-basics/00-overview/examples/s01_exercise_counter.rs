// Overview section 1: Variables, mutability and shadowing

fn main() {
    let mut count = 0;
    count += 1; count += 1; count += 1;
    println!("{count}");

    let c = 0;
    let c = c + 1;
    let c = c + 1;
    let c = c + 1;
    println!("{c}");
}

// expect-stdout:
// 3
// 3
