// Lesson section 6: The Iterator trait and laziness
// expect-warning: `Iterator::map` call that discard the iterator's values
// A closure returning () also triggers the map_unit_fn lint, which suggests for_each.

fn main() {
    let v = vec![1, 2, 3];
    v.iter().map(|x| println!("{x}"));
}
