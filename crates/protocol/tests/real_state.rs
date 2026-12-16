use openstentor_protocol::{Change, decode, encode};

#[test]
fn real_full_sync_decodes_and_re_encodes_identically() {
    let Some(path) = std::env::var_os("OPENSTENTOR_REAL_STATE") else { return };
    let message = std::fs::read(path).expect("read state file");
    let change = decode(&message).expect("decode");
    let Change::FullSync(tree) = &change else { panic!("not a full sync") };
    assert_eq!(tree.name, "Rodecaster");
    assert_eq!(encode(&change), message);
}
