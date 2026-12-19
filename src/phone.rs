#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhoneError {
    Empty,
    NoDigits,
    InvalidLength,
}

pub fn normalize_phone(
    raw: &str,
    default_country_code: Option<&str>,
) -> Result<String, PhoneError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(PhoneError::Empty);
    }

    let has_plus = trimmed.starts_with('+');
    let has_double_zero = !has_plus && trimmed.starts_with("00");
    let digits: String = trimmed.chars().filter(|c| c.is_ascii_digit()).collect();

    if digits.is_empty() {
        return Err(PhoneError::NoDigits);
    }

    let normalized = if has_plus {
        digits
    } else if has_double_zero {
        digits
            .strip_prefix("00")
            .unwrap_or(&digits)
            .to_string()
    } else if let Some(cc) = default_country_code.filter(|s| !s.is_empty()) {
        format!("{cc}{digits}")
    } else {
        digits
    };

    if normalized.len() < 6 || normalized.len() > 15 {
        return Err(PhoneError::InvalidLength);
    }

    Ok(normalized)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_plus_prefix_and_formatting() {
        assert_eq!(
            normalize_phone("+39 333 123-4567", None),
            Ok("393331234567".to_string())
        );
        assert_eq!(
            normalize_phone("  +1 (555) 234-5678  ", Some("39")),
            Ok("15552345678".to_string())
        );
    }

    #[test]
    fn handles_double_zero_prefix() {
        assert_eq!(
            normalize_phone("0039 333 123 4567", Some("44")),
            Ok("393331234567".to_string())
        );
        assert_eq!(
            normalize_phone("001-555-234-5678", None),
            Ok("15552345678".to_string())
        );
    }

    #[test]
    fn prepends_default_country_code_even_if_local_starts_with_same_digits() {
        assert_eq!(
            normalize_phone("392 123 4567", Some("39")),
            Ok("393921234567".to_string())
        );
        assert_eq!(
            normalize_phone("333-1234567", Some("39")),
            Ok("393331234567".to_string())
        );
    }

    #[test]
    fn rejects_invalid_numbers() {
        assert_eq!(normalize_phone("", Some("39")), Err(PhoneError::Empty));
        assert_eq!(
            normalize_phone("   ---  ", Some("39")),
            Err(PhoneError::NoDigits)
        );
        assert_eq!(
            normalize_phone("12345", None),
            Err(PhoneError::InvalidLength)
        );
        assert_eq!(
            normalize_phone("00123", None),
            Err(PhoneError::InvalidLength)
        );
        assert_eq!(
            normalize_phone("+1234567890123456", None),
            Err(PhoneError::InvalidLength)
        );
    }
}
