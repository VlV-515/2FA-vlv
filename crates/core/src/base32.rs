//! Base32 (RFC 4648), as services print their secret keys.

const ALPHABET: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

/// Upper case, without spaces, dashes, padding or line breaks.
///
/// ```
/// assert_eq!(twofa_core::base32::normalize("jbsw y3dp-ehpk 3pxp"), "JBSWY3DPEHPK3PXP");
/// ```
pub fn normalize(text: &str) -> String {
    let ignored =
        |c: &char| matches!(c, ' ' | '-' | '=' | '\n'..='\r' | '\u{85}' | '\u{2028}' | '\u{2029}');
    text.chars().filter(|c| !ignored(c)).flat_map(char::to_uppercase).collect()
}

/// The bytes of a key, or nothing when it is empty or has other characters.
pub fn decode(text: &str) -> Option<Vec<u8>> {
    let (mut buffer, mut bits) = (0u32, 0);
    let mut bytes = Vec::new();
    for c in normalize(text).chars() {
        let value = ALPHABET.iter().position(|letter| char::from(*letter) == c)?;
        buffer = (buffer << 5) | value as u32;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            bytes.push((buffer >> bits) as u8);
        }
    }
    (!bytes.is_empty()).then_some(bytes)
}

/// Whether a key can produce codes.
pub fn is_valid(text: &str) -> bool {
    decode(text).is_some()
}

/// Base32 without padding.
pub fn encode(bytes: &[u8]) -> String {
    let (mut buffer, mut bits) = (0u32, 0);
    let mut text = String::new();
    let letter = |index: u32| char::from(ALPHABET[(index & 31) as usize]);
    for byte in bytes {
        buffer = (buffer << 8) | u32::from(*byte);
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            text.push(letter(buffer >> bits));
        }
    }
    if bits > 0 {
        text.push(letter(buffer << (5 - bits)));
    }
    text
}
