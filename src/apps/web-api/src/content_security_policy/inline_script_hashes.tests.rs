use super::*;

// sha256 of "alert(1)", base64.
const ALERT_HASH: &str = "'sha256-bhHHL3z2vDgxUt0W3dWQOrprscmda2Y5pLsLg4GF+pI='";

fn hashes_of(page: &str) -> BTreeSet<String> {
    let directory = tempfile::tempdir().unwrap();
    fs::create_dir_all(directory.path().join("nested")).unwrap();
    fs::write(directory.path().join("nested/index.html"), page).unwrap();
    inline_script_hashes(directory.path())
}

#[test]
fn hashes_an_inline_script() {
    let hashes = hashes_of("<html><script>alert(1)</script></html>");
    assert_eq!(hashes, BTreeSet::from([ALERT_HASH.to_owned()]));
}

#[test]
fn hashes_a_script_with_attributes() {
    let hashes = hashes_of(r#"<script type="module">alert(1)</script>"#);
    assert_eq!(hashes, BTreeSet::from([ALERT_HASH.to_owned()]));
}

#[test]
fn skips_external_scripts_and_empty_scripts() {
    let hashes = hashes_of(r#"<script src="/a.js"></script><script> </script>"#);
    assert!(hashes.is_empty());
}

#[test]
fn skips_other_tags_that_start_with_script() {
    let hashes = hashes_of("<scripty>alert(1)</scripty><script>alert(1)</script>");
    assert_eq!(hashes.len(), 1);
}

#[test]
fn identical_scripts_on_many_pages_give_one_hash() {
    let directory = tempfile::tempdir().unwrap();
    for name in ["a.html", "b.html"] {
        fs::write(directory.path().join(name), "<script>alert(1)</script>").unwrap();
    }
    assert_eq!(inline_script_hashes(directory.path()).len(), 1);
}

#[test]
fn a_missing_directory_gives_no_hashes() {
    assert!(inline_script_hashes(Path::new("/nonexistent/medioss-static")).is_empty());
}

#[cfg(unix)]
#[test]
fn a_symlink_cycle_does_not_recurse_forever() {
    let directory = tempfile::tempdir().unwrap();
    fs::write(
        directory.path().join("index.html"),
        "<script>alert(1)</script>",
    )
    .unwrap();
    std::os::unix::fs::symlink(directory.path(), directory.path().join("loop")).unwrap();

    assert_eq!(inline_script_hashes(directory.path()).len(), 1);
}

#[cfg(unix)]
#[test]
fn a_symlinked_html_file_is_read_but_a_symlinked_directory_is_not_entered() {
    let directory = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    fs::write(
        outside.path().join("page.html"),
        "<script>alert(1)</script>",
    )
    .unwrap();
    fs::create_dir(outside.path().join("other")).unwrap();
    fs::write(
        outside.path().join("other/inner.html"),
        "<script>alert(2)</script>",
    )
    .unwrap();
    std::os::unix::fs::symlink(
        outside.path().join("page.html"),
        directory.path().join("linked.html"),
    )
    .unwrap();
    std::os::unix::fs::symlink(outside.path().join("other"), directory.path().join("other"))
        .unwrap();

    assert_eq!(
        inline_script_hashes(directory.path()),
        BTreeSet::from([ALERT_HASH.to_owned()])
    );
}
