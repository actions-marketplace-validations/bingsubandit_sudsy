//! Number literals a double-precision parser cannot hold exactly: the JavaScript check (a literal
//! that does not read back as itself) and the JSON check (overflow, underflow, an integer beyond
//! 2^53 - 1).
//!
//! concept: number-precision
//! what: A number literal that a double-precision parser (JavaScript, most JSON libraries) cannot hold exactly: it overflows, underflows, is subnormal, or has digits that do not read back.
//! tools: eslint no-loss-of-precision

/// A plain decimal of at most 15 characters (digits, a point, a leading sign): at most 15
/// significant digits and no exponent, so it is exact in `f64` and far from its limits.
fn short_plain(text: &str) -> bool {
    let body = text.strip_prefix('-').unwrap_or(text);
    body.len() <= 15 && body.bytes().all(|b| b.is_ascii_digit() || b == b'.')
}

const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;

/// Why a number literal does not survive a round trip through `f64`, if it does not.
pub fn unsafe_reason(text: &str) -> Option<&'static str> {
    if short_plain(text) {
        return None;
    }
    let value: f64 = text.parse().ok()?;
    let mantissa = text.split(['e', 'E']).next().unwrap_or(text);
    if value.is_infinite() {
        Some("overflows to infinity")
    } else if value == 0.0 && mantissa.bytes().any(|b| (b'1'..=b'9').contains(&b)) {
        Some("underflows to zero")
    } else if value != 0.0 && value.abs() < f64::MIN_POSITIVE {
        Some("is subnormal and loses precision")
    } else if !text.contains(['.', 'e', 'E']) && value.abs() > MAX_SAFE_INTEGER {
        Some("is beyond 2^53 - 1 and loses precision")
    } else {
        None
    }
}

/// Does the number literal `raw` not read back as itself?
pub fn loses_precision(raw: &str) -> bool {
    if short_plain(raw) {
        return false;
    }
    let s = raw.replace('_', "").to_ascii_lowercase();
    let legacy_octal =
        s.len() > 1 && s.starts_with('0') && s.bytes().all(|b| (b'0'..=b'7').contains(&b));
    let (radix, digits) = match (s.get(..2), s.as_str()) {
        (Some("0x"), _) => (16, &s[2..]),
        (Some("0o"), _) => (8, &s[2..]),
        (Some("0b"), _) => (2, &s[2..]),
        (_, _) if legacy_octal => (8, &s[1..]),
        _ => (10, s.as_str()),
    };
    if radix != 10 {
        // the value is exact when its significant bits (up to the last 1) fit in 53
        let bits: String = digits
            .chars()
            .map(|d| {
                format!(
                    "{:0w$b}",
                    d.to_digit(radix).unwrap_or(0),
                    w = radix.ilog2() as usize
                )
            })
            .collect();
        let bits = bits.trim_start_matches('0');
        return bits.len() > 1024 || bits.trim_end_matches('0').len() > 53;
    }
    let (mantissa, _) = s.split_once('e').unwrap_or((&s, ""));
    let significant = mantissa.replace('.', "");
    let significant = significant.trim_start_matches('0').trim_end_matches('0');
    if significant.is_empty() {
        return false;
    }
    let Ok(value) = s.parse::<f64>() else {
        return false;
    };
    if !value.is_finite() {
        return true;
    }
    let formatted = format!("{:.*e}", significant.len() - 1, value);
    let digits = formatted
        .split_once('e')
        .map_or("", |m| m.0)
        .replace('.', "");
    digits.trim_end_matches('0') != significant
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_short_exit_stops_at_15_characters_and_an_exponent() {
        assert!(short_plain("123456789012345"));
        assert!(!short_plain("1234567890123456"));
        assert!(short_plain("-12345678901234"));
        assert!(!short_plain("1e5"));
        assert_eq!(unsafe_reason("123456789012345"), None);
        assert!(unsafe_reason("12345678901234567890").is_some());
        assert!(unsafe_reason("1e999").is_some());
        assert!(loses_precision("0.1234567890123456789"));
        assert!(!loses_precision("123456789012345"));
    }
}
