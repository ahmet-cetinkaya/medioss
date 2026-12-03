//! The policy text.

use std::collections::BTreeSet;

/// Builds the policy for pages whose inline scripts hash to `script_hashes`.
///
/// Scripts: own origin and the shipped inline scripts, never `eval` or inline
/// handlers. Styles also allow inline, because components set style attributes
/// at run time and a hash cannot cover those. Images also allow `https:`, so
/// articles that link a remote image keep working.
pub(super) fn build_policy(script_hashes: &BTreeSet<String>) -> String {
    let script_sources = std::iter::once("'self'")
        .chain(script_hashes.iter().map(String::as_str))
        .collect::<Vec<_>>()
        .join(" ");
    [
        "default-src 'self'".to_owned(),
        format!("script-src {script_sources}"),
        "style-src 'self' 'unsafe-inline'".to_owned(),
        "img-src 'self' data: blob: https:".to_owned(),
        "font-src 'self'".to_owned(),
        "media-src 'self'".to_owned(),
        "connect-src 'self'".to_owned(),
        "object-src 'none'".to_owned(),
        "base-uri 'none'".to_owned(),
        "form-action 'self'".to_owned(),
        "frame-ancestors 'none'".to_owned(),
    ]
    .join("; ")
}

#[cfg(test)]
#[path = "policy.tests.rs"]
mod tests;
