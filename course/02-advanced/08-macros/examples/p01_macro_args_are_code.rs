// Primer: Mental model
// expect-stdout:
// naive: 9 after 3 calls
// once: 9 after 2 calls
fn bump(calls: &mut u32, v: i32) -> i32 {
    *calls += 1;
    v
}

// $a and $b are pasted wherever they appear: the winner runs twice.
macro_rules! max_naive {
    ($a:expr, $b:expr) => { if $a >= $b { $a } else { $b } };
}

// Bind each argument once, then compare the values.
macro_rules! max_once {
    ($a:expr, $b:expr) => {{
        let a = $a;
        let b = $b;
        if a >= b { a } else { b }
    }};
}

fn main() {
    let mut calls = 0;
    let m = max_naive!(bump(&mut calls, 4), bump(&mut calls, 9));
    println!("naive: {m} after {calls} calls"); // naive: 9 after 3 calls

    let mut calls = 0;
    let m = max_once!(bump(&mut calls, 4), bump(&mut calls, 9));
    println!("once: {m} after {calls} calls"); // once: 9 after 2 calls
}
