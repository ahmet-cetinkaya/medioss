use super::*;

#[test]
fn defaults_to_on() {
    assert_eq!(CompressionMode::default(), CompressionMode::On);
}

#[test]
fn parses_each_documented_value() {
    assert_eq!(CompressionMode::parse("on"), Some(CompressionMode::On));
    assert_eq!(CompressionMode::parse("off"), Some(CompressionMode::Off));
}

#[test]
fn rejects_anything_else() {
    for value in ["", "On", "true", "gzip", "1"] {
        assert_eq!(CompressionMode::parse(value), None, "value: {value:?}");
    }
}
