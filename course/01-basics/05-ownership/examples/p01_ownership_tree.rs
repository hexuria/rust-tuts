// Primer: Mental model
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct Folder {
    name: Noisy,
    items: Vec<Noisy>,
}

fn main() {
    let f = Folder {
        name: Noisy("folder"),
        items: vec![Noisy("a"), Noisy("b")],
    };
    println!("{} holds {}", f.name.0, f.items.len());   // folder holds 2
}   // dropping the root f drops everything it owns: drop folder, drop a, drop b

// expect-stdout:
// folder holds 2
// drop folder
// drop a
// drop b
