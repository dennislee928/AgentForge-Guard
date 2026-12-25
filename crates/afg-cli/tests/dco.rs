// SPDX-FileCopyrightText: 2026 Pei-Chen Lee
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Every non-merge commit in a pull request must carry the author's DCO
//! sign-off (`scripts/check-dco.sh`, run by `.github/workflows/dco.yml`).

use std::path::Path;
use std::process::Command;

const BOT: &str = "49699333+dependabot[bot]@users.noreply.github.com";

fn git(repo: &Path, args: &[&str]) {
    let status = Command::new("git")
        .current_dir(repo)
        .args(["-c", "commit.gpgsign=false"])
        .args(["-c", "core.hooksPath=/dev/null"])
        .args(args)
        .env("GIT_COMMITTER_NAME", "Test")
        .env("GIT_COMMITTER_EMAIL", "test@example.com")
        .status()
        .expect("git");
    assert!(status.success(), "git {args:?}");
}

/// Whether the checker accepts one commit by `author` with `message`.
fn accepts(author: &str, message: &str) -> bool {
    let dir = tempfile::tempdir().expect("tempdir");
    let repo = dir.path();
    git(repo, &["init", "--quiet"]);
    let author = format!("--author=Test <{author}>");
    let base = ["commit", "--quiet", "--allow-empty", "-m", "base", &author];
    git(repo, &base);
    git(repo, &["tag", "--no-sign", "base"]);
    let change = ["commit", "--quiet", "--allow-empty", "-m", message, &author];
    git(repo, &change);
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/check-dco.sh");
    Command::new("sh")
        .arg(script)
        .args(["base", "HEAD"])
        .current_dir(repo)
        .status()
        .expect("sh")
        .success()
}

#[test]
fn requires_the_authors_sign_off() {
    let signed = "change\n\nSigned-off-by: Test <dev@example.com>";
    assert!(accepts("dev@example.com", signed));
    assert!(!accepts("dev@example.com", "change"));
    assert!(!accepts("other@example.com", signed));
    let in_body = "change\n\nSigned-off-by: Test <dev@example.com>\n\nmore text";
    assert!(!accepts("dev@example.com", in_body));
    let mentioned = "change\n\nSigned-off-by: Other <other@example.com> (not <dev@example.com>)";
    assert!(!accepts("dev@example.com", mentioned));
}

#[test]
fn accepts_dependabot_sign_off_only_from_dependabot() {
    let bot = "change\n\nSigned-off-by: dependabot[bot] <support@github.com>";
    assert!(accepts(BOT, bot));
    assert!(!accepts("dev@example.com", bot));
}

#[test]
fn fails_when_the_range_cannot_be_read() {
    let dir = tempfile::tempdir().expect("tempdir");
    git(dir.path(), &["init", "--quiet"]);
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/check-dco.sh");
    let status = Command::new("sh")
        .arg(script)
        .args(["missing", "HEAD"])
        .current_dir(dir.path())
        .status()
        .expect("sh");
    assert!(!status.success());
}
