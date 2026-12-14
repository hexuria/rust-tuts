// Lesson section 3: Borrowing two nodes at once

#[derive(Debug)]
struct Account {
    balance: i64,
}

/// Two distinct elements of one slice, both mutable. Panics if `i == j`.
fn pair_mut<T>(v: &mut [T], i: usize, j: usize) -> (&mut T, &mut T) {
    assert_ne!(i, j, "pair_mut needs two different indices");
    if i < j {
        let (left, right) = v.split_at_mut(j);
        (&mut left[i], &mut right[0])
    } else {
        let (left, right) = v.split_at_mut(i);
        (&mut right[0], &mut left[j])
    }
}

fn main() {
    let mut accounts = vec![Account { balance: 100 }, Account { balance: 5 }, Account { balance: 0 }];

    let (from, to) = pair_mut(&mut accounts, 0, 2);
    from.balance -= 30;
    to.balance += 30;

    // std since Rust 1.86: any number of indices, checked for overlap.
    if let Ok([a, b]) = accounts.get_disjoint_mut([2, 1]) {
        a.balance -= 10;
        b.balance += 10;
    }

    // Values that are Copy: read first, then write. No overlap question at all.
    let total = accounts[0].balance + accounts[1].balance;
    accounts[2].balance = total;

    println!("{accounts:?}");
}

// expect-stdout:
// [Account { balance: 70 }, Account { balance: 15 }, Account { balance: 85 }]
