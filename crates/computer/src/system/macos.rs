use super::Routing;

#[path = "unix.rs"]
mod unix;

pub use unix::is_executable;

pub const ROUTING: Routing = Routing {
    by_openstentor: false,
    title: "macOS chooses where applications play",
    explanation: "macOS has one output for the whole computer and offers no way for a program to move the \
                  sound of another one, short of installing a virtual sound driver. OpenStentor does not \
                  install one.",
    steps: &[
        "Choose the console as the output and the input of the computer in System Settings, Sound.",
        "Applications with their own sound settings, such as Discord, OBS or Logic, can use another of \
         the console's devices: choose it there, for example the Chat device for a call.",
    ],
    settings: Some("x-apple.systempreferences:com.apple.Sound-Settings.extension"),
};
