// Lesson section 6: The Iterator trait and laziness

fn main() {
    let v = [1, 2, 3, 4, 5, 6];

    // flat_map, and flatten over nested iterables or Options
    let fm: String = ["hi", "yo"].iter().flat_map(|w| w.chars()).collect();
    assert_eq!(fm, "hiyo");
    let flat: Vec<i32> = vec![vec![1], vec![], vec![2, 3]].into_iter().flatten().collect();
    assert_eq!(flat, [1, 2, 3]);
    let somes: Vec<i32> = [Some(1), None, Some(3)].into_iter().flatten().collect();
    assert_eq!(somes, [1, 3]);

    // scan threads state through; returning None would stop it
    let running: Vec<i32> = v.iter().scan(0, |acc, &x| { *acc += x; Some(*acc) }).collect();
    assert_eq!(running, [1, 3, 6, 10, 15, 21]);

    // take_while and skip_while
    let tw: Vec<i32> = v.iter().copied().take_while(|&x| x < 3).collect();
    assert_eq!(tw, [1, 2]);
    let sw: Vec<i32> = v.iter().copied().skip_while(|&x| x < 5).collect();
    assert_eq!(sw, [5, 6]);

    // peekable: look at the next item without consuming it (run-length encoding)
    let mut it = [1, 1, 2, 3, 3, 3].into_iter().peekable();
    let mut runs = Vec::new();
    while let Some(x) = it.next() {
        let mut n = 1;
        while it.peek() == Some(&x) {
            it.next();
            n += 1;
        }
        runs.push((x, n));
    }
    assert_eq!(runs, [(1, 2), (2, 1), (3, 3)]);
}
