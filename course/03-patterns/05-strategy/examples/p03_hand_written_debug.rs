// Primer: Before the exercises
use std::fmt;
use std::sync::Arc;

enum Rule {
    None,
    Percent(u8),
    Custom { name: &'static str, f: Arc<dyn Fn(u64) -> u64> },
}

impl fmt::Debug for Rule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Rule::None => f.write_str("None"),
            Rule::Percent(p) => f.debug_tuple("Percent").field(p).finish(),
            Rule::Custom { name, .. } => write!(f, "Custom({name})"),
        }
    }
}

fn main() {
    let rules = vec![Rule::None, Rule::Percent(20), Rule::Custom { name: "bulk", f: Arc::new(|c| c / 2) }];
    println!("{rules:?}"); // [None, Percent(20), Custom(bulk)]
    println!("{:#?}", rules[1]); // pretty form: one field per line
    if let Rule::Custom { f, .. } = &rules[2] {
        println!("{}", f(10)); // 5: call through the Arc like a function
    }
}

// expect-stdout:
// [None, Percent(20), Custom(bulk)]
// Percent(
//     20,
// )
// 5
