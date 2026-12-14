// Primer: Before the exercises
struct Insert {
    at: usize,
    text: String,
}

fn push_or_merge(stack: &mut Vec<Insert>, new: Insert) {
    // last_mut() is an Option<&mut Insert>, so `at` is a &mut usize and `text` a &mut String;
    // &new is a &Insert, so `new_at` is a &usize and `new_text` a &String
    if let (
        Some(Insert { at, text }),
        Insert {
            at: new_at,
            text: new_text,
        },
    ) = (stack.last_mut(), &new)
    {
        if *at + text.len() == *new_at {
            text.push_str(new_text);
            return;
        }
    }
    stack.push(new);
}

fn undo(stack: &mut Vec<Insert>) -> bool {
    // let-else: bind on a match, otherwise the else block must leave the function
    let Some(top) = stack.pop() else {
        return false;
    };
    println!("undo {:?} at {}", top.text, top.at); // undo "x" at 0, then undo "abc" at 0
    true
}

fn main() {
    let mut stack = Vec::new();
    push_or_merge(&mut stack, Insert { at: 0, text: "ab".into() });
    push_or_merge(&mut stack, Insert { at: 2, text: "c".into() }); // contiguous: merged
    push_or_merge(&mut stack, Insert { at: 0, text: "x".into() }); // not contiguous
    println!("{} steps", stack.len()); // 2 steps
    while undo(&mut stack) {}
}

// expect-stdout:
// 2 steps
// undo "x" at 0
// undo "abc" at 0
