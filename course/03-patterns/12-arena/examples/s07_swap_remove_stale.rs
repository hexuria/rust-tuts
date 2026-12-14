// Lesson section 7: Deleting nodes

fn main() {
    let mut players = vec!["ann", "bob", "cy", "dee"];
    let bob = 1; // ids handed out earlier
    let dee = 3;

    let removed = players.swap_remove(bob); // O(1): "dee" moves into slot 1
    println!("removed {removed}, now {players:?}");

    // Somebody still holds the old ids:
    println!("id {bob} now names {:?}", players.get(bob));
    println!("id {dee} now names {:?}", players.get(dee));
}

// expect-stdout:
// removed bob, now ["ann", "dee", "cy"]
// id 1 now names Some("dee")
// id 3 now names None
