// SPDX-FileCopyrightText: 2026 Pei-Chen Lee
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Semantic validation of a parsed [`Policy`].
//!
//! The parser catches unknown fields and invalid values. This module catches
//! policies that are well-formed but unsafe or contradictory.

use std::collections::HashSet;

use crate::policy::{BackendKind, Effect, Fallback, Network, Policy};

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Issue {
    pub severity: Severity,
    /// A dotted path into the document, for example `rules[2].backend`.
    pub path: String,
    pub message: String,
}

impl std::fmt::Display for Issue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let sev = match self.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
        };
        write!(f, "{sev}: {}: {}", self.path, self.message)
    }
}

/// Backends that this build can execute.
pub const IMPLEMENTED_BACKENDS: &[BackendKind] = &[
    BackendKind::Local,
    BackendKind::Container,
    BackendKind::Cloudflare,
];

/// Return every issue found. The policy is usable only if there are no
/// `Error` issues; see [`has_errors`].
pub fn validate(policy: &Policy) -> Vec<Issue> {
    let mut v = Validator::default();
    v.run(policy);
    v.issues
}

/// The host and optional port of a URL after `scheme`. `None` if either is
/// malformed or the URL could name a different host than it appears to, as in
/// `http://127.0.0.1:80@host/`.
fn host_and_port<'a>(url: &'a str, scheme: &str) -> Option<(&'a str, Option<u16>)> {
    let authority = url.strip_prefix(scheme)?.split(['/', '?', '#']).next()?;
    let suspicious = |c: char| matches!(c, '@' | '\\') || c.is_whitespace() || c.is_control();
    if authority.contains(suspicious) {
        return None;
    }
    // An IPv6 address is in brackets, because it contains colons itself.
    let host_len = if authority.starts_with('[') {
        authority.find(']')? + 1
    } else {
        authority.find(':').unwrap_or(authority.len())
    };
    let (host, rest) = authority.split_at(host_len);
    if matches!(host, "" | "[]") {
        return None;
    }
    if rest.is_empty() {
        return Some((host, None));
    }
    let port = rest.strip_prefix(':')?;
    if !port.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some((host, Some(port.parse().ok()?)))
}

fn is_loopback_http(u: &str) -> bool {
    matches!(
        host_and_port(u, "http://"),
        Some(("127.0.0.1" | "localhost" | "[::1]", Some(_)))
    )
}

/// Whether a remote backend may use this endpoint: https, or plain http to a
/// loopback test server.
pub fn is_allowed_endpoint(url: &str) -> bool {
    host_and_port(url, "https://").is_some() || is_loopback_http(url)
}

pub fn has_errors(issues: &[Issue]) -> bool {
    issues.iter().any(|i| i.severity == Severity::Error)
}

#[derive(Default)]
struct Validator {
    issues: Vec<Issue>,
}

impl Validator {
    fn err(&mut self, path: impl Into<String>, msg: impl Into<String>) {
        self.issues.push(Issue {
            severity: Severity::Error,
            path: path.into(),
            message: msg.into(),
        });
    }

    fn warn(&mut self, path: impl Into<String>, msg: impl Into<String>) {
        self.issues.push(Issue {
            severity: Severity::Warning,
            path: path.into(),
            message: msg.into(),
        });
    }

    fn check_backend(&mut self, policy: &Policy, path: &str, kind: BackendKind) {
        if !IMPLEMENTED_BACKENDS.contains(&kind) {
            self.err(
                path,
                format!("backend `{kind}` is not implemented in this version"),
            );
        } else if !policy.execution.backends.is_enabled(kind) {
            self.err(
                path,
                format!("backend `{kind}` is referenced but not enabled"),
            );
        }
    }

    fn run(&mut self, p: &Policy) {
        if p.api_version == crate::policy::ApiVersion::V1Alpha1 {
            self.warn(
                "apiVersion",
                "agentforge.dev/v1alpha1 is deprecated; run `afg policy migrate`",
            );
        }
        if p.project.name.trim().is_empty() {
            self.err("project.name", "must not be empty");
        }

        let b = &p.execution.backends;
        if !b.local.enabled && !b.container.enabled {
            self.err("execution.backends", "at least one backend must be enabled");
        }
        let cf = &b.cloudflare;
        if cf.enabled {
            match cf.endpoint.as_deref() {
                None => self.err("execution.backends.cloudflare.endpoint", "required when the backend is enabled"),
                Some(u) if !is_allowed_endpoint(u) => self.err(
                    "execution.backends.cloudflare.endpoint",
                    "must be an https:// URL without credentials (plain http is allowed only for loopback test servers)",
                ),
                Some(_) => {}
            }
            if cf.timeout_seconds == 0 || cf.timeout_seconds > 3600 {
                self.err(
                    "execution.backends.cloudflare.timeoutSeconds",
                    "must be in 1..=3600",
                );
            }
            if cf.max_upload_mb == 0 {
                self.err(
                    "execution.backends.cloudflare.maxUploadMb",
                    "must be greater than 0",
                );
            }
            if cf.network == Network::Bridge {
                self.warn(
                    "execution.backends.cloudflare.network",
                    "`bridge` gives sandboxed code internet access",
                );
            }
        }
        self.check_backend(p, "execution.default", p.execution.default);
        if let Fallback::Route(kind) = p.execution.fallback {
            self.check_backend(p, "execution.fallback.route", kind);
        }

        let c = &b.container;
        if c.enabled {
            if c.memory_mb == 0 {
                self.err(
                    "execution.backends.container.memoryMB",
                    "must be greater than 0",
                );
            }
            if !(c.cpus.is_finite() && c.cpus > 0.0) {
                self.err(
                    "execution.backends.container.cpus",
                    "must be greater than 0",
                );
            }
            if c.pids_limit == 0 {
                self.err(
                    "execution.backends.container.pidsLimit",
                    "must be greater than 0",
                );
            }
            if c.timeout_seconds == 0 {
                self.err(
                    "execution.backends.container.timeoutSeconds",
                    "must be greater than 0",
                );
            }
            if c.image.trim().is_empty() {
                self.err("execution.backends.container.image", "must not be empty");
            }
            if c.network == Network::Bridge {
                self.warn(
                    "execution.backends.container.network",
                    "`bridge` gives sandboxed code network access",
                );
            }
            if !c.read_only_rootfs {
                self.warn(
                    "execution.backends.container.readOnlyRootfs",
                    "a writable root filesystem weakens isolation",
                );
            }
        }
        if b.local.enabled && b.local.timeout_seconds == 0 {
            self.err(
                "execution.backends.local.timeoutSeconds",
                "must be greater than 0",
            );
        }

        let mut ids = HashSet::new();
        for (i, rule) in p.rules.iter().enumerate() {
            let at = format!("rules[{i}]");
            if rule.id.trim().is_empty() {
                self.err(format!("{at}.id"), "must not be empty");
            } else if !ids.insert(rule.id.as_str()) {
                self.err(
                    format!("{at}.id"),
                    format!("duplicate rule id `{}`", rule.id),
                );
            }
            if rule.commands.is_empty() {
                self.err(format!("{at}.commands"), "must list at least one command");
            }
            for (j, cmd) in rule.commands.iter().enumerate() {
                match cmd.first() {
                    None => self.err(format!("{at}.commands[{j}]"), "must not be empty"),
                    Some(exe) if exe.trim().is_empty() || exe == "*" => self.err(
                        format!("{at}.commands[{j}][0]"),
                        "the executable must be a concrete name",
                    ),
                    Some(exe) => {
                        if rule.effect == Effect::Allow
                            && crate::normalize::is_opaque_name(&crate::normalize::exe_name(exe))
                        {
                            self.warn(
                                format!("{at}.commands[{j}][0]"),
                                format!(
                                    "`{exe}` is always opaque, so `allow` never applies to it; \
                                     use `route` to a container instead"
                                ),
                            );
                        }
                    }
                }
            }
            match rule.effect {
                Effect::Route => match rule.backend {
                    None => self.err(format!("{at}.backend"), "`route` rules must name a backend"),
                    Some(BackendKind::Local) => self.err(
                        format!("{at}.backend"),
                        "`route` must target an isolated backend; use `allow` for local",
                    ),
                    Some(k) => self.check_backend(p, &format!("{at}.backend"), k),
                },
                Effect::Deny => {
                    if rule.backend.is_some() {
                        self.warn(format!("{at}.backend"), "ignored on `deny` rules");
                    }
                }
                Effect::Allow | Effect::RequireApproval => {
                    if let Some(k) = rule.backend {
                        self.check_backend(p, &format!("{at}.backend"), k);
                    }
                }
            }
            if matches!(rule.effect, Effect::Deny | Effect::RequireApproval)
                && (!rule.deny_args.is_empty() || rule.allow_flags.is_some())
            {
                self.err(
                    at.clone(),
                    "`denyArgs`/`allowFlags` narrow a rule and would weaken a deny or approval rule; \
                     they are only allowed on `allow` and `route` rules",
                );
            }
        }

        if !p.audit.redact_secrets {
            self.warn("audit.redactSecrets", "audit records may contain secrets");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(extra: &str) -> Policy {
        let src = format!(
            "apiVersion: agentforge.dev/v1alpha1\nkind: AgentPolicy\nproject: {{ name: x }}\n{extra}"
        );
        Policy::from_yaml(&src).unwrap()
    }

    fn errors(p: &Policy) -> Vec<String> {
        validate(p)
            .into_iter()
            .filter(|i| i.severity == Severity::Error)
            .map(|i| format!("{}: {}", i.path, i.message))
            .collect()
    }

    #[test]
    fn minimal_policy_is_valid() {
        assert!(errors(&parse("")).is_empty());
    }

    #[test]
    fn duplicate_ids() {
        let p = parse(
            "rules:\n  - { id: a, effect: allow, commands: [[ls]] }\n  - { id: a, effect: deny, commands: [[rm]] }\n",
        );
        assert!(
            errors(&p)
                .iter()
                .any(|e| e.contains("duplicate rule id `a`"))
        );
    }

    #[test]
    fn route_without_backend_or_to_local() {
        let p = parse("rules:\n  - { id: a, effect: route, commands: [[sh]] }\n");
        assert!(errors(&p).iter().any(|e| e.contains("must name a backend")));
        let p = parse("rules:\n  - { id: a, effect: route, backend: local, commands: [[sh]] }\n");
        assert!(errors(&p).iter().any(|e| e.contains("isolated backend")));
    }

    #[test]
    fn disabled_backend_referenced() {
        let p =
            parse("rules:\n  - { id: a, effect: route, backend: container, commands: [[sh]] }\n");
        assert!(errors(&p).iter().any(|e| e.contains("not enabled")));
        let p = parse("execution: { fallback: { route: container } }\n");
        assert!(
            errors(&p)
                .iter()
                .any(|e| e.starts_with("execution.fallback.route"))
        );
    }

    #[test]
    fn cloudflare_requires_https_endpoint() {
        let p = parse("execution: { backends: { cloudflare: { enabled: true } } }\n");
        assert!(errors(&p).iter().any(|e| e.contains("endpoint: required")));
        let p = parse(
            "execution: { backends: { cloudflare: { enabled: true, endpoint: 'http://example.com' } } }\n",
        );
        assert!(errors(&p).iter().any(|e| e.contains("https")));
        let p = parse(
            "execution: { backends: { cloudflare: { enabled: true, endpoint: 'https://x.workers.dev' } } }\n",
        );
        assert!(errors(&p).is_empty());
        let p = parse(
            "execution: { backends: { cloudflare: { enabled: true, endpoint: 'http://127.0.0.1:8787' } } }\n",
        );
        assert!(errors(&p).is_empty());
    }

    #[test]
    fn cloudflare_endpoint_cannot_disguise_its_host() {
        for url in DISGUISED_ENDPOINTS {
            let p = parse(&format!(
                "execution: {{ backends: {{ cloudflare: {{ enabled: true, endpoint: '{url}' }} }} }}\n"
            ));
            assert!(
                errors(&p).iter().any(|e| e.contains("endpoint")),
                "{url} was accepted"
            );
        }
    }

    const DISGUISED_ENDPOINTS: &[&str] = &[
        "http://127.0.0.1:80@remote.example/",
        "http://localhost:x@remote.example",
        "http://[::1]:1@remote.example:80/path",
        "http://127.0.0.1:80\\@remote.example/",
        "http://localhost:",
        "http://localhost:80x",
        "https://user:FAKE@remote.example/",
        "https://",
        "https:///path",
        "https://:443",
        "https://remote.example:",
        "https://remote.example:x",
        "https://remote.example:99999",
        "https://remote.example:+443",
        "https://[::1",
        "https://[]:443",
        "https://[::1]x",
        "https://::1",
    ];

    #[test]
    fn ordinary_https_endpoints_are_accepted() {
        for url in [
            "https://x.workers.dev",
            "https://x.workers.dev:8443/path?q=a:b@c",
            "https://[::1]",
            "https://[::1]:8443/",
        ] {
            assert!(is_allowed_endpoint(url), "{url}");
        }
    }

    #[test]
    fn constraints_on_deny_rules_rejected() {
        let p = parse(
            "rules:\n  - { id: a, effect: deny, commands: [[terraform, destroy]], denyArgs: [-target] }\n",
        );
        assert!(errors(&p).iter().any(|e| e.contains("weaken")));
    }

    #[test]
    fn empty_and_wildcard_executables_rejected() {
        let p = parse(
            "rules:\n  - { id: a, effect: allow, commands: [[]] }\n  - { id: b, effect: allow, commands: [['*']] }\n",
        );
        let e = errors(&p);
        assert!(e.iter().any(|e| e.starts_with("rules[0].commands[0]")));
        assert!(e.iter().any(|e| e.starts_with("rules[1].commands[0][0]")));
    }

    #[test]
    fn bad_container_limits() {
        let p = parse(
            "execution: { backends: { container: { enabled: true, memoryMB: 0, cpus: 0, network: bridge } } }\n",
        );
        let all = validate(&p);
        assert!(
            all.iter()
                .any(|i| i.path.ends_with("memoryMB") && i.severity == Severity::Error)
        );
        assert!(
            all.iter()
                .any(|i| i.path.ends_with("cpus") && i.severity == Severity::Error)
        );
        assert!(
            all.iter()
                .any(|i| i.path.ends_with("network") && i.severity == Severity::Warning)
        );
    }

    #[test]
    fn allow_on_opaque_executable_warns() {
        let p = parse("rules:\n  - { id: a, effect: allow, commands: [[bash]] }\n");
        let all = validate(&p);
        assert!(
            all.iter()
                .any(|i| i.severity == Severity::Warning && i.message.contains("always opaque"))
        );
        assert!(!has_errors(&all));
    }

    #[test]
    fn no_backend_enabled() {
        let p =
            parse("execution: { default: container, backends: { local: { enabled: false } } }\n");
        assert!(
            errors(&p)
                .iter()
                .any(|e| e.contains("at least one backend"))
        );
    }

    /// Every `path` that has an issue of `severity` after `change`.
    fn paths_of(severity: Severity, change: impl FnOnce(&mut Policy)) -> Vec<String> {
        let mut p = parse("");
        change(&mut p);
        validate(&p)
            .into_iter()
            .filter(|i| i.severity == severity)
            .map(|i| i.path)
            .collect()
    }

    #[test]
    fn enabled_cloudflare_backend_is_checked_field_by_field() {
        let errors = paths_of(Severity::Error, |p| {
            let cf = &mut p.execution.backends.cloudflare;
            cf.enabled = true;
            cf.timeout_seconds = 0;
            cf.max_upload_mb = 0;
        });
        for field in ["endpoint", "timeoutSeconds", "maxUploadMb"] {
            let path = format!("execution.backends.cloudflare.{field}");
            assert!(errors.contains(&path), "{path} in {errors:?}");
        }
        let errors = paths_of(Severity::Error, |p| {
            let cf = &mut p.execution.backends.cloudflare;
            cf.enabled = true;
            cf.endpoint = Some("https://sandbox.invalid".into());
            cf.timeout_seconds = 3601;
        });
        assert_eq!(errors, ["execution.backends.cloudflare.timeoutSeconds"]);
        let warnings = paths_of(Severity::Warning, |p| {
            let cf = &mut p.execution.backends.cloudflare;
            cf.enabled = true;
            cf.endpoint = Some("http://localhost:8787".into());
            cf.network = Network::Bridge;
        });
        assert!(warnings.contains(&"execution.backends.cloudflare.network".into()));
    }

    #[test]
    fn plain_http_is_accepted_only_for_loopback() {
        for url in ["http://127.0.0.1:1", "http://localhost:1", "http://[::1]:1"] {
            assert!(is_loopback_http(url), "{url}");
        }
        for url in [
            "http://10.0.0.1:1",
            "http://localhost.invalid:1",
            "ftp://localhost:1",
        ] {
            assert!(!is_loopback_http(url), "{url}");
        }
    }

    #[test]
    fn weakened_isolation_and_audit_settings_warn() {
        let warnings = paths_of(Severity::Warning, |p| {
            let c = &mut p.execution.backends.container;
            c.enabled = true;
            c.network = Network::Bridge;
            c.read_only_rootfs = false;
            p.audit.redact_secrets = false;
        });
        for path in [
            "execution.backends.container.network",
            "execution.backends.container.readOnlyRootfs",
            "audit.redactSecrets",
        ] {
            assert!(warnings.contains(&path.into()), "{path} in {warnings:?}");
        }
    }

    #[test]
    fn non_finite_cpus_zero_local_timeout_and_blank_names_are_errors() {
        let errors = paths_of(Severity::Error, |p| {
            p.project.name = "  ".into();
            p.execution.backends.local.timeout_seconds = 0;
            let c = &mut p.execution.backends.container;
            c.enabled = true;
            c.cpus = f64::INFINITY;
        });
        for path in [
            "project.name",
            "execution.backends.local.timeoutSeconds",
            "execution.backends.container.cpus",
        ] {
            assert!(errors.contains(&path.into()), "{path} in {errors:?}");
        }
    }

    #[test]
    fn rules_without_id_or_command_and_backends_on_other_effects() {
        let p = parse(
            "rules:\n  - { id: ' ', effect: allow, commands: [] }\n  - { id: b, effect: allow, commands: [[]] }\n  - { id: c, effect: deny, backend: local, commands: [[rm]] }\n  - { id: d, effect: allow, backend: container, commands: [[ls]] }\n  - { id: e, effect: require-approval, commands: [[cp]], denyArgs: [-r] }\n",
        );
        let issues: Vec<String> = validate(&p).iter().map(ToString::to_string).collect();
        for needle in [
            "rules[0].id",
            "at least one command",
            "rules[1].commands[0]",
            "ignored on `deny` rules",
            "rules[3].backend",
            "rules[4]",
        ] {
            assert!(
                issues.iter().any(|i| i.contains(needle)),
                "{needle} in {issues:#?}"
            );
        }
    }
}
