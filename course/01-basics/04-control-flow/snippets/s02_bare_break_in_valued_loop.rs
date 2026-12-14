// expect-error: E0308
// Lesson section 2: pitfall. A bare `break;` means `break ()`, which clashes with `break i`.

fn main() {
    let mut i = 0;
    let r = loop {
        i += 1;
        if i > 3 { break i; }
        if i == 2 { break; }
    };
}
