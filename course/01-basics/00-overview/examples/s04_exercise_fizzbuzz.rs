// Overview section 4: Control flow

fn main() {
    for i in 1..=15 {
        let out = if i % 15 == 0 { "FizzBuzz".to_string() }
            else if i % 3 == 0 { "Fizz".to_string() }
            else if i % 5 == 0 { "Buzz".to_string() }
            else { i.to_string() };
        println!("{out}");
    }
}

// expect-stdout:
// 1
// 2
// Fizz
// 4
// Buzz
// Fizz
// 7
// 8
// Fizz
// Buzz
// 11
// Fizz
// 13
// 14
// FizzBuzz
