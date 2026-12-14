// Lesson section 7: Operator and conversion traits

fn main() {
    use std::collections::HashMap;

    fn byte_len<S: AsRef<str>>(s: S) -> usize {
        s.as_ref().len()
    }

    let mut m: HashMap<String, i32> = HashMap::new();
    m.insert("k".to_string(), 1);
    println!("{:?} {}", m.get("k"), byte_len("abc") + byte_len(String::from("hi"))); // Some(1) 5
}

// expect-stdout:
// Some(1) 5
