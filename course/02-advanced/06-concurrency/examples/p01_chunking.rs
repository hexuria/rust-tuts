// Primer: Before the exercises
fn ranges(n: u64, workers: u64) -> Vec<(u64, u64)> {
    let chunk = n.div_ceil(workers); // rounds up: 10 / 3 gives 4
    (0..workers)
        .map(|w| (w * chunk + 1, ((w + 1) * chunk).min(n)))
        .collect()
}

fn main() {
    println!("{:?}", ranges(10, 3)); // [(1, 4), (5, 8), (9, 10)]
    println!("{:?}", ranges(3, 5)); // [(1, 1), (2, 2), (3, 3), (4, 3), (5, 3)]
    println!("{}", (4..=3u64).sum::<u64>()); // 0: an inclusive range with start > end is empty

    let lines = ["a", "b", "c", "d", "e"];
    let parts: Vec<&[&str]> = lines.chunks(2).collect(); // the last chunk may be shorter
    println!("{parts:?}"); // [["a", "b"], ["c", "d"], ["e"]]
}

// expect-stdout:
// [(1, 4), (5, 8), (9, 10)]
// [(1, 1), (2, 2), (3, 3), (4, 3), (5, 3)]
// 0
// [["a", "b"], ["c", "d"], ["e"]]
