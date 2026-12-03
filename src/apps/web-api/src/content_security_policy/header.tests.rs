use super::*;

#[test]
fn off_mode_has_no_header() {
    let directory = tempfile::tempdir().unwrap();

    assert!(ContentSecurityPolicyHeader::for_static_dir(directory.path(), CspMode::Off).is_none());
}

#[test]
fn enforced_mode_uses_the_enforcing_header_name() {
    let directory = tempfile::tempdir().unwrap();

    let header =
        ContentSecurityPolicyHeader::for_static_dir(directory.path(), CspMode::Enforced).unwrap();

    assert_eq!(header.name, header::CONTENT_SECURITY_POLICY);
}

#[test]
fn report_only_mode_uses_the_report_only_header_name() {
    let directory = tempfile::tempdir().unwrap();

    let header =
        ContentSecurityPolicyHeader::for_static_dir(directory.path(), CspMode::ReportOnly).unwrap();

    assert_eq!(header.name.as_str(), REPORT_ONLY_HEADER);
}
