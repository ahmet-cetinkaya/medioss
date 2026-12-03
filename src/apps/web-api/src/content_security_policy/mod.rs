//! The Content-Security-Policy response header (spec 0012).
//!
//! The pages are static files with a few inline scripts that the UI build
//! emits. Their hashes are read from the built pages at startup, so the policy
//! follows every rebuild without a manual edit.

mod header;
mod inline_script_hashes;
mod policy;

pub use header::{apply_content_security_policy, ContentSecurityPolicyHeader};
