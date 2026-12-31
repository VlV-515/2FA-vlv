//! Preferences in `NSUserDefaults`, with the keys and types of the Swift version.
//!
//! Only known keys are read or written; anything else in the domain is left alone.

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::AnyThread;
use objc2_foundation::{NSNumber, NSString, NSUserDefaults};
use serde_json::{Map, Value};
use twofa_core::Settings;

/// A preferences domain.
pub struct Defaults(Retained<NSUserDefaults>);

impl Defaults {
    /// The domain of the app, or another one by name.
    pub fn open(suite: Option<&str>) -> Self {
        let named = suite.and_then(|name| {
            let name = NSString::from_str(name);
            NSUserDefaults::initWithSuiteName(NSUserDefaults::alloc(), Some(&name))
        });
        Self(named.unwrap_or_else(NSUserDefaults::standardUserDefaults))
    }

    /// Reads every preference; missing or invalid values take their default.
    pub fn load(&self) -> Settings {
        let mut settings = Settings::default();
        for (key, default) in fields(&settings) {
            if let Some(value) = self.read(&key, &default) {
                settings = with(&settings, &key, value).unwrap_or(settings);
            }
        }
        settings
    }

    /// Writes the values that differ.
    pub fn save_changes(&self, before: &Settings, after: &Settings) {
        let before = fields(before);
        for (key, value) in fields(after) {
            if before.get(&key) != Some(&value) {
                self.write(&key, &value);
            }
        }
    }

    fn read(&self, key: &str, like: &Value) -> Option<Value> {
        let key = NSString::from_str(key);
        if like.is_string() {
            return Some(self.0.stringForKey(&key)?.to_string().into());
        }
        let number: Retained<NSNumber> = self.0.objectForKey(&key)?.downcast().ok()?;
        Some(if like.is_boolean() {
            number.boolValue().into()
        } else {
            number.longLongValue().into()
        })
    }

    fn write(&self, key: &str, value: &Value) {
        let object: Retained<AnyObject> = match value {
            Value::Bool(on) => NSNumber::new_bool(*on).into(),
            Value::Number(number) => NSNumber::new_i64(number.as_i64().unwrap_or(0)).into(),
            other => NSString::from_str(other.as_str().unwrap_or_default()).into(),
        };
        // SAFETY: NSNumber and NSString are property list types.
        unsafe { self.0.setObject_forKey(Some(&object), &NSString::from_str(key)) };
    }
}

fn fields(settings: &Settings) -> Map<String, Value> {
    match serde_json::to_value(settings) {
        Ok(Value::Object(fields)) => fields,
        _ => Map::new(),
    }
}

/// The settings with one value changed, if the key exists and takes that value.
pub fn with(settings: &Settings, key: &str, value: Value) -> Option<Settings> {
    let mut all = fields(settings);
    *all.get_mut(key)? = value;
    serde_json::from_value(all.into()).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use twofa_core::{Language, Theme};

    /// A throwaway domain, removed on drop.
    struct Domain(Defaults, String);

    impl Domain {
        fn new(name: &str) -> Self {
            let name = format!("twofa-test-{name}-{}", std::process::id());
            Self(Defaults::open(Some(&name)), name)
        }
    }

    impl Drop for Domain {
        fn drop(&mut self) {
            self.0 .0.removePersistentDomainForName(&NSString::from_str(&self.1));
        }
    }

    #[test]
    fn an_empty_domain_gives_the_defaults() {
        assert_eq!(Domain::new("empty").0.load(), Settings::default());
    }

    #[test]
    fn every_change_survives_a_reload() {
        let domain = Domain::new("reload");
        let after = Settings {
            language: Language::Spanish,
            theme: Theme::Light,
            hide_codes: true,
            use_keychain: false,
            lock_enabled: true,
            auto_lock_minutes: 15,
            clear_clipboard: false,
            clear_clipboard_seconds: 60,
            show_menu_bar_icon: false,
            global_hot_key: true,
            auto_update: false,
        };
        domain.0.save_changes(&Settings::default(), &after);
        assert_eq!(domain.0.load(), after);
    }

    #[test]
    fn invalid_values_take_their_default() {
        let domain = Domain::new("invalid");
        domain.0.write("language", &"french".into());
        domain.0.write("hideCodes", &true.into());
        assert_eq!(domain.0.load(), Settings { hide_codes: true, ..Settings::default() });
        assert_eq!(with(&Settings::default(), "unknown", true.into()), None);
        assert_eq!(with(&Settings::default(), "hideCodes", 3.into()), None);
    }
}
