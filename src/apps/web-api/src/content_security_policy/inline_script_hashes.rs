//! Finds the inline scripts of the built pages and hashes them for `script-src`.

use std::{collections::BTreeSet, fs, path::Path};

use base64::{engine::general_purpose::STANDARD, Engine as _};
use sha2::{Digest, Sha256};

const SCRIPT_OPEN: &str = "<script";
const SCRIPT_CLOSE: &str = "</script>";

/// Returns the sorted `sha256-...` sources of every inline script in the HTML
/// files under `static_dir`. A missing or unreadable directory gives none, and
/// symbolic links are not followed.
pub(super) fn inline_script_hashes(static_dir: &Path) -> BTreeSet<String> {
    let mut hashes = BTreeSet::new();
    collect(static_dir, &mut hashes);
    hashes
}

fn collect(directory: &Path, hashes: &mut BTreeSet<String>) {
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        // `file_type` does not follow symlinks, so a link cycle cannot recurse forever.
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_dir() {
            collect(&path, hashes);
        } else if file_type.is_file()
            && path
                .extension()
                .is_some_and(|extension| extension == "html")
        {
            if let Ok(page) = fs::read_to_string(&path) {
                hashes.extend(inline_scripts(&page).map(hash_source));
            }
        }
    }
}

/// The text of every `<script>` that has no `src` attribute.
fn inline_scripts(page: &str) -> impl Iterator<Item = &str> {
    let mut rest = page;
    std::iter::from_fn(move || loop {
        let open = rest.find(SCRIPT_OPEN)?;
        let after_name = &rest[open + SCRIPT_OPEN.len()..];
        let tag_end = after_name.find('>')?;
        let attributes = &after_name[..tag_end];

        let is_script_tag = attributes.is_empty() || attributes.starts_with(char::is_whitespace);
        if !is_script_tag {
            // Another tag that only starts with "script": step past its name.
            rest = after_name;
            continue;
        }
        let body_start = tag_end + 1;
        let body_end = after_name[body_start..].find(SCRIPT_CLOSE)? + body_start;
        let body = &after_name[body_start..body_end];
        rest = &after_name[body_end + SCRIPT_CLOSE.len()..];

        let has_source = attributes
            .split_whitespace()
            .any(|attribute| attribute.starts_with("src="));
        if !has_source && !body.trim().is_empty() {
            return Some(body);
        }
    })
}

fn hash_source(script: &str) -> String {
    format!(
        "'sha256-{}'",
        STANDARD.encode(Sha256::digest(script.as_bytes()))
    )
}

#[cfg(test)]
#[path = "inline_script_hashes.tests.rs"]
mod tests;
