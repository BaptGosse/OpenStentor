//! Compares what openstentor-goxlr writes and reads with the types of the daemon itself. Prints
//! every mismatch and exits with an error when there is one.

use std::process::ExitCode;
use std::time::Duration;

use goxlr_ipc::{
    DaemonRequest, DaemonResponse, DaemonStatus, GoXLRCommand, WebsocketRequest, WebsocketResponse,
};
use openstentor_goxlr::command::all_examples;
use openstentor_goxlr::fake::{FULL_FIXTURE, MINI_FIXTURE};
use openstentor_goxlr::{Client, FakeDaemon, Fixture, patch, protocol, types};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use strum::IntoEnumIterator;

#[derive(Default)]
struct Report {
    mismatches: usize,
}

impl Report {
    fn fail(&mut self, what: &str, why: impl std::fmt::Display) {
        self.mismatches += 1;
        println!("mismatch: {what}: {why}");
    }

    fn equal(&mut self, what: &str, ours: &Value, theirs: &Value) {
        if ours != theirs {
            self.fail(what, format!("ours {ours}, the daemon's {theirs}"));
        }
    }

    /// Reads `value` with a type of the daemon, writes it again and compares.
    fn round_trip<T: DeserializeOwned + Serialize>(&mut self, what: &str, value: &Value) {
        // Through text, as on the wire: single precision numbers keep their short form, and a
        // `Value` cannot hold an empty tuple variant such as `SaveProfile`.
        let again = serde_json::from_str::<T>(&value.to_string())
            .and_then(|read| serde_json::to_string(&read))
            .and_then(|text| serde_json::from_str::<Value>(&text));
        match again {
            Ok(again) => {
                for op in patch::diff(value, &again) {
                    self.fail(what, format!("{op:?}"));
                }
            }
            Err(e) => self.fail(what, e),
        }
    }

    fn values<T: IntoEnumIterator + Serialize>(&mut self, what: &str, ours: &[impl Serialize]) {
        let theirs: Vec<T> = T::iter().collect();
        match (serde_json::to_value(ours), serde_json::to_value(theirs)) {
            (Ok(ours), Ok(theirs)) => self.equal(what, &ours, &theirs),
            (ours, theirs) => self.fail(what, format!("{ours:?} {theirs:?}")),
        }
    }
}

macro_rules! enums {
    ($report:ident: $($name:ident),+ $(,)?) => {
        $($report.values::<goxlr_types::$name>(stringify!($name), types::$name::ALL);)+
    };
}

fn check_enums(report: &mut Report) {
    enums!(report:
        ChannelName, FaderName, InputDevice, OutputDevice, Mix, MuteFunction, MuteState,
        MicrophoneType, EqFrequencies, MiniEqFrequencies, EffectBankPresets, SampleBank,
        SampleButtons, SamplePlaybackMode, SamplePlayOrder, ReverbStyle, EchoStyle, PitchStyle,
        GenderStyle, MegaphoneStyle, RobotStyle, HardTuneStyle, HardTuneSource, Button, GateTimes,
        CompressorRatio, CompressorAttackTime, CompressorReleaseTime,
    );
    let theirs = [goxlr_types::DeviceType::Full, goxlr_types::DeviceType::Mini];
    match (serde_json::to_value(types::DeviceType::ALL), serde_json::to_value(theirs)) {
        (Ok(ours), Ok(theirs)) => report.equal("DeviceType", &ours, &theirs),
        (ours, theirs) => report.fail("DeviceType", format!("{ours:?} {theirs:?}")),
    }
}

fn check_commands(report: &mut Report) -> serde_json::Result<()> {
    for (id, command) in all_examples().into_iter().enumerate() {
        let value = serde_json::to_value(&command)?;
        report.round_trip::<GoXLRCommand>(&format!("{command:?}"), &value);
        let data = protocol::DaemonRequest::Command("S000000000001".into(), command);
        let request = serde_json::to_value(protocol::Request { id: id as u64, data })?;
        report.round_trip::<WebsocketRequest>("request", &request);
    }
    for data in [
        protocol::DaemonRequest::Ping,
        protocol::DaemonRequest::GetStatus,
        protocol::DaemonRequest::GetMicLevel("S000000000001".into()),
    ] {
        report.round_trip::<DaemonRequest>(&format!("{data:?}"), &serde_json::to_value(&data)?);
    }
    Ok(())
}

fn check_responses(report: &mut Report) -> serde_json::Result<()> {
    for data in [DaemonResponse::Ok, DaemonResponse::Error("no".into()), DaemonResponse::MicLevel(-12.5)] {
        let written = serde_json::to_string(&WebsocketResponse { id: u64::MAX, data })?;
        match serde_json::from_str::<protocol::Response>(&written) {
            Ok(read) => {
                report.equal("response", &serde_json::to_value(read)?, &serde_json::from_str(&written)?);
            }
            Err(e) => report.fail(&written, e),
        }
    }
    Ok(())
}

/// The fixtures, and the status the fake daemon has after every command, are statuses of the daemon.
fn check_statuses(report: &mut Report) -> Result<(), Box<dyn std::error::Error>> {
    for (name, text) in [("full.json", FULL_FIXTURE), ("mini.json", MINI_FIXTURE)] {
        report.round_trip::<DaemonStatus>(name, &serde_json::from_str(text)?);
    }
    let daemon = FakeDaemon::start(Fixture::Both)?;
    let (client, _events) = Client::connect(&daemon.address(), Duration::from_secs(5))?;
    for serial in ["S000000000001", "S000000000002"] {
        for command in all_examples() {
            // Some are refused, as the daemon would; what counts is the status left.
            let _ = client.send(serial, command);
        }
    }
    report.round_trip::<DaemonStatus>("status after every command", &daemon.status());
    Ok(())
}

fn check_patches(report: &mut Report) -> Result<(), Box<dyn std::error::Error>> {
    let full: Value = serde_json::from_str(FULL_FIXTURE)?;
    let mini: Value = serde_json::from_str(MINI_FIXTURE)?;
    let mut edited = full.clone();
    if let Some(files) = edited.get_mut("files").and_then(Value::as_object_mut) {
        files.insert("profiles".into(), serde_json::json!(["a", "b", "c"]));
        files.insert("a/b~c".into(), serde_json::json!([1, 2]));
        files.remove("presets");
    }
    let documents = [full, mini, edited];
    for old in &documents {
        for new in &documents {
            let ours = patch::diff(old, new);
            let read: json_patch::Patch = serde_json::from_value(serde_json::to_value(&ours)?)?;
            let mut theirs = old.clone();
            match json_patch::patch(&mut theirs, &read) {
                Ok(()) => report.equal("our patch applied by json-patch", new, &theirs),
                Err(e) => report.fail("our patch applied by json-patch", e),
            }

            let written = serde_json::to_string(&json_patch::diff(old, new))?;
            let read: Vec<patch::PatchOp> = serde_json::from_str(&written)?;
            let mut mine = old.clone();
            match patch::apply(&mut mine, &read) {
                Ok(()) => report.equal("json-patch's patch applied by us", &mine, new),
                Err(e) => report.fail("json-patch's patch applied by us", e),
            }
        }
    }
    Ok(())
}

fn run(report: &mut Report) -> Result<(), Box<dyn std::error::Error>> {
    check_enums(report);
    check_commands(report)?;
    check_responses(report)?;
    check_statuses(report)?;
    check_patches(report)
}

fn main() -> ExitCode {
    let mut report = Report::default();
    if let Err(e) = run(&mut report) {
        report.fail("the check itself", e);
    }
    println!("{} mismatches", report.mismatches);
    if report.mismatches == 0 { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}
