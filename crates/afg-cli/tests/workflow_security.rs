//! CI definitions must not splice caller-controlled values into shell scripts
//! (OSPS-BR-01.01). Pass them through `env:` and quote the variable instead.

use std::path::{Path, PathBuf};

const UNTRUSTED: [&str; 3] = ["inputs.", "github.event.", "github.head_ref"];

/// Lines of `yaml` that belong to a `run:` script and interpolate an untrusted value.
fn untrusted_interpolations(yaml: &str) -> Vec<usize> {
    let mut found = Vec::new();
    // Column of the `run` key while inside its block scalar.
    let mut block: Option<usize> = None;
    for (index, line) in yaml.lines().enumerate() {
        let indent = line.len() - line.trim_start().len();
        let key = line.trim_start().trim_start_matches("- ");
        let column = line.len() - key.len();
        let script = match block {
            Some(run) if line.trim().is_empty() || indent > run => Some(line),
            _ => {
                block = None;
                match key.strip_prefix("run:").map(str::trim) {
                    Some(value) if value.starts_with(['|', '>']) => {
                        block = Some(column);
                        None
                    }
                    value => value,
                }
            }
        };
        if script.is_some_and(interpolates_untrusted) {
            found.push(index + 1);
        }
    }
    found
}

fn interpolates_untrusted(script: &str) -> bool {
    script.split("${{").skip(1).any(|rest| {
        let expression = rest.split("}}").next().unwrap_or(rest);
        UNTRUSTED.iter().any(|name| expression.contains(name))
    })
}

fn ci_definitions() -> Vec<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = vec![root.join("action.yml")];
    let workflows = std::fs::read_dir(root.join(".github/workflows")).expect("workflows");
    files.extend(workflows.map(|entry| entry.expect("workflow entry").path()));
    files
}

#[test]
fn detects_untrusted_values_in_run_scripts() {
    let yaml = "steps:\n  - run: echo ${{ inputs.a }}\n  - run: |\n      true\n\n      echo \"${{ github.event.issue.title }}\"\n    env:\n      B: ${{ inputs.b }}\n";
    assert_eq!(untrusted_interpolations(yaml), vec![2, 6]);
}

#[test]
fn ci_scripts_do_not_interpolate_untrusted_values() {
    for file in ci_definitions() {
        let yaml = std::fs::read_to_string(&file).expect("readable CI definition");
        let lines = untrusted_interpolations(&yaml);
        assert!(lines.is_empty(), "{}: lines {lines:?}", file.display());
    }
}
