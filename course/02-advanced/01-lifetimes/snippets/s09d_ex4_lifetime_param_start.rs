// Lesson section 9: Exercises (starting point: must fail as the README says)
// expect-error: E0597

fn count_and_len<'a, C: 'a>(c: C) -> (usize, usize)
where
    &'a C: IntoIterator<Item = &'a String>,
{
    let count = (&c).into_iter().count();
    let mut len = 0;
    for s in &c {
        len += s.len();
    }
    (count, len)
}

fn main() {
    println!("{:?}", count_and_len(vec![String::from("ab")]));
}
