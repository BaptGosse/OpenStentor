//! Row to code check: every property name of the reference console state must either appear in
//! the code of the model and of the application (a quoted name outside the unit tests), or be
//! listed below with the reason why it is left alone. A new firmware property, or a property
//! that someone stopped reading, makes the first test fail, so gaps stay visible.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value as Json;

const FIXTURE: &str = include_str!("../fixtures/rodecaster-pro-ii-1.7.7.json");

/// Names (or prefixes ending in `*`) left alone on purpose, with the reason.
const IGNORED: &[(&str, &str)] = &[
    ("appCompression", "preference of the official application kept in the console, no effect on sound"),
    ("appMonitorMix", "preference of the official application kept in the console, no effect on sound"),
    ("appOutputDevice", "preference of the official application kept in the console, no effect on sound"),
    ("appRecording", "preference of the official application kept in the console, no effect on sound"),
    ("eqParamMode*", "preference of the official application kept in the console, no effect on sound"),
    ("rcSyncChannel*", "RØDECaster Sync routing, not modelled"),
    ("rcSyncCaptureMode", "RØDECaster Sync, meaning unknown"),
    ("rcSyncModeRequest", "RØDECaster Sync, effect unknown"),
    ("build*", "build identification, shown through the generic BUILD reader"),
    ("channelListenSource", "unknown"),
    ("channelTalkbackEnable", "talkback, not offered"),
    ("currentShowIcon", "belongs to the shows epic"),
    ("encoder*", "front encoder, belongs to the automation epic"),
    ("meter*", "levels arrive in the meter stream, not as state"),
    ("potMin", "constant 0"),
    ("mutePressed", "mute button of a strip, belongs to the automation epic"),
    ("bt*", "Bluetooth pairing and scan, belongs to the connection epic; addresses are sensitive"),
    ("wifi*", "Wi-Fi settings and scan, belongs to the connection epic; names and keys are sensitive"),
    ("cell*", "cellular settings, belongs to the connection epic"),
    ("primaryDns", "network address, sensitive"),
    ("secondaryDns", "network address, sensitive"),
    ("subnetMask", "network address, sensitive"),
    ("staticIpSet", "network settings, belongs to the connection epic"),
    ("proxy*", "proxy settings, credentials, never read"),
    ("radio*", "wireless pairing requests, not offered"),
    ("rxRadioId", "identity of a receiver, sensitive"),
    ("tx*", "transmitter details beyond model and gain assist: serial number and radio data are sensitive"),
    ("cloudUpload*", "cloud upload, not offered"),
    ("errorMessage", "cloud sign-in, not offered"),
    ("hasValidToken", "cloud sign-in, not offered"),
    ("requestSign*", "cloud sign-in, not offered"),
    ("responsePending", "cloud sign-in, not offered"),
    ("userCode", "cloud sign-in, sensitive"),
    ("userName", "cloud sign-in, sensitive"),
    ("verificationURL*", "cloud sign-in, sensitive"),
    (
        "padRecord*",
        "recording to a pad restarted a console in every trial: belongs to the pads epic, guarded",
    ),
    ("playerEnv*", "player trim, not offered"),
    ("playerFileSize", "not needed"),
    ("playerJumpToSample", "seek, likely but not offered"),
    ("playerSpeed", "unknown"),
    ("showControlUpdating", "belongs to the shows epic"),
    ("autoReconnect", "CallMe and Icecast settings, credentials: belongs to another epic"),
    ("dtmfMode", "CallMe settings, belongs to another epic"),
    ("enableRFCDuplication", "CallMe settings, belongs to another epic"),
    ("enableVideoStream", "CallMe settings, belongs to another epic"),
    ("forceCodecChoice", "CallMe settings, belongs to another epic"),
    ("icecast*", "Icecast stream, credentials: belongs to another epic"),
    ("incoming*", "CallMe settings, belongs to another epic"),
    ("nonHTTPSInterface", "CallMe settings, belongs to another epic"),
    ("receiveJitterBuffer*", "CallMe settings, belongs to another epic"),
    ("rodeCallQuality", "CallMe settings, belongs to another epic"),
    ("usbNumberPad", "CallMe settings, belongs to another epic"),
    ("sip*", "CallMe: accounts, licence and call state, credentials: belongs to another epic"),
    ("storageVolumeFormatted", "stays at zero: the state text is the reliable source"),
    ("storageVolumeInserted", "stays at zero: the state text is the reliable source"),
    ("storageVolumeMounted", "stays at zero: the state text is the reliable source"),
    ("storageVolumeTransfer", "no effect seen"),
    ("assignableMeterSource", "unknown, to be checked on a console"),
    ("badPadDetected", "not modelled"),
    ("downloadCancelRequested", "firmware update is done with the official updater, not offered"),
    ("downloadInitiateRequested", "firmware update is done with the official updater, not offered"),
    ("updateCheckRequested", "firmware update is done with the official updater, not offered"),
    ("updateInitiateRequested", "firmware update is done with the official updater, not offered"),
    ("updateRebootRequested", "firmware update is done with the official updater, not offered"),
    ("updateViaUSB", "firmware update, not offered"),
    ("powerOffRequest", "switches the console off, not offered"),
    ("engineMode", "unknown"),
    ("unifyMode", "unknown"),
    ("systemMixSelected", "unknown"),
    ("systemBetaMode", "unknown"),
    ("systemMainMode", "unknown"),
    ("shareAnom", "probably usage statistics, unknown"),
    ("shareResource", "probably usage statistics, unknown"),
    ("usbHost*", "USB host mode on USB 2, unknown"),
    ("allLEDSWhite", "factory test, never written"),
    ("toneGeneration", "factory test, never written"),
];

fn ignored(name: &str) -> Option<&'static str> {
    IGNORED.iter().find_map(|(pattern, reason)| {
        let hit = match pattern.strip_suffix('*') {
            Some(prefix) => name.starts_with(prefix),
            None => *pattern == name,
        };
        hit.then_some(*reason)
    })
}

fn fixture_properties() -> BTreeSet<String> {
    fn walk(node: &Json, out: &mut BTreeSet<String>) {
        for entry in node.get("p").and_then(Json::as_array).into_iter().flatten() {
            if let Some(name) = entry.get(0).and_then(Json::as_str) {
                out.insert(name.to_string());
            }
        }
        for child in node.get("c").and_then(Json::as_array).into_iter().flatten() {
            walk(child, out);
        }
    }
    let json: Json = serde_json::from_str(FIXTURE).expect("fixture is valid JSON");
    let mut out = BTreeSet::new();
    walk(&json, &mut out);
    out
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// Quoted identifiers of the code outside the unit tests of every source file.
fn code_literals(dirs: &[PathBuf]) -> BTreeSet<String> {
    let mut files = Vec::new();
    for dir in dirs {
        rust_files(dir, &mut files);
    }
    let mut out = BTreeSet::new();
    for file in files {
        let Ok(text) = fs::read_to_string(&file) else { continue };
        let code = text.split("#[cfg(test)]").next().unwrap_or_default();
        for (i, part) in code.split('"').enumerate() {
            if i % 2 == 1 && !part.is_empty() && part.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                out.insert(part.to_string());
            }
        }
    }
    out
}

fn sources() -> Vec<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    vec![root.join("src"), root.join("../../app/src")]
}

#[test]
fn every_property_of_the_fixture_is_read_or_deliberately_ignored() {
    let literals = code_literals(&sources());
    let gaps: Vec<String> = fixture_properties()
        .into_iter()
        .filter(|name| !literals.contains(name) && ignored(name).is_none())
        .collect();
    assert!(
        gaps.is_empty(),
        "properties the code neither reads nor lists as ignored (add them to the model or to IGNORED): {gaps:?}"
    );
}

#[test]
fn the_ignore_list_has_no_stale_entry() {
    let names = fixture_properties();
    for (pattern, _) in IGNORED {
        let hit = names.iter().any(|n| match pattern.strip_suffix('*') {
            Some(prefix) => n.starts_with(prefix),
            None => n == pattern,
        });
        assert!(hit, "{pattern} matches no property of the fixture");
    }
}

#[test]
fn properties_named_in_the_protocol_notes_but_not_in_the_code_are_listed() {
    let notes =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/protocol/values.md"))
            .expect("protocol notes");
    let literals = code_literals(&sources());
    let mut missing = BTreeSet::new();
    for (i, part) in notes.split('`').enumerate() {
        let looks_like_a_property = part.len() > 4
            && part.chars().next().is_some_and(|c| c.is_ascii_lowercase())
            && part.chars().all(|c| c.is_ascii_alphanumeric())
            && part.chars().any(|c| c.is_ascii_uppercase());
        if i % 2 == 1 && looks_like_a_property && !literals.contains(part) && ignored(part).is_none() {
            missing.insert(part.to_string());
        }
    }
    eprintln!("{} documented names are not in the code: {missing:?}", missing.len());
}
