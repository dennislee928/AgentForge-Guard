// SPDX-FileCopyrightText: 2026 Pei-Chen Lee
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Every advisory a scanner is told to ignore must be accounted for in
//! `openvex.json`, and the VEX document must not outlive the ignore.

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
    config["IgnoredVulns"]
        .as_array()
        .expect("list")
        .iter()
        .map(|entry| entry["id"].as_str().expect("id").to_owned())
        .collect()
}

#[test]
fn vex_covers_exactly_the_ignored_advisories() {
    let vex: serde_json::Value = serde_json::from_str(&read("openvex.json")).expect("JSON");
    let mut stated = BTreeSet::new();
    for statement in vex["statements"].as_array().expect("statements") {
        let id = statement["vulnerability"]["name"].as_str().expect("name");
        assert!(stated.insert(id.to_owned()), "duplicate {id}");
        assert_eq!(statement["status"], "not_affected", "{id}");
        assert!(statement["justification"].is_string(), "{id}");
        assert!(statement["impact_statement"].is_string(), "{id}");
    }
    assert_eq!(stated, ignored());
}
