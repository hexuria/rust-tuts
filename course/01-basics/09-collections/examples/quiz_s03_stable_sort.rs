// Lesson section 3 quiz: sort_by_key is stable

fn main() {
    let mut people = vec![("cy", 30), ("al", 25), ("bo", 30), ("di", 25)];
    people.sort_by_key(|&(_, age)| age);
    let names: Vec<&str> = people.iter().map(|&(n, _)| n).collect();
    println!("{names:?}");
}

// expect-stdout:
// ["al", "di", "cy", "bo"]
