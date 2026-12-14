// Primer: Before the exercises
// expect-stdout:
// 0
// Some(2)
// 2
// true
// false
use std::cell::Cell;

fn main() {
    // A counter that the closure can bump through a shared reference.
    let pulled = Cell::new(0);
    let src = (1..=6).inspect(|_| pulled.set(pulled.get() + 1));

    // Building an adapter chain pulls nothing.
    let mut evens = src.filter(|n| n % 2 == 0);
    println!("{}", pulled.get()); // 0

    // Each next() pulls only as many items as it needs.
    println!("{:?}", evens.next()); // Some(2)
    println!("{}", pulled.get()); // 2

    // ptr::eq compares addresses, not values: proof that no copy was made.
    let names = vec![String::from("ann"), String::from("bob")];
    let second: &String = names.get(1).unwrap();
    println!("{}", std::ptr::eq(second, &names[1])); // true
    let copy = names[1].clone();
    println!("{}", std::ptr::eq(&copy, &names[1])); // false
}
