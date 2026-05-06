use changebot_core::{Error, Result};

const MAX_QUERY_VALUE_BYTES: usize = 1024;

pub(crate) fn validate_api_base_url(field: &'static str, value: &str) -> Result<()> {
    let trimmed = value.trim();
    if trimmed != value || trimmed.is_empty() {
        return invalid_policy(field, "must be non-empty without surrounding whitespace");
    }
    if !trimmed.starts_with("https://") {
        return invalid_policy(field, "must start with https://");
    }
    if trimmed.contains('?') || trimmed.contains('#') {
        return invalid_policy(field, "must not include query or fragment");
    }
    Ok(())
}

pub(crate) fn validate_path_segment(field: &'static str, value: &str) -> Result<()> {
    validate_text(field, value)?;
    if value.contains('/') || value.contains('?') || value.contains('#') {
        return invalid_policy(field, "must be a single URL path segment");
    }
    Ok(())
}

pub(crate) fn validate_text(field: &'static str, value: &str) -> Result<()> {
    if value.trim() != value || value.is_empty() {
        return invalid_policy(field, "must be non-empty without surrounding whitespace");
    }
    Ok(())
}

pub(crate) fn join_path(base_url: &str, segments: &[&str]) -> String {
    let mut url = base_url.trim_end_matches('/').to_owned();
    for segment in segments {
        url.push('/');
        url.push_str(segment.trim_matches('/'));
    }
    url
}

pub(crate) fn append_query(url: &mut String, params: &[(&str, String)]) -> Result<()> {
    if params.is_empty() {
        return Ok(());
    }
    url.push('?');
    let mut first = true;
    for (name, value) in params {
        validate_query_name(name)?;
        if !first {
            url.push('&');
        }
        first = false;
        url.push_str(name);
        url.push('=');
        url.push_str(&percent_encode_query_value(value)?);
    }
    Ok(())
}

pub(crate) fn url_with_query(
    base_url: &str,
    segments: &[&str],
    params: &[(&str, String)],
) -> Result<String> {
    let mut url = join_path(base_url, segments);
    append_query(&mut url, params)?;
    Ok(url)
}

fn validate_query_name(name: &str) -> Result<()> {
    if name.is_empty() || !name.bytes().all(is_query_name_byte) {
        return invalid_policy(
            "provider.query.name",
            "must be a non-empty static query name",
        );
    }
    Ok(())
}

fn percent_encode_query_value(value: &str) -> Result<String> {
    if value.len() > MAX_QUERY_VALUE_BYTES {
        return Err(Error::BoundExceeded {
            field: "provider.query_value_bytes",
            actual: capped_len_for_error(value.len()),
            max: MAX_QUERY_VALUE_BYTES as u32,
        });
    }
    let mut encoded = String::with_capacity(value.len());
    for byte in value.bytes() {
        if is_unreserved(byte) {
            encoded.push(char::from(byte));
        } else {
            push_percent_encoded(&mut encoded, byte);
        }
    }
    Ok(encoded)
}

const fn is_query_name_byte(byte: u8) -> bool {
    matches!(byte, b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'_' | b'-')
}

const fn is_unreserved(byte: u8) -> bool {
    matches!(byte, b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~')
}

fn push_percent_encoded(output: &mut String, byte: u8) {
    output.push('%');
    output.push(hex_digit(byte >> 4));
    output.push(hex_digit(byte & 0x0f));
}

const fn hex_digit(nibble: u8) -> char {
    match nibble {
        0..=9 => (b'0' + nibble) as char,
        _ => (b'A' + (nibble - 10)) as char,
    }
}

fn capped_len_for_error(len: usize) -> u32 {
    u32::try_from(len).unwrap_or(u32::MAX)
}

fn invalid_policy<T>(field: &'static str, reason: &str) -> Result<T> {
    Err(Error::InvalidPolicy {
        field,
        reason: reason.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_values_are_percent_encoded() -> core::result::Result<(), String> {
        let url = url_with_query(
            "https://forge.example/api",
            &["repos", "acme", "project", "pulls"],
            &[
                ("state", "open".to_owned()),
                ("base", "release/1 & x=y".to_owned()),
            ],
        )
        .map_err(|error| error.to_string())?;

        assert_eq!(
            url,
            "https://forge.example/api/repos/acme/project/pulls?state=open&base=release%2F1%20%26%20x%3Dy"
        );
        Ok(())
    }
}
