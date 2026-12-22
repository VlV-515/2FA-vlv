//! Color of the letter badge of each service.

/// Background and whether the letter on it is dark.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Badge {
    /// 0xRRGGBB.
    pub background: u32,
    /// Dark letter on a light background.
    pub dark_letter: bool,
}

const KNOWN: [(&str, u32, bool); 23] = [
    ("github", 0x24292F, false),
    ("google", 0x4285F4, false),
    ("amazon", 0xFF9900, true),
    ("discord", 0x5865F2, false),
    ("facebook", 0x1877F2, false),
    ("twitter", 0x14171A, false),
    ("twitch", 0x9146FF, false),
    ("stripe", 0x635BFF, false),
    ("heroku", 0x430098, false),
    ("epic", 0x2A2A2A, false),
    ("uber", 0x000000, false),
    ("lastpass", 0xD32D27, false),
    ("mercado", 0xFFE600, true),
    ("obsidian", 0x7C3AED, false),
    ("auth0", 0xEB5424, false),
    ("activision", 0x1D1D1B, false),
    ("private internet", 0x2F9E44, false),
    ("volabit", 0x0F766E, false),
    ("microsoft", 0x2563EB, false),
    ("apple", 0x1D1D1F, false),
    ("dropbox", 0x0061FF, false),
    ("steam", 0x1B2838, false),
    ("paypal", 0x003087, false),
];

/// The badge of a service: its own color if known, or one that depends only on the name.
pub fn badge(title: &str) -> Badge {
    let title = title.to_lowercase();
    if let Some((_, background, dark_letter)) = KNOWN.iter().find(|k| title.contains(k.0)) {
        return Badge { background: *background, dark_letter: *dark_letter };
    }
    let seed =
        title.chars().fold(5381u32, |seed, c| seed.wrapping_mul(33).wrapping_add(u32::from(c)));
    Badge { background: hsb(f64::from(seed % 360) / 60.0, 0.55, 0.52), dark_letter: false }
}

/// `hue` goes from 0 to 6.
fn hsb(hue: f64, saturation: f64, brightness: f64) -> u32 {
    let channel = |n: f64| {
        let k = (n + hue) % 6.0;
        let value = brightness * (1.0 - saturation * k.min(4.0 - k).clamp(0.0, 1.0));
        (value * 255.0).round() as u32
    };
    channel(5.0) << 16 | channel(3.0) << 8 | channel(1.0)
}
