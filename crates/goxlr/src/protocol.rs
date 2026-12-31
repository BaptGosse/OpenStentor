//! The messages on the WebSocket, limited to what OpenStentor uses.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::command::Command;
use crate::patch::PatchOp;

/// The path of the WebSocket on the daemon's web server.
pub const PATH: &str = "/api/websocket";
/// The `id` of the messages the daemon sends on its own.
pub const PUSH_ID: u64 = u64::MAX;

/// What a client asks.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum DaemonRequest {
    Ping,
    GetStatus,
    /// The level of the microphone of the mixer with this serial number.
    GetMicLevel(String),
    /// A command for the mixer with this serial number.
    Command(String, Command),
}

/// What the daemon answers or pushes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum DaemonResponse {
    Ok,
    Error(String),
    MicLevel(f64),
    Status(Value),
    Patch(Vec<PatchOp>),
}

/// A request with its identifier.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Request {
    pub id: u64,
    pub data: DaemonRequest,
}

/// An answer with the identifier of its request, or [`PUSH_ID`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Response {
    pub id: u64,
    pub data: DaemonResponse,
}
