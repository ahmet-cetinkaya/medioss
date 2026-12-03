//! Adds the policy header to page responses.

use std::{path::Path, sync::Arc};

use axum::{
    extract::{Request, State},
    http::{header, HeaderName, HeaderValue},
    middleware::Next,
    response::Response,
};

use super::{inline_script_hashes::inline_script_hashes, policy::build_policy};
use crate::config::CspMode;

const REPORT_ONLY_HEADER: &str = "content-security-policy-report-only";
const PAGE_CONTENT_TYPE: &str = "text/html";

/// The header to add to every page response, computed once at startup.
#[derive(Debug, Clone)]
pub struct ContentSecurityPolicyHeader {
    name: HeaderName,
    value: HeaderValue,
}

impl ContentSecurityPolicyHeader {
    /// `None` when the mode is off.
    pub fn for_static_dir(static_dir: &Path, mode: CspMode) -> Option<Arc<Self>> {
        let name = match mode {
            CspMode::Off => return None,
            CspMode::Enforced => header::CONTENT_SECURITY_POLICY,
            CspMode::ReportOnly => HeaderName::from_static(REPORT_ONLY_HEADER),
        };
        let policy = build_policy(&inline_script_hashes(static_dir));
        // The policy is fixed ASCII plus base64 hashes, so this cannot fail.
        let value = HeaderValue::from_str(&policy).expect("the policy is printable ASCII");
        Some(Arc::new(Self { name, value }))
    }
}

/// Middleware: sets the header on responses that carry an HTML page.
pub async fn apply_content_security_policy(
    State(policy): State<Arc<ContentSecurityPolicyHeader>>,
    request: Request,
    next: Next,
) -> Response {
    let mut response = next.run(request).await;
    let is_page = response
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.starts_with(PAGE_CONTENT_TYPE));
    if is_page && !response.headers().contains_key(&policy.name) {
        response
            .headers_mut()
            .insert(policy.name.clone(), policy.value.clone());
    }
    response
}

#[cfg(test)]
#[path = "header.tests.rs"]
mod tests;
