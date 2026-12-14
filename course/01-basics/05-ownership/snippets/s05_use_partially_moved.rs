// expect-error: E0382
// Lesson section 5: rustc: borrow of partially moved value: `p`

#[derive(Debug)]
struct Person { name: String, age: u32 }

fn main() {
    let p = Person { name: String::from("Ana"), age: 30 };
    let name = p.name;
    println!("{:?}", p);
}
