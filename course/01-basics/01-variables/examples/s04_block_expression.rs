// Lesson section 4: Scope, blocks and deferred initialisation

fn main() {
    let area = {
        let w = 3;
        let h = 4;
        w * h                      // no semicolon: this is the block's value
    };                             // w and h are gone
    println!("{area}");            // 12
}

// expect-stdout:
// 12
