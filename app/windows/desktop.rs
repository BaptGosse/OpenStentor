//! The program behind the OpenStentor shortcut on Windows: the same as `openstentor`, without a
//! console window.

#![cfg_attr(windows, windows_subsystem = "windows")]

#[path = "../src/main.rs"]
mod program;

fn main() -> std::process::ExitCode {
    program::main()
}
