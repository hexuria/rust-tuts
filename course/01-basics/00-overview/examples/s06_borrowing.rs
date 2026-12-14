// Overview section 6: Borrowing and references

fn main() {
    fn len(s: &str) -> usize { s.len() }   // prefer &str over &String
    fn exclaim(s: &mut String) { s.push('!'); }

    let mut s = String::from("hi");
    let n = len(&s);        // borrow, s still owned here
    exclaim(&mut s);         // mutable borrow
    println!("{s} {n}");     // hi! 2
}

// expect-stdout:
// hi! 2
