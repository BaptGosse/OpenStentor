#![no_main]

use libfuzzer_sys::fuzz_target;
use openstentor_protocol::{decode, encode};

fuzz_target!(|data: &[u8]| {
    if let Ok(change) = decode(data) {
        let bytes = encode(&change);
        let again = decode(&bytes).map(|c| encode(&c));
        assert_eq!(again.ok(), Some(bytes));
    }
});
