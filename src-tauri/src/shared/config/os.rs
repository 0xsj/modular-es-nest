use crate::shared::errors::{Failure, Kind};
use std::{collections::BTreeMap, ffi::OsString};
pub fn os() -> Result<impl Fn(&str) -> Option<String>, Failure> {
    capture(std::env::vars_os())
}
fn capture(
    entries: impl IntoIterator<Item = (OsString, OsString)>,
) -> Result<impl Fn(&str) -> Option<String>, Failure> {
    let mut values = BTreeMap::new();
    for (k, v) in entries {
        let k = k.into_string().map_err(|_| source_error())?;
        let v = v.into_string().map_err(|_| source_error())?;
        values.insert(k, v);
    }
    Ok(super::map(values))
}
fn source_error() -> Failure {
    Failure::new(Kind::Invalid, "invalid environment source").with_type("config.source")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::errors::{public_info, Classified};
    #[test]
    fn captured_native_input_is_owned() {
        let mut entries = vec![(OsString::from("TOKEN"), OsString::from("before"))];
        let lookup = capture(entries.clone()).unwrap();
        entries[0].1 = OsString::from("after");
        assert_eq!(lookup("TOKEN").as_deref(), Some("before"));
        assert!(lookup("MISSING").is_none());
    }
    #[test]
    fn real_os_capture_smoke() {
        // No environment mutation in Rust's parallel test process.
        let lookup = os().unwrap();
        let values: Vec<_> = std::env::vars_os()
            .filter_map(|(k, v)| Some((k.into_string().ok()?, v.into_string().ok()?)))
            .collect();
        for (key, value) in values {
            assert!(lookup(&key) == Some(value), "captured environment mismatch");
        }
    }
    #[cfg(unix)]
    #[test]
    fn invalid_native_text_is_redacted() {
        use std::os::unix::ffi::OsStringExt;
        for invalid_key in [false, true] {
            let invalid = OsString::from_vec(b"dummy-private-\xff".to_vec());
            let pair = if invalid_key {
                (invalid, OsString::from("value"))
            } else {
                (OsString::from("KEY"), invalid)
            };
            let error = match capture([pair]) {
                Ok(_) => panic!("invalid UTF-8 accepted"),
                Err(e) => e,
            };
            let view = public_info(error.classification());
            assert_eq!(view.kind, Kind::Invalid);
            assert_eq!(view.error_type.as_deref(), Some("config.source"));
            assert!(view.fields.is_empty());
            assert!(!format!("{error:?} {view:?}").contains("dummy-private"));
        }
    }
}
