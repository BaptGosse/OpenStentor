//! OpenCaster desktop application: console view model, connection worker, show files,
//! user interface bridge and command line.

#[allow(clippy::all, clippy::unwrap_used, clippy::print_stdout, clippy::todo)]
mod generated {
    slint::include_modules!();
}

pub use generated::*;

pub mod backend;
pub mod bridge;
pub mod cli;
pub mod gui;
pub mod meters;
pub mod pages;
pub mod paths;
pub mod shows;
pub mod view;
pub mod worker;
