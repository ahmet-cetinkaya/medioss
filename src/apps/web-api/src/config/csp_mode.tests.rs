use super::*;

#[test]
fn defaults_to_enforced() {
    assert_eq!(CspMode::default(), CspMode::Enforced);
}

#[test]
fn parses_each_documented_value() {
    assert_eq!(CspMode::parse("enforced"), Some(CspMode::Enforced));
    assert_eq!(CspMode::parse("report-only"), Some(CspMode::ReportOnly));
    assert_eq!(CspMode::parse("off"), Some(CspMode::Off));
}

#[test]
fn rejects_anything_else() {
    for value in ["", "Enforced", "report_only", "on", "strict"] {
        assert_eq!(CspMode::parse(value), None, "value: {value:?}");
    }
}
