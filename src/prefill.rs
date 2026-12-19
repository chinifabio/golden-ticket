use std::collections::BTreeMap;
use std::io::ErrorKind;

use crate::phone;

pub fn load_prefill_entries(
    path: &str,
    default_country_code: Option<&str>,
) -> Result<Option<Vec<(String, String)>>, String> {
    let raw = match std::fs::read_to_string(path) {
        Ok(content) => content,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(format!("failed to read prefill file '{path}': {err}")),
    };

    let map: BTreeMap<String, String> = serde_json::from_str(&raw)
        .map_err(|err| format!("invalid JSON in prefill file '{path}': {err}"))?;

    let mut entries = Vec::with_capacity(map.len());
    for (raw_name, raw_phone) in map {
        let name = raw_name.trim().to_string();
        if name.is_empty() {
            return Err(format!("prefill file '{path}' contains an empty contact name"));
        }

        let normalized_phone = phone::normalize_phone(&raw_phone, default_country_code).map_err(
            |err| format!("invalid phone number for '{name}' ('{raw_phone}') in '{path}': {err:?}"),
        )?;

        entries.push((name, normalized_phone));
    }

    Ok(Some(entries))
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    fn temp_file_path(label: &str) -> PathBuf {
        let mut p = std::env::temp_dir();
        p.push(format!(
            "golden_ticket_prefill_{label}_{}_{}.json",
            std::process::id(),
            fastrand::u64(..)
        ));
        p
    }

    #[test]
    fn missing_file_returns_none() {
        let path = temp_file_path("missing");
        let res = load_prefill_entries(path.to_str().unwrap(), Some("39"));
        assert_eq!(res, Ok(None));
    }

    #[test]
    fn loads_and_normalizes_valid_prefill_json() {
        let path = temp_file_path("valid");
        std::fs::write(
            &path,
            r#"{ "Bob": "392 444 5555", "Alice": "+39 333 111 2222" }"#,
        )
        .unwrap();

        let res = load_prefill_entries(path.to_str().unwrap(), Some("39"));
        let _ = std::fs::remove_file(&path);

        assert_eq!(
            res,
            Ok(Some(vec![
                ("Alice".to_string(), "393331112222".to_string()),
                ("Bob".to_string(), "393924445555".to_string()),
            ]))
        );
    }

    #[test]
    fn fails_fast_on_malformed_or_invalid_entries() {
        let cases = [
            ("malformed", "{not json"),
            ("non_string", r#"{"Alice": 123456789}"#),
            ("empty_name", r#"{"   ": "+393331112222"}"#),
            ("bad_phone", r#"{"Alice": "123"}"#),
        ];

        for (label, content) in cases {
            let path = temp_file_path(label);
            std::fs::write(&path, content).unwrap();
            let res = load_prefill_entries(path.to_str().unwrap(), Some("39"));
            let _ = std::fs::remove_file(&path);
            assert!(res.is_err(), "expected error for case {label}, got {res:?}");
        }
    }
}
