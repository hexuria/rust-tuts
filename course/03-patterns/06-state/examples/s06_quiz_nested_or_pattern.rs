// Lesson section 6: Hierarchical and nested states
// Quiz: an or-pattern across nested variants.

#![allow(dead_code)]
#[derive(Debug)]
enum Playback { Playing { pos: u32 }, Paused { pos: u32 } }

#[derive(Debug)]
enum PlayerState { Stopped, Loaded { track: String, playback: Playback } }

fn position(s: &PlayerState) -> Option<u32> {
    match s {
        PlayerState::Loaded {
            playback: Playback::Playing { pos } | Playback::Paused { pos },
            ..
        } => Some(*pos),
        PlayerState::Stopped => None,
    }
}

fn main() {
    let states = [
        PlayerState::Stopped,
        PlayerState::Loaded { track: "a".into(), playback: Playback::Playing { pos: 3 } },
        PlayerState::Loaded { track: "b".into(), playback: Playback::Paused { pos: 7 } },
    ];
    let v: Vec<_> = states.iter().map(position).collect();
    println!("{v:?}");
}

// expect-stdout:
// [None, Some(3), Some(7)]
