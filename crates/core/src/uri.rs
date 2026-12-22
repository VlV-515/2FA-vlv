//! `otpauth://` links, the text inside the QR codes of the services.

use crate::{base32, trim, Account, Algorithm, Kind};

/// Why a link was rejected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum LinkError {
    NotOtpauth,
    UnsupportedType,
    MissingSecret,
    InvalidSecret,
}

/// Reads a link.
///
/// ```
/// let account = twofa_core::uri::parse("otpauth://totp/ACME:me?secret=JBSWY3DPEHPK3PXP").unwrap();
/// assert_eq!((account.issuer.as_str(), account.name.as_str()), ("ACME", "me"));
/// ```
pub fn parse(text: &str) -> Result<Account, LinkError> {
    let (scheme, rest) = text.trim().split_once("://").ok_or(LinkError::NotOtpauth)?;
    if !scheme.eq_ignore_ascii_case("otpauth") {
        return Err(LinkError::NotOtpauth);
    }
    let rest = rest.split('#').next().unwrap_or_default();
    let (location, query) = rest.split_once('?').unwrap_or((rest, ""));
    let (host, label) = location.split_once('/').unwrap_or((location, ""));

    let parameters: Vec<(String, String)> = query
        .split('&')
        .filter_map(|item| item.split_once('='))
        .map(|(name, value)| (percent_decode(name).to_lowercase(), percent_decode(value)))
        .collect();
    let get = |name: &str| parameters.iter().find(|p| p.0 == name).map(|p| p.1.as_str());
    let number = |name: &str| get(name).and_then(|value| value.parse::<i64>().ok());

    let mut kind = match host.to_lowercase().as_str() {
        "totp" => Kind::Totp,
        "hotp" => Kind::Hotp,
        "steam" => Kind::Steam,
        _ => return Err(LinkError::UnsupportedType),
    };
    if get("encoder").is_some_and(|encoder| encoder.eq_ignore_ascii_case("steam")) {
        kind = Kind::Steam;
    }

    let secret = get("secret").filter(|s| !s.is_empty()).ok_or(LinkError::MissingSecret)?;
    if !base32::is_valid(secret) {
        return Err(LinkError::InvalidSecret);
    }

    let label = percent_decode(label);
    let mut issuer = get("issuer").unwrap_or_default().to_owned();
    let mut name = label.as_str();
    if let Some((service, login)) = label.split_once(':') {
        name = trim(login);
        if issuer.is_empty() {
            issuer = trim(service).to_owned();
        }
    }

    let mut account = Account::new(&issuer, name, &base32::normalize(secret));
    account.kind = kind;
    account.algorithm = Algorithm::from_name(get("algorithm").unwrap_or_default());
    account.digits = number("digits")
        .or((kind == Kind::Steam).then_some(5))
        .filter(|digits| (4..=10).contains(digits))
        .unwrap_or(6);
    account.period = number("period").filter(|period| *period > 0).unwrap_or(30);
    account.counter = number("counter").unwrap_or(0);
    Ok(account)
}

/// Decodes `%20` and the like once. A `%` that starts nothing stays as it is.
fn percent_decode(text: &str) -> String {
    let hex = |byte: Option<&u8>| byte.and_then(|b| char::from(*b).to_digit(16));
    let source = text.as_bytes();
    let mut bytes = Vec::with_capacity(source.len());
    let mut index = 0;
    while let Some(&byte) = source.get(index) {
        match (byte, hex(source.get(index + 1)), hex(source.get(index + 2))) {
            (b'%', Some(high), Some(low)) => {
                bytes.push((high * 16 + low) as u8);
                index += 3;
            }
            _ => {
                bytes.push(byte);
                index += 1;
            }
        }
    }
    String::from_utf8_lossy(&bytes).into_owned()
}
