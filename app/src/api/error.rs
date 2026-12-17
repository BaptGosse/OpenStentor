//! Errors of the automation interface, with codes that never change between versions.

use std::fmt;

use serde::{Deserialize, Serialize};
use serde_json::{Value as Json, json};

/// Machine-readable reason of a failed request. The names and numbers are part of the API.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    ParseError,
    InvalidRequest,
    MethodNotFound,
    InvalidParams,
    Internal,
    NotConnected,
    UnknownChannel,
    AmbiguousChannel,
    UnknownPad,
    UnknownParameter,
    ReadOnly,
    NotAllowed,
    WrongState,
    Timeout,
    TooLarge,
    Unsupported,
    Failed,
    NotRunning,
    UnknownConsole,
    AmbiguousConsole,
    UnknownSound,
}

impl ErrorCode {
    /// JSON-RPC error number.
    pub fn number(self) -> i32 {
        match self {
            ErrorCode::ParseError => -32700,
            ErrorCode::InvalidRequest => -32600,
            ErrorCode::MethodNotFound => -32601,
            ErrorCode::InvalidParams => -32602,
            ErrorCode::Internal => -32603,
            ErrorCode::NotConnected => -32000,
            ErrorCode::UnknownChannel => -32001,
            ErrorCode::AmbiguousChannel => -32002,
            ErrorCode::UnknownPad => -32003,
            ErrorCode::UnknownParameter => -32004,
            ErrorCode::ReadOnly => -32005,
            ErrorCode::NotAllowed => -32006,
            ErrorCode::WrongState => -32007,
            ErrorCode::Timeout => -32008,
            ErrorCode::TooLarge => -32009,
            ErrorCode::Unsupported => -32010,
            ErrorCode::Failed => -32011,
            ErrorCode::NotRunning => -32012,
            ErrorCode::UnknownConsole => -32013,
            ErrorCode::AmbiguousConsole => -32014,
            ErrorCode::UnknownSound => -32015,
        }
    }

    /// Stable name, as found in `error.data.code`.
    pub fn name(self) -> &'static str {
        match self {
            ErrorCode::ParseError => "parse_error",
            ErrorCode::InvalidRequest => "invalid_request",
            ErrorCode::MethodNotFound => "method_not_found",
            ErrorCode::InvalidParams => "invalid_params",
            ErrorCode::Internal => "internal",
            ErrorCode::NotConnected => "not_connected",
            ErrorCode::UnknownChannel => "unknown_channel",
            ErrorCode::AmbiguousChannel => "ambiguous_channel",
            ErrorCode::UnknownPad => "unknown_pad",
            ErrorCode::UnknownParameter => "unknown_parameter",
            ErrorCode::ReadOnly => "read_only",
            ErrorCode::NotAllowed => "not_allowed",
            ErrorCode::WrongState => "wrong_state",
            ErrorCode::Timeout => "timeout",
            ErrorCode::TooLarge => "too_large",
            ErrorCode::Unsupported => "unsupported",
            ErrorCode::Failed => "failed",
            ErrorCode::NotRunning => "not_running",
            ErrorCode::UnknownConsole => "unknown_console",
            ErrorCode::AmbiguousConsole => "ambiguous_console",
            ErrorCode::UnknownSound => "unknown_sound",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ApiError {
    pub code: ErrorCode,
    pub message: String,
}

impl ApiError {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        ApiError { code, message: message.into() }
    }

    /// The JSON-RPC `error` object.
    pub fn to_rpc(&self) -> Json {
        json!({ "code": self.code.number(), "message": self.message, "data": { "code": self.code.name() } })
    }

    /// Reads a JSON-RPC `error` object; unknown codes become [`ErrorCode::Internal`].
    pub fn from_rpc(error: &Json) -> ApiError {
        let code = error
            .pointer("/data/code")
            .and_then(|c| serde_json::from_value(c.clone()).ok())
            .unwrap_or(ErrorCode::Internal);
        let message = error.get("message").and_then(Json::as_str).unwrap_or("unknown error");
        ApiError::new(code, message)
    }
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ApiError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn errors_survive_the_wire() {
        let e = ApiError::new(ErrorCode::UnknownChannel, "no channel 12");
        let rpc = e.to_rpc();
        assert_eq!(rpc["code"], -32001);
        assert_eq!(rpc["data"]["code"], "unknown_channel");
        assert_eq!(ApiError::from_rpc(&rpc), e);
        assert_eq!(ApiError::from_rpc(&json!({"code": 1, "message": "x"})).code, ErrorCode::Internal);
    }

    #[test]
    fn names_match_serde() {
        for code in
            [
                ErrorCode::ParseError,
                ErrorCode::NotRunning,
                ErrorCode::WrongState,
                ErrorCode::AmbiguousConsole,
                ErrorCode::UnknownSound,
            ]
        {
            assert_eq!(serde_json::to_value(code).expect("serialize"), json!(code.name()));
        }
    }
}
