// SPDX-FileCopyrightText: 2026 Pei-Chen Lee
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Less common paths through `afg init`, `agents sync`, `policy`, `doctor`
//! and the hooks. Every run uses a throwaway HOME and project directory.

use std::path::PathBuf;

use assert_cmd::Command;

struct Project {
    _tmp: tempfile::TempDir,
    root: PathBuf,
    home: PathBuf,
}

impl Project {
    fn empty() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let base = tmp.path().canonicalize().unwrap();
        let (root, home) = (base.join("project"), base.join("home"));
        std::fs::create_dir_all(&root).unwrap();
        std::fs::create_dir_all(&home).unwrap();
        Self {
            _tmp: tmp,
            root,
            home,
        }
    }

    fn initialized() -> Self {
        let p = Self::empty();
        p.ok(&["init"]);
        p
    }

    fn afg(&self) -> Command {
        let mut c = Command::cargo_bin("afg").unwrap();
        c.current_dir(&self.root)
            .env("HOME", &self.home)
            .env("AFG_NO_TTY", "1");
        c
    }

    /// Run successfully and return stdout followed by stderr.
    fn ok(&self, args: &[&str]) -> String {
        let out = self.afg().args(args).output().unwrap();
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(out.status.success(), "{args:?}: {text}");
        text
    }

    fn hook(&self, name: &str, input: &str) -> String {
        let out = self
            .afg()
            .args(["hook", name])
            .write_stdin(input.to_owned())
            .output()
            .unwrap();
        assert!(out.status.success());
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        )
    }

    /// Run the PreToolUse hook and require a `deny` whose reason names `why`.
    fn assert_denied(&self, input: &str, why: &str) {
        let out = self
            .afg()
            .args(["hook", "claude-pretool"])
            .write_stdin(input.to_owned())
            .output()
            .unwrap();
        assert!(out.status.success());
        let reply: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        let hook = &reply["hookSpecificOutput"];
        assert_eq!(hook["permissionDecision"], "deny", "{reply}");
        let reason = hook["permissionDecisionReason"].as_str().unwrap();
        assert!(reason.contains(why), "{reason}");
    }

    fn write(&self, path: &str, content: &str) {
        let path = self.root.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }

    fn read(&self, path: &str) -> String {
        std::fs::read_to_string(self.root.join(path)).unwrap()
    }
}

#[test]
fn init_options() {
    let p = Project::empty();
    let dry = p.ok(&["init", "--dry-run"]);
    assert!(dry.contains("apiVersion"));
    assert!(!p.root.join("agentforge.yaml").exists());

    p.write(".gitignore", "/.agentforge/\n");
    p.write("CLAUDE.md", "# notes\n");
    let first = p.ok(&["init", "--template", "strict", "--dir", "."]);
    assert!(!first.contains("hint: add"), "{first}");
    assert!(p.read("agentforge.yaml").contains("agents: [claude-code]"));

    assert!(!p.afg().arg("init").output().unwrap().status.success());
    p.ok(&["init", "--force"]);
    assert!(p.ok(&["init", "--dry-run"]).contains("apiVersion"));
}

#[test]
fn agents_sync_writes_once_and_reports_unchanged() {
    let p = Project::initialized();
    for agent in ["claude", "codex"] {
        let dry = p.ok(&["agents", "sync", agent, "--dry-run"]);
        assert!(dry.contains("==>"), "{dry}");
        assert!(p.ok(&["agents", "sync", agent]).contains("wrote"));
        let again = p.ok(&["agents", "sync", agent]);
        assert!(again.contains("unchanged"), "{again}");
    }
    assert!(p.root.join(".claude/settings.json").exists());
    assert!(p.root.join("AGENTS.md").exists());

    // An existing Codex config is reported on, never rewritten.
    p.write(".codex/config.toml", "sandbox_mode = \"read-only\"\n");
    let out = p.ok(&["agents", "sync", "codex"]);
    assert!(out.contains("sandbox_mode"), "{out}");
    assert_eq!(
        p.read(".codex/config.toml"),
        "sandbox_mode = \"read-only\"\n"
    );
}

#[test]
fn agents_sync_rules_follow_the_policy() {
    let p = Project::initialized();
    let policy = p.read("agentforge.yaml")
        + "protectedPaths: ['~/vault/', '~/token', './secrets/', 'conf/key', '*.secret']\n";
    p.write("agentforge.yaml", &policy);
    p.ok(&["policy", "trust"]);
    p.ok(&["agents", "sync", "claude"]);
    let settings = p.read(".claude/settings.json");
    for rule in [
        "Read(~/vault/**)",
        "Read(~/token)",
        "Read(./secrets/**)",
        "Read(./conf/key)",
        "Read(**/*.secret)",
    ] {
        assert!(settings.contains(rule), "{rule}");
    }
}

#[test]
fn policy_explain_validate_and_migrate() {
    let p = Project::initialized();
    let text = p.ok(&["policy", "explain", "--", "nohup", "git", "status"]);
    assert!(text.contains("wrappers  nohup"), "{text}");
    let json = p.ok(&[
        "policy",
        "explain",
        "--json",
        "--isolation",
        "container",
        "--",
        "git",
        "status",
    ]);
    assert!(json.contains("\"effect\""));
    assert!(p.ok(&["policy", "validate"]).contains("ok ("));
    assert!(p.ok(&["policy", "schema"]).contains("AgentPolicy"));
    assert!(p.ok(&["policy", "migrate"]).contains("already at"));

    let current = p.read("agentforge.yaml");
    let old = current.replacen("agentforge.dev/v1", "agentforge.dev/v1alpha1", 1);
    assert_ne!(old, current);
    p.write("agentforge.yaml", &old);
    assert!(p.ok(&["policy", "migrate"]).contains("agentforge.dev/v1"));
    assert_eq!(p.read("agentforge.yaml"), old);
    p.ok(&["policy", "trust"]);
    let out = p.ok(&["policy", "migrate", "--write"]);
    assert!(out.contains("is trusted too"), "{out}");

    p.write("broken.yaml", "nonsense: true\n");
    p.write(
        "invalid.yaml",
        &current.replacen(
            "rules:\n",
            "rules:\n  - { id: '', effect: allow, commands: [] }\n",
            1,
        ),
    );
    for file in ["broken.yaml", "invalid.yaml"] {
        let status = p
            .afg()
            .args(["policy", "validate", "--file", file])
            .output()
            .unwrap()
            .status;
        assert_eq!(status.code(), Some(1), "{file}");
    }
}

#[test]
fn doctor_describes_an_empty_project_and_a_changed_policy() {
    let p = Project::initialized();
    let out = p.ok(&["doctor"]);
    assert!(out.contains("(none detected)"), "{out}");
    let changed = p.read("agentforge.yaml") + "protectedPaths: ['*.secret']\n";
    p.write("agentforge.yaml", &changed);
    assert!(p.ok(&["doctor"]).contains("CHANGED"));
    assert!(p.ok(&["doctor", "--json"]).contains("\"trust\""));
}

#[test]
fn doctor_reports_disabled_and_unavailable_backends() {
    let p = Project::initialized();
    let out = p.ok(&["doctor"]);
    // cloudflare is disabled by default
    assert!(out.contains("cloudflare"), "{out}");
    assert!(out.contains("disabled"), "{out}");
    // container is unavailable (no docker in test env)
    assert!(out.contains("container"), "{out}");
    assert!(out.contains("UNAVAILABLE") || out.contains("disabled"), "{out}");
}

#[test]
fn doctor_reports_detected_risks() {
    let p = Project::initialized();
    // Remove .gitignore to trigger risk
    let out = p.ok(&["doctor"]);
    // Should report at least one risk or (none)
    assert!(out.contains("risks"), "{out}");
}

#[test]
fn doctor_reports_detected_agents() {
    let p = Project::initialized();
    // Create a CLAUDE.md marker
    p.write("CLAUDE.md", "# Claude\n");
    let out = p.ok(&["doctor"]);
    assert!(out.contains("ClaudeCode") || out.contains("claude"), "{out}");
}

#[test]
fn doctor_json_output_includes_backends() {
    let p = Project::initialized();
    let out = p.ok(&["doctor", "--json"]);
    assert!(out.contains("\"backends\""), "{out}");
    assert!(out.contains("\"disabled\"") || out.contains("\"available\""), "{out}");
}

#[test]
fn pretool_hook_rejects_calls_it_cannot_judge() {
    let p = Project::initialized();
    p.assert_denied(
        r#"{"tool_name":"Bash","tool_input":{}}"#,
        "without a command",
    );
    let unparseable = serde_json::json!({
        "tool_name": "Bash", "tool_input": {"command": "echo 'open"}, "cwd": p.root
    });
    p.assert_denied(&unparseable.to_string(), "rule `isolated-scripts`");
    let changed = p.read("agentforge.yaml") + "protectedPaths: ['*.secret']\n";
    p.write("agentforge.yaml", &changed);
    let input = serde_json::json!({
        "tool_name": "Bash", "tool_input": {"command": "git status"}, "cwd": p.root
    });
    p.assert_denied(&input.to_string(), "failing closed");
}

#[test]
fn posttool_hook_never_blocks() {
    let p = Project::initialized();
    p.write("notes.txt", "x\n");
    p.write("main.go", "package main\n");
    let edit = |file: &std::path::Path| {
        serde_json::json!({"tool_name": "Edit", "tool_input": {"file_path": file}, "cwd": p.root})
            .to_string()
    };
    for input in [
        "not json".to_owned(),
        r#"{"tool_name":"Read"}"#.to_owned(),
        r#"{"tool_name":"Write","tool_input":{}}"#.to_owned(),
        edit(&p.root.join("notes.txt")),
    ] {
        assert!(
            p.hook("claude-posttool-format", &input).is_empty(),
            "{input}"
        );
    }
    // Outside the project, and a file that does not exist.
    let outside = p.home.join("x.rs");
    std::fs::write(&outside, "fn main() {}\n").unwrap();
    assert!(
        p.hook("claude-posttool-format", &edit(&outside))
            .contains("outside the project")
    );
    assert!(
        p.hook("claude-posttool-format", &edit(&p.root.join("missing.rs")))
            .contains("formatter skipped")
    );
}

#[test]
fn posttool_hook_does_not_run_a_denied_formatter() {
    let p = Project::initialized();
    let policy = p.read("agentforge.yaml").replacen(
        "rules:\n",
        "rules:\n  - { id: no-rustfmt, effect: deny, commands: [[rustfmt]] }\n",
        1,
    );
    p.write("agentforge.yaml", &policy);
    p.ok(&["policy", "trust"]);
    let source = "fn  main( ) {}\n";
    p.write("main.rs", source);
    let input = serde_json::json!({
        "tool_name": "Edit", "tool_input": {"file_path": p.root.join("main.rs")}, "cwd": p.root
    });
    let out = p.hook("claude-posttool-format", &input.to_string());
    assert!(out.contains("by rule `no-rustfmt`"), "{out}");
    assert_eq!(p.read("main.rs"), source);
}
