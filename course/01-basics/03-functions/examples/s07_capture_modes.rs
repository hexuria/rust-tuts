// Lesson section 7: How capture works
// The thread is joined before its result is printed, so the output is deterministic.

fn main() {
    let greeting = String::from("hi");
    let say = || println!("{greeting}");   // captures &greeting
    say(); say();
    println!("still mine: {greeting}");

    let mut count = 0;
    let mut tick = || count += 1;          // captures &mut count; binding must be mut
    tick(); tick();
    println!("{count}");                    // 2 (tick's borrow has ended)

    let name = String::from("Ferris");
    let give = move || name;               // moves name in, and returns it out
    let n = give();                         // "Ferris"; give can't be called again
    println!("{n}");

    let data = vec![1, 2, 3];
    let h = std::thread::spawn(move || data.iter().sum::<i32>());
    println!("{}", h.join().unwrap());     // 6
}

// expect-stdout:
// hi
// hi
// still mine: hi
// 2
// Ferris
// 6
