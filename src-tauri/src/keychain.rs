//! Secret keys in one Keychain item, so macOS asks for access once and not once per account.

use std::collections::HashMap;

use security_framework::passwords::{
    delete_generic_password, get_generic_password, set_generic_password,
};
use twofa_core::vault::Secrets;
use twofa_core::{SecretStore, Uuid};

const ACCOUNT: &str = "secrets";
/// `errSecItemNotFound`
const NOT_FOUND: i32 = -25300;

/// The item of a service name.
pub struct Keychain(pub String);

impl SecretStore for Keychain {
    fn load(&self) -> Result<Secrets, String> {
        let data = match get_generic_password(&self.0, ACCOUNT) {
            Ok(data) => data,
            Err(error) if error.code() == NOT_FOUND => return Ok(Secrets::new()),
            Err(error) => return Err(error.to_string()),
        };
        serde_json::from_slice(&data).map_err(|error| error.to_string())
    }

    fn save(&self, secrets: &Secrets) -> Result<(), String> {
        // Swift identifiers are in upper case.
        let key = |id: &Uuid| id.to_string().to_uppercase();
        let secrets: HashMap<String, &String> =
            secrets.iter().map(|(id, s)| (key(id), s)).collect();
        let data = serde_json::to_vec(&secrets).map_err(|error| error.to_string())?;
        set_generic_password(&self.0, ACCOUNT, &data).map_err(|error| error.to_string())
    }

    fn delete(&self) -> Result<(), String> {
        match delete_generic_password(&self.0, ACCOUNT) {
            Err(error) if error.code() != NOT_FOUND => Err(error.to_string()),
            _ => Ok(()),
        }
    }
}
