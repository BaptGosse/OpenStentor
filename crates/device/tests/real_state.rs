use openstentor_device::{ExportOptions, Show, is_sensitive};
use openstentor_protocol::{Change, Node, Value, decode};

fn secrets(node: &Node, out: &mut Vec<String>) {
    for (k, v) in &node.props {
        if let Value::String(s) = v
            && is_sensitive(k)
            && s.len() >= 4
        {
            out.push(s.clone());
        }
    }
    for c in &node.children {
        secrets(c, out);
    }
}

#[test]
fn real_console_export_leaks_no_secret() {
    let Some(path) = std::env::var_os("OPENSTENTOR_REAL_STATE") else { return };
    let message = std::fs::read(path).expect("read state file");
    let Ok(Change::FullSync(tree)) = decode(&message) else { panic!("not a full sync") };

    let mut originals = Vec::new();
    secrets(&tree, &mut originals);
    assert!(!originals.is_empty());

    let show = Show::from_tree(&tree, "RØDECaster Pro II", Some("1.7.7"), ExportOptions::default());
    let mut left = Vec::new();
    secrets(&show.tree, &mut left);
    assert!(left.is_empty(), "{} sensitive values left", left.len());

    let mut leaks = Vec::new();
    holders(&show.tree, &originals, &mut leaks);
    assert!(leaks.is_empty(), "secret values still present in: {}", leaks.join(", "));
}

fn holders(node: &Node, secrets: &[String], out: &mut Vec<String>) {
    for (k, v) in &node.props {
        let mut bytes = Vec::new();
        v.write(&mut bytes);
        let hit = secrets.iter().any(|s| bytes.windows(s.len()).any(|w| w == s.as_bytes()));
        let entry = format!("{}.{k}", node.name);
        if hit && !out.contains(&entry) {
            out.push(entry);
        }
    }
    for c in &node.children {
        holders(c, secrets, out);
    }
}
