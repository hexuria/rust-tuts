// Lesson section 6: Hierarchical and nested states
// What not to do: orthogonal flags multiplied into variants.

// Don't: every orthogonal flag doubles the variants
enum FlatPlayer {
    Stopped,
    StoppedMuted,
    Playing { track: String, pos: u32 },
    PlayingMuted { track: String, pos: u32 },
    Paused { track: String, pos: u32 },
    PausedMuted { track: String, pos: u32 },
    // add shuffle on/off and this becomes 12 variants
}

fn main() {}
