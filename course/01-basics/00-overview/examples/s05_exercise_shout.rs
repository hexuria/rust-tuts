// Overview section 5: Ownership

fn main() {
    fn shout(s: String) -> String {
        s.to_uppercase()
    }

    let msg = String::from("hi");
    let loud = shout(msg);   // ownership goes in, a new String comes out
    println!("{loud}");
}

// expect-stdout:
// HI
