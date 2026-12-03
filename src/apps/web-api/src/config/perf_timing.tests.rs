use super::*;

#[test]
fn defaults_to_off() {
    assert_eq!(PerfTiming::default(), PerfTiming::Off);
}

#[test]
fn parses_each_documented_value() {
    assert_eq!(PerfTiming::parse("0"), Some(PerfTiming::Off));
    assert_eq!(PerfTiming::parse("1"), Some(PerfTiming::On));
}

#[test]
fn rejects_anything_else() {
    for value in ["", "on", "true", "2", " 1"] {
        assert_eq!(PerfTiming::parse(value), None, "value: {value:?}");
    }
}
