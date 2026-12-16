use super::Routing;

#[path = "unix.rs"]
mod unix;

pub use unix::is_executable;

pub const ROUTING: Routing = Routing {
    by_openstentor: true,
    title: "Applications and console channels",
    explanation: "OpenStentor moves applications between the console's channels through PipeWire.",
    steps: &[],
    settings: None,
};
