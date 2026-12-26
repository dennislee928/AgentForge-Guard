// SPDX-FileCopyrightText: 2026 Pei-Chen Lee
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! `afg doctor` output: backend states, trust, risks and agents. Every run
//! uses a throwaway HOME and project directory, and an empty PATH so that the
//! result does not depend on whether this machine has Docker.

use std::path::PathBuf;

use assert_cmd::Command;
use serde_json::Value;

struct Project {
    _tmp: tempfile::TempDir,
    root: PathBuf,
    home: PathBuf,
    empty_path: PathBuf,
}

impl Project {
    fn initialized() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let base = tmp.path().canonicalize().unwrap();
        let (root, home, empty_path) = (base.join("project"), base.join("home"), base.join("bin"));
        for dir in [&root, &home, &empty_path] {
            std::fs::create_dir_all(dir).unwrap();
        }
        let p = Self {
            _tmp: tmp,
            root,
            home,
            empty_path,
        };
        p.ok(&["init"]);
        p
    }

    fn ok(&self, args: &[&str]) -> String {
        let out = Command::cargo_bin("afg")
            .unwrap()
            .current_dir(&self.root)
            .env("HOME", &self.home)
            .env("PATH", &self.empty_path)
            .env("AFG_NO_TTY", "1")
            .args(args)
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
        assert!(
            out.status.success(),
            "{args:?}: {stdout}{}",
            String::from_utf8_lossy(&out.stderr)
        );
        stdout
    }

    fn json(&self) -> Value {
        serde_json::from_str(&self.ok(&["doctor", "--json"])).unwrap()
    }

    fn write(&self, path: &str, content: &str) {
        let path = self.root.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }

    fn edit_policy(&self, from: &str, to: &str) {
        let path = self.root.join("agentforge.yaml");
        let policy = std::fs::read_to_string(&path).unwrap();
        assert!(policy.contains(from), "{from:?} is not in the policy");
        std::fs::write(path, policy.replacen(from, to, 1)).unwrap();
    }
}

fn backend<'a>(report: &'a Value, name: &str) -> &'a Value {
    report["backends"]
        .as_array()
        .unwrap()
        .iter()
        .find(|b| b["backend"] == name)
        .unwrap()
}

/// The line of the human report that describes a backend.
fn backend_line(text: &str, name: &str) -> String {
    text.lines()
        .find(|l| l.trim_start().starts_with(name))
        .unwrap()
        .to_owned()
}

#[test]
fn unreachable_container_backend_is_reported_as_unavailable() {
    let p = Project::initialized();
    let report = p.json();
    let container = backend(&report, "container");
    assert_eq!(container["enabled"], true);
    assert_eq!(container["available"], false);
    assert_ne!(container["detail"], "disabled in policy");
    assert!(backend_line(&p.ok(&["doctor"]), "container").contains("UNAVAILABLE"));
}

#[test]
fn disabled_backends_are_reported_as_disabled() {
    let p = Project::initialized();
    p.edit_policy(
        "container:\n      enabled: true",
        "container:\n      enabled: false",
    );
    // A policy may not keep rules that point at a disabled backend.
    let path = p.root.join("agentforge.yaml");
    let policy = std::fs::read_to_string(&path).unwrap();
    let policy = policy
        .replace("effect: route", "effect: allow")
        .replace("backend: container", "backend: local");
    std::fs::write(path, policy).unwrap();

    let report = p.json();
    for name in ["container", "cloudflare"] {
        let b = backend(&report, name);
        assert_eq!(b["enabled"], false, "{name}");
        assert_eq!(b["available"], false, "{name}");
        assert_eq!(b["detail"], "disabled in policy", "{name}");
    }
    let text = p.ok(&["doctor"]);
    for name in ["container", "cloudflare"] {
        assert!(backend_line(&text, name).contains("disabled"), "{text}");
    }
}

#[test]
fn unpinned_policy_is_reported() {
    let mut p = Project::initialized();
    // A HOME that has never trusted this project's policy.
    p.home = p.empty_path.clone();
    assert!(
        p.json()["policy"]["trust"]
            .as_str()
            .unwrap()
            .starts_with("not pinned")
    );
}

#[test]
fn detected_risks_are_listed_with_their_level() {
    let p = Project::initialized();
    p.write(".gitignore", "target\n");
    p.write(".env", "TOKEN=FAKEFAKEFAKE\n");
    p.write(".env.example", "TOKEN=\n");

    let report = p.json();
    let risks = report["risks"].as_array().unwrap();
    let risk = |path: &str| risks.iter().find(|r| r["path"] == path).unwrap();
    assert_eq!(risk(".env")["kind"], "secret-file");
    assert_eq!(risk(".env")["level"], "high");
    assert_eq!(risk(".env.example")["kind"], "secret-template");
    assert_eq!(risk(".env.example")["level"], "info");

    let text = p.ok(&["doctor"]);
    assert!(
        text.contains("HIGH  `.env` looks like a credential file"),
        "{text}"
    );
    assert!(text.contains("INFO  `.env.example`"), "{text}");
    assert!(
        text.contains(".gitignore does not exclude .env files"),
        "{text}"
    );
}

#[test]
fn project_without_risks_says_none() {
    let p = Project::initialized();
    p.write(".gitignore", ".env\n");
    assert_eq!(p.json()["risks"].as_array().unwrap().len(), 0);
    let text = p.ok(&["doctor"]);
    assert!(text.contains("risks\n  (none)"), "{text}");
}

#[test]
fn detected_agents_are_listed_with_their_markers() {
    let p = Project::initialized();
    p.write("CLAUDE.md", "");
    p.write("AGENTS.md", "");

    let report = p.json();
    let agents = report["agents"].as_array().unwrap();
    let names: Vec<&str> = agents
        .iter()
        .map(|a| a["agent"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["claude-code", "codex"]);

    let text = p.ok(&["doctor"]);
    assert!(text.contains("ClaudeCode: CLAUDE.md"), "{text}");
    assert!(text.contains("Codex: AGENTS.md"), "{text}");
}
