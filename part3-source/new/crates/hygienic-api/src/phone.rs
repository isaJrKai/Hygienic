use crate::error::ApiError;

/// Normalises Ugandan numbers to E.164. Accepts 0700000000, 256700000000,
/// +256700000000 and spaced variants.
pub fn normalise_ug(input: &str) -> Result<String, ApiError> {
    let digits: String = input.chars().filter(|c| c.is_ascii_digit()).collect();

    let national = if let Some(rest) = digits.strip_prefix("256") {
        rest.to_string()
    } else if let Some(rest) = digits.strip_prefix('0') {
        rest.to_string()
    } else {
        digits.clone()
    };

    if national.len() != 9 {
        return Err(ApiError::Validation(
            "Enter a valid Ugandan phone number, for example 0700 000 000".to_string(),
        ));
    }

    if !national.starts_with('7') && !national.starts_with('3') && !national.starts_with('4') {
        return Err(ApiError::Validation(
            "Enter a valid Ugandan mobile number".to_string(),
        ));
    }

    Ok(format!("+256{national}"))
}

/// Best-effort network detection for mobile money routing.
pub fn network_for(e164: &str) -> Option<&'static str> {
    let national = e164.strip_prefix("+256")?;
    let prefix = &national[..2.min(national.len())];
    match prefix {
        "77" | "78" | "76" | "39" => Some("mtn"),
        "70" | "75" | "74" => Some("airtel"),
        _ => None,
    }
}
