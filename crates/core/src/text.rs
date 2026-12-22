//! Visible texts. The table is shared with the interface: `src/lib/texts.json`.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::Language;

const TABLE: &str = include_str!("../../../src/lib/texts.json");

fn table() -> &'static HashMap<String, [String; 2]> {
    static TEXTS: OnceLock<HashMap<String, [String; 2]>> = OnceLock::new();
    TEXTS.get_or_init(|| serde_json::from_str(TABLE).expect("tests read this table"))
}

/// A text in a language. An unknown key is shown as it is.
pub fn text(language: Language, key: &'static str) -> &'static str {
    let index = usize::from(language == Language::Spanish);
    table().get(key).map_or(key, |texts| texts[index].as_str())
}
