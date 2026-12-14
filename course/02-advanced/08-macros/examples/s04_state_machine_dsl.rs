// Lesson section 4: Recursion and tt munchers

macro_rules! state_machine {
    (
        $name:ident { $($state:ident),+ $(,)? }
        $( $from:ident --$event:ident--> $to:ident; )*
    ) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        enum $name { $($state),+ }
        impl $name {
            fn on(self, event: &str) -> Option<Self> {
                match (self, event) {
                    $( ($name::$from, stringify!($event)) => Some($name::$to), )*
                    _ => None,
                }
            }
        }
    };
}
state_machine! {
    Door { Closed, Open, Locked }
    Closed --open--> Open;
    Open --close--> Closed;
    Closed --lock--> Locked;
    Locked --unlock--> Closed;
}
fn main() {
    let d = Door::Closed;
    assert_eq!(d.on("open"), Some(Door::Open));
    assert_eq!(d.on("lock").and_then(|d| d.on("open")), None);
}
