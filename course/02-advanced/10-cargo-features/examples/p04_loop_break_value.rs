// Primer: Before the exercises

use std::collections::BTreeMap;

#[derive(Default)]
struct Spec {
    parent: Option<String>,
    level: Option<u8>,
}

fn main() {
    let specs = BTreeMap::from([
        ("child", Spec { parent: Some("base".into()), ..Default::default() }),
        ("base", Spec { level: Some(2), ..Default::default() }),
    ]);

    let mut current = "child";
    let level = loop {
        // `let ... else`: bind on success, otherwise run a block that must leave.
        let Some(spec) = specs.get(current) else {
            break Err(format!("unknown `{current}`"));
        };
        match spec.parent.as_deref() {
            Some(p) => current = p,                     // &Option<String> -> Option<&str>
            None => break Ok(spec.level.unwrap_or(0)), // `loop` hands this value out
        }
    };
    println!("{level:?}"); // Ok(2)

    let missing = specs.get("nope").ok_or_else(|| "no such spec".to_string());
    println!("{:?}", missing.err()); // Some("no such spec")
    println!("{}", specs.get("child").is_some_and(|s| s.parent.is_some())); // true
}

// expect-stdout:
// Ok(2)
// Some("no such spec")
// true
