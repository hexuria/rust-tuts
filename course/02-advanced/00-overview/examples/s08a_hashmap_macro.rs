// Overview section 8: Macros

use std::collections::HashMap;

macro_rules! hashmap {
    ($($k:expr => $v:expr),* $(,)?) => {{
        let mut m = HashMap::new();
        $( m.insert($k, $v); )*
        m
    }};
}

fn main() {
    let ages = hashmap! { "ana" => 31, "ben" => 27, };
    println!("{}", ages["ben"]); // 27
}

// expect-stdout:
// 27
