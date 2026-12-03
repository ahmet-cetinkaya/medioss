use super::*;

fn policy_with(hashes: &[&str]) -> String {
    build_policy(&hashes.iter().map(|hash| (*hash).to_owned()).collect())
}

fn directive<'a>(policy: &'a str, name: &str) -> &'a str {
    policy
        .split("; ")
        .find(|part| part.starts_with(name))
        .unwrap_or_else(|| panic!("no {name} in {policy}"))
}

#[test]
fn scripts_are_limited_to_the_origin_and_the_shipped_hashes() {
    let policy = policy_with(&["'sha256-a'", "'sha256-b'"]);
    assert_eq!(
        directive(&policy, "script-src"),
        "script-src 'self' 'sha256-a' 'sha256-b'"
    );
}

#[test]
fn scripts_never_allow_eval_or_inline_code() {
    let script = policy_with(&[]);
    let script = directive(&script, "script-src");
    assert!(!script.contains("unsafe"), "{script}");
    assert!(!script.contains('*'), "{script}");
}

#[test]
fn styles_allow_inline_and_images_allow_https() {
    let policy = policy_with(&[]);
    assert_eq!(
        directive(&policy, "style-src"),
        "style-src 'self' 'unsafe-inline'"
    );
    assert_eq!(
        directive(&policy, "img-src"),
        "img-src 'self' data: blob: https:"
    );
}

#[test]
fn connections_and_framing_are_closed() {
    let policy = policy_with(&[]);
    assert_eq!(directive(&policy, "connect-src"), "connect-src 'self'");
    assert_eq!(
        directive(&policy, "frame-ancestors"),
        "frame-ancestors 'none'"
    );
    assert_eq!(directive(&policy, "object-src"), "object-src 'none'");
    assert_eq!(directive(&policy, "base-uri"), "base-uri 'none'");
    assert_eq!(directive(&policy, "form-action"), "form-action 'self'");
}
