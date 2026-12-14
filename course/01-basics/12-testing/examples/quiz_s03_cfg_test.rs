// Lesson section 3 quiz: cfg(test) code is not part of a normal build

#[cfg(test)]
fn only_in_tests() -> u32 {
    42
}

fn main() {
    println!("cfg!(test) = {}", cfg!(test));
    // only_in_tests(); // what if you uncomment this?
}

// expect-stdout:
// cfg!(test) = false
