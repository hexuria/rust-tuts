// Lesson section 5: Partial moves out of structs

#[derive(Debug)]
struct Person { name: String, age: u32 }

fn main() {
    let p = Person { name: String::from("Ana"), age: 30 };
    let name = p.name;            // moves just the name field
    println!("{name} {}", p.age);  // fine: age was never moved (and it's Copy anyway)
    // println!("{:?}", p);        // error[E0382]: borrow of partially moved value: `p`

    // Destructure but borrow some fields with `ref`, so nothing is moved:
    let p2 = Person { name: String::from("Bo"), age: 4 };
    let Person { ref name, age } = p2;   // name: &String, age: u32 (copied)
    println!("{name} {age} {:?}", p2);    // p2 still whole
}

// expect-stdout:
// Ana 30
// Bo 4 Person { name: "Bo", age: 4 }
