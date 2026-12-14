// Lesson section 3: Early return

fn first_even(nums: &[i32]) -> Option<i32> {
    for &n in nums {
        if n % 2 == 0 {
            return Some(n);       // leave the fn from inside the loop
        }
    }
    None                         // tail: the fall-through result
}

fn classify(n: i32) -> &'static str {
    if n < 0 {
        return "negative";        // guard clause
    }
    if n == 0 { "zero" } else { "positive" }   // if/else as the tail
}

fn main() {
    println!("{:?} {:?}", first_even(&[1, 3, 4, 6]), first_even(&[1, 3]));
    println!("{} {} {}", classify(-2), classify(0), classify(7));
}

// expect-stdout:
// Some(4) None
// negative zero positive
