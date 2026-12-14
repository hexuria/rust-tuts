// Lesson section 6: Hierarchical and nested states
// A player with a superstate (Loaded) holding a nested Playback machine.

#![allow(dead_code)] // main never sends Stop
#[derive(Debug, Clone, Copy, PartialEq)]
enum Playback {
    Playing { pos: u32 },
    Paused { pos: u32 },
}

#[derive(Debug, Clone, PartialEq)]
enum PlayerState {
    Stopped,
    Loaded { track: String, playback: Playback },
}

enum Cmd {
    Load(String),
    PlayPause,
    Tick,
    Stop,
    Mute,
}

struct Player {
    volume: u8,
    muted: bool,
    state: PlayerState,
}

impl Playback {
    // inner machine: only knows about play/pause/tick
    fn step(self, cmd: &Cmd) -> Playback {
        match (self, cmd) {
            (Playback::Paused { pos }, Cmd::PlayPause) => Playback::Playing { pos },
            (Playback::Playing { pos }, Cmd::PlayPause) => Playback::Paused { pos },
            (Playback::Playing { pos }, Cmd::Tick) => Playback::Playing { pos: pos + 1 },
            (other, _) => other,
        }
    }
}

impl Player {
    fn handle(&mut self, cmd: Cmd) {
        match cmd {
            // handled the same way in every state
            Cmd::Mute => self.muted = !self.muted,
            Cmd::Stop => self.state = PlayerState::Stopped,
            Cmd::Load(track) => {
                self.state = PlayerState::Loaded { track, playback: Playback::Paused { pos: 0 } };
            }
            // delegated to the nested machine, if there is one
            Cmd::PlayPause | Cmd::Tick => {
                if let PlayerState::Loaded { playback, .. } = &mut self.state {
                    *playback = playback.step(&cmd);
                }
            }
        }
    }
}

fn main() {
    let mut p = Player { volume: 5, muted: false, state: PlayerState::Stopped };
    let cmds = [
        Cmd::PlayPause, // ignored: nothing loaded
        Cmd::Load("intro.ogg".to_string()),
        Cmd::PlayPause,
        Cmd::Tick,
        Cmd::Tick,
        Cmd::Mute,
        Cmd::PlayPause,
    ];
    for c in cmds {
        p.handle(c);
    }
    println!("{:?} muted={} volume={}", p.state, p.muted, p.volume);
}

// expect-stdout:
// Loaded { track: "intro.ogg", playback: Paused { pos: 2 } } muted=true volume=5
