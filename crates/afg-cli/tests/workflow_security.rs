// SPDX-FileCopyrightText: 2026 Pei-Chen Lee
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! CI definitions must not splice caller-controlled values into shell scripts
//! (OSPS-BR-01.01). Pass them through `env:` and quote the variable instead.

use std::path::{Path, PathBuf};

use serde_norway::Value;

const UNTRUSTED: [&str; 4] = [
    "inputs",
    "github.event",
    "github.head_ref",
    "github.ref_name",
];

/// Every `run:` script in `yaml` that interpolates an untrusted value.
fn untrusted_scripts(yaml: &str) -> Vec<String> {
    let mut found = Vec::new();
    collect(
        &serde_norway::from_str(yaml).expect("valid YAML"),
        &mut found,
    );
    found
}

fn collect(node: &Value, found: &mut Vec<String>) {
    match node {
        Value::Mapping(map) => {
            for (key, value) in map {
                match value.as_str() {
                    Some(script) if key.as_str() == Some("run") => {
                        if interpolates_untrusted(script) {
                            found.push(script.to_owned());
                        }
                    }
                    _ => collect(value, found),
                }
            }
        }
        Value::Sequence(items) => items.iter().for_each(|item| collect(item, found)),
        _ => {}
    }
}

fn interpolates_untrusted(script: &str) -> bool {
    script.split("${{").skip(1).any(|rest| {
        let expression = rest.split("}}").next().unwrap_or(rest);
        // `github['event']` and `github.event` are the same reference.
        let expression = expression
            .to_ascii_lowercase()
            .replace("['", ".")
            .replace("']", "");
        // The whole `github` context carries the untrusted values with it.
        references(&expression, "github", false)
            || UNTRUSTED
                .iter()
                .any(|context| references(&expression, context, true))
    })
}

/// Whether `expression` names `context` itself or, if `members`, one of its members.
fn references(expression: &str, context: &str, members: bool) -> bool {
    let identifier = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-';
    expression.match_indices(context).any(|(at, _)| {
        let before = expression[..at].chars().next_back();
        let after = expression[at + context.len()..].chars().next();
        !before.is_some_and(|c| identifier(c) || c == '.')
            && !after.is_some_and(|c| identifier(c) || (!members && c == '.'))
    })
}

fn ci_definitions() -> Vec<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = vec![root.join("action.yml")];
    let workflows = std::fs::read_dir(root.join(".github/workflows")).expect("workflows");
    files.extend(
        workflows
            .map(|entry| entry.expect("workflow entry").path())
            .filter(|path| path.extension().is_some_and(|e| e == "yml" || e == "yaml")),
    );
    files
}

#[test]
fn detects_untrusted_values_in_run_scripts() {
    let flagged = [
        "- run: echo ${{ inputs.a }}",
        "- run: |\n    true\n\n    echo \"${{ github.event.issue.title }}\"",
        "- run: echo\n    ${{ inputs.a }}",
        "- run: \"echo\n    ${{ inputs.a }}\"",
        "- \"run\": echo ${{ inputs.a }}",
        "- {run: 'echo ${{ inputs.a }}'}",
        "- run: echo ${{ inputs['a'] }}",
        "- run: echo ${{ github['event'].issue.title }}",
        "- run: echo ${{ toJSON(Inputs) }}",
        "- run: git checkout ${{ github.head_ref }}",
        "- run: echo ${{ github.ref_name }}",
    ];
    for yaml in flagged {
        assert_eq!(untrusted_scripts(yaml).len(), 1, "{yaml}");
    }

    let accepted = [
        "- run: echo \"${A}\"\n  env:\n    A: ${{ inputs.a }}",
        "- run: echo ${{ github.event_name }} ${{ matrix.target }} ${{ steps.a.outputs.inputs }}",
        "- uses: a/b@v1\n  with:\n    a: ${{ inputs.a }}",
    ];
    for yaml in accepted {
        assert!(untrusted_scripts(yaml).is_empty(), "{yaml}");
    }
}

#[test]
fn ci_scripts_do_not_interpolate_untrusted_values() {
    for file in ci_definitions() {
        let yaml = std::fs::read_to_string(&file).expect("readable CI definition");
        let scripts = untrusted_scripts(&yaml);
        assert!(scripts.is_empty(), "{}: {scripts:?}", file.display());
    }
}

/// Every `uses:` in `node` that is not a local path or pinned to a commit.
fn unpinned(node: &Value, found: &mut Vec<String>) {
    match node {
        Value::Mapping(map) => {
            for (key, value) in map {
                match value.as_str() {
                    Some(action) if key.as_str() == Some("uses") => {
                        let pinned = action.starts_with("./")
                            || action.rsplit_once('@').is_some_and(|(_, commit)| {
                                commit.len() == 40 && commit.chars().all(|c| c.is_ascii_hexdigit())
                            });
                        if !pinned {
                            found.push(action.to_owned());
                        }
                    }
                    _ => unpinned(value, found),
                }
            }
        }
        Value::Sequence(items) => items.iter().for_each(|item| unpinned(item, found)),
        _ => {}
    }
}

#[test]
fn actions_are_pinned_to_commits() {
    for file in ci_definitions() {
        let yaml = std::fs::read_to_string(&file).expect("readable CI definition");
        let mut found = Vec::new();
        unpinned(
            &serde_norway::from_str(&yaml).expect("valid YAML"),
            &mut found,
        );
        assert!(found.is_empty(), "{}: {found:?}", file.display());
    }
}
