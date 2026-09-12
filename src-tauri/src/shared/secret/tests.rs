use super::Secret;

#[test]
fn exposure_preserves_exact_input() {
    for input in ["", "dummy-secret", "Δ\nvalue", "  whitespace\0  "] {
        assert_eq!(Secret::new(input).expose(), input);
    }
}
#[test]
fn supported_formats_are_redacted() {
    for input in ["", "dummy-secret", "Δ\nvalue", "  whitespace\0  "] {
        let value = Secret::new(input);
        assert_eq!(format!("{value}"), "[REDACTED]");
        assert_eq!(format!("{value:?}"), "[REDACTED]");
        assert_eq!(format!("{value:#?}"), "[REDACTED]");
    }
}
#[test]
fn independent_secrets() {
    let a = Secret::new(String::from("first dummy"));
    let b = Secret::new("second dummy");
    assert_eq!(a.expose(), "first dummy");
    assert_eq!(b.expose(), "second dummy");
    assert_eq!(a.to_string(), b.to_string());
}
