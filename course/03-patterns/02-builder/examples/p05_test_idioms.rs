// Primer: Before the exercises

struct Fixture {
    next_id: u32,
}

impl Fixture {
    fn build(&mut self) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }
}

fn main() {
    let toppings: Vec<String> = vec!["mushroom".to_string(), "olive".to_string()];
    assert_eq!(toppings, ["mushroom", "olive"]); // Vec<String> == [&str; 2]

    let name: Option<&str> = Some("ana");
    let min_age: Option<u32> = None;
    let criteria = [name.map(|n| format!("name = '{n}'")), min_age.map(|a| format!("age >= {a}"))];
    let kept: Vec<String> = criteria.into_iter().flatten().collect(); // None items vanish
    println!("{}", kept.join(" AND ")); // name = 'ana'

    let items = vec![("gear".to_string(), 700_u32), ("bolt".to_string(), 300)];
    let total: u32 = items.iter().map(|(_, c)| c).sum(); // sums &u32 values
    println!("{total}"); // 1000

    let mut f = Fixture { next_id: 1 };
    let _ = f.build(); // throw id 1 away on purpose
    let batch: Vec<u32> = (0..3).map(|_| f.build()).collect(); // the closure borrows f mutably
    println!("{batch:?} {}", f.build()); // [2, 3, 4] 5
}

// expect-stdout:
// name = 'ana'
// 1000
// [2, 3, 4] 5
