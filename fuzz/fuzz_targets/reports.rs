#![no_main]

use libfuzzer_sys::fuzz_target;
use openstentor_protocol::decode;
use openstentor_protocol::usb::{Reassembler, name_reply};

fuzz_target!(|data: &[u8]| {
    let mut reassembler = Reassembler::default();
    for report in data.chunks(64) {
        let _ = name_reply(report);
        if let Some(message) = reassembler.push(report) {
            let _ = decode(&message);
        }
    }
    let mut reassembler = Reassembler::default();
    for report in data.chunks(openstentor_protocol::usb::REPORT_SIZE) {
        if let Some(message) = reassembler.push(report) {
            let _ = decode(&message);
        }
    }
});
