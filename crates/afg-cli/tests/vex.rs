//! Every advisory a scanner is told to ignore must be `not_affected` in
//! `openvex.json`, and no `not_affected` statement may outlive its ignore.

use std::collections::BTreeSet;
use std::path::Path;

fn read(relative: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    std::fs::read_to_string(root.join(relative)).expect(relative)
}

fn ignored() -> BTreeSet<String> {
    let config: toml::Table = toml::from_str(&read(
        "packages/n8n-nodes-agentforge-guard/osv-scanner.toml",
    ))
    .expect("TOML");
    config
        .get("IgnoredVulns")
        .map(|list| list.as_array().expect("list").as_slice())
        .unwrap_or_default()
        .iter()
        .map(|entry| entry["id"].as_str().expect("id").to_owned())
        .collect()
}

#[test]
fn vex_covers_exactly_the_ignored_advisories() {
    let vex: serde_json::Value = serde_json::from_str(&read("openvex.json")).expect("JSON");
    let mut seen = BTreeSet::new();
    let mut not_affected = BTreeSet::new();
    for statement in vex["statements"].as_array().expect("statements") {
        let id = statement["vulnerability"]["name"].as_str().expect("name");
        assert!(seen.insert(id.to_owned()), "duplicate {id}");
        match statement["status"].as_str().expect("status") {
            "fixed" => {}
            "not_affected" => {
                assert!(statement["justification"].is_string(), "{id}");
                assert!(statement["impact_statement"].is_string(), "{id}");
                not_affected.insert(id.to_owned());
            }
            other => panic!("{id}: unexpected status {other}"),
        }
    }
    assert_eq!(not_affected, ignored());
}
