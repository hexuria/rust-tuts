// Overview section 1: Variables, mutability and shadowing (quiz)

fn main() {
    let x = 5;
    let x = x + 1;
    {
        let x = x * 2;
        println!("{x}");
    }
    println!("{x}");
}

// expect-stdout:
// 12
// 6
