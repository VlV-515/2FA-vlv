//! One-time codes: RFC 4226 (counter), RFC 6238 (clock) and the Steam variant.

use hmac::{Hmac, Mac};
use sha1::Sha1;
use sha2::{Sha256, Sha512};

use crate::{base32, Account, Algorithm, Kind};

const STEAM: &[u8; 26] = b"23456789BCDFGHJKMNPQRTVWXY";

/// The code at a moment, in seconds since 1970. Nothing when the key is not valid.
///
/// ```
/// use twofa_core::{otp, Account};
/// let account = Account::new("Example", "me", "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ");
/// assert_eq!(otp::code(&account, 59.0).as_deref(), Some("287082"));
/// ```
pub fn code(account: &Account, now: f64) -> Option<String> {
    let key = base32::decode(&account.secret)?;
    Some(match account.kind {
        Kind::Totp => {
            digits(truncated(&key, step(account.period, now), account.algorithm), account.digits)
        }
        Kind::Hotp => {
            let counter = account.counter.max(0) as u64;
            digits(truncated(&key, counter, account.algorithm), account.digits)
        }
        Kind::Steam => {
            let mut value = truncated(&key, step(account.period, now), Algorithm::Sha1) as usize;
            let mut code = String::with_capacity(5);
            for _ in 0..5 {
                code.push(char::from(STEAM[value % STEAM.len()]));
                value /= STEAM.len();
            }
            code
        }
    })
}

/// When the current code stops being valid, in seconds since 1970.
pub fn expires_at(period: i64, now: f64) -> f64 {
    let period = period.max(1) as f64;
    now - now.rem_euclid(period) + period
}

fn step(period: i64, now: f64) -> u64 {
    (now.max(0.0) / period.max(1) as f64) as u64
}

/// Dynamic truncation of RFC 4226: 31 bits.
fn truncated(key: &[u8], counter: u64, algorithm: Algorithm) -> u32 {
    let mac = match algorithm {
        Algorithm::Sha1 => sign::<Hmac<Sha1>>(key, counter),
        Algorithm::Sha256 => sign::<Hmac<Sha256>>(key, counter),
        Algorithm::Sha512 => sign::<Hmac<Sha512>>(key, counter),
    };
    let offset = usize::from(mac[mac.len() - 1] & 0x0f);
    let word = [mac[offset] & 0x7f, mac[offset + 1], mac[offset + 2], mac[offset + 3]];
    u32::from_be_bytes(word)
}

fn sign<M: Mac + hmac::digest::KeyInit>(key: &[u8], counter: u64) -> Vec<u8> {
    let mut mac = <M as Mac>::new_from_slice(key).expect("HMAC takes keys of any length");
    mac.update(&counter.to_be_bytes());
    mac.finalize().into_bytes().to_vec()
}

fn digits(value: u32, count: i64) -> String {
    let count = count.clamp(4, 10) as u32;
    format!("{:0width$}", u64::from(value) % 10u64.pow(count), width = count as usize)
}
