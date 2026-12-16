//! OpenCaster desktop application: console view model, connection worker, show files,
//! user interface bridge and command line.

pub use opencaster_ui::*;

pub mod api;
pub mod backend;
pub mod backups;
pub mod board;
pub mod bridge;
pub mod cli;
pub mod connection;
pub mod gui;
pub mod library;
pub mod meters;
pub mod pages;
pub mod paths;
pub mod prefs;
pub mod shows;
pub mod transfers;
pub mod view;
pub mod worker;
