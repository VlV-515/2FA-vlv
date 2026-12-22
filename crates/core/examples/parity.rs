//! One half of the comparison with the Swift version. `scripts/parity.sh` runs both halves.
//!
//! `inputs N` prints N random cases as JSON lines. `run DIR` reads them, prints what each one
//! gives, and leaves the vaults in DIR. `read DIR` prints the vaults that the other half left.

use std::io::BufRead;
use std::path::PathBuf;

use serde_json::{json, Value};
use twofa_core::vault::Secrets;
use twofa_core::*;

/// SplitMix64.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn below(&mut self, limit: u64) -> u64 {
        self.next() % limit
    }
    fn pick<'a>(&mut self, options: &[&'a str]) -> &'a str {
        options[self.below(options.len() as u64) as usize]
    }
    fn secret(&mut self) -> String {
        let bytes: Vec<u8> = (0..1 + self.below(70)).map(|_| self.next() as u8).collect();
        let clean = base32::encode(&bytes);
        match self.below(8) {
            0 => clean.to_lowercase(),
            1 => clean.chars().flat_map(|c| [c, ' ']).collect(),
            2 => format!("{clean}===="),
            3 => format!("{clean}-1"),
            4 => String::new(),
            _ => clean,
        }
    }
}

const NAMES: [&str; 12] = [
    "GitHub",
    "Google",
    "Acme",
    "ACME",
    "Ñandú",
    "Banco del Sur",
    " Spaces ",
    "日本",
    "",
    "me",
    "ana@example.com",
    "Épica",
];
const KINDS: [&str; 3] = ["totp", "hotp", "steam"];
const ALGORITHMS: [&str; 3] = ["SHA1", "SHA256", "SHA512"];

fn case(seed: u64) -> Value {
    let mut rng = Rng(seed);
    match seed % 6 {
        0 | 1 => json!({
            "case": "code", "secret": rng.secret(), "kind": rng.pick(&KINDS),
            "algorithm": rng.pick(&ALGORITHMS), "digits": rng.below(14), "period": rng.below(91),
            "counter": rng.below(1 << 40) as i64 - 1000,
            "time": rng.below(4_000_000_000) as f64 + rng.below(1000) as f64 / 1000.0,
        }),
        2 => {
            let host = rng.pick(&["totp", "TOTP", "hotp", "steam", "push"]);
            let label = rng.pick(&[
                "Acme:me",
                "Acme%3Ame",
                "Acme%20Co:%20ana@example.com",
                "only-name",
                "",
                "%C3%91and%C3%BA:x",
                "a:b:c",
            ]);
            let mut link =
                format!("{}://{host}/{label}?", rng.pick(&["otpauth", "OTPAUTH", "http"]));
            for (name, values) in [
                ("secret", &["JBSWY3DPEHPK3PXP", "jbsw%20y3dp", "1890", "", "JBSWY3DP%3D%3D"][..]),
                ("issuer", &["Acme", "Big%20Co", "Big+Co", ""][..]),
                ("digits", &["6", "8", "99", "x", ""][..]),
                ("period", &["30", "60", "0", "-5", "x"][..]),
                ("algorithm", &["SHA1", "sha256", "SHA512", "MD5"][..]),
                ("counter", &["0", "7", "x"][..]),
                ("encoder", &["steam", "other"][..]),
                ("Secret", &["MZXW6YTBOI"][..]),
            ] {
                if name == "secret" || rng.below(3) == 0 {
                    link += &format!("{name}={}&", rng.pick(values));
                }
            }
            json!({ "case": "link", "text": link })
        }
        3 => json!({ "case": "backup", "text": backup(&mut rng).to_string() }),
        4 => {
            let steps: Vec<Value> = (0..4 + rng.below(20))
                .map(|_| {
                    json!([
                        rng.pick(&[
                            "add",
                            "add",
                            "add",
                            "favorite",
                            "folder",
                            "newFolder",
                            "deleteFolder",
                            "renameFolder",
                            "moveFolder",
                            "move",
                            "move",
                            "delete",
                            "next",
                            "merge"
                        ]),
                        rng.below(1 << 30),
                        rng.below(1 << 30)
                    ])
                })
                .collect();
            json!({ "case": "list", "seed": seed, "steps": steps, "backup": backup(&mut rng).to_string(),
                "query": rng.pick(&["", "a", "ACME", " me ", "zzz", "ñ"]) })
        }
        _ => json!({ "case": "badge", "text": format!("{} {}", rng.pick(&NAMES), rng.below(500)) }),
    }
}

fn backup(rng: &mut Rng) -> Value {
    let accounts: Vec<Value> = (0..rng.below(8))
        .map(|_| {
            json!({
                "issuerName": rng.pick(&NAMES), "userName": rng.pick(&NAMES),
                "secret": rng.secret(), "algorithm": rng.pick(&ALGORITHMS),
                "digits": rng.below(12), "timeStep": rng.below(3) * 30,
                "isFavorite": rng.below(3) == 0, "creationTimestamp": rng.below(1_900_000_000),
                "folderData": { "folderId": rng.below(5), "position": rng.below(6) },
            })
        })
        .collect();
    json!({ "accounts": accounts, "folders": [
        { "id": 0, "name": "Otras" }, { "id": 1, "name": "Favoritos" },
        { "id": 2, "name": "Work" }, { "id": 3, "name": "WORK" }, { "id": 4, "name": "Casa" },
    ] })
}

fn describe(account: &Account, folders: &[Folder]) -> String {
    let folder = account.folder_id.and_then(|id| folders.iter().find(|f| f.id == id));
    let kind = json!(account.kind);
    let algorithm = json!(account.algorithm);
    format!(
        "{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
        account.issuer,
        account.name,
        account.secret,
        kind.as_str().unwrap(),
        algorithm.as_str().unwrap(),
        account.digits,
        account.period,
        account.counter,
        account.is_favorite,
        folder.map_or("-", |f| &f.name)
    )
}

fn describe_all(list: &Accounts) -> String {
    let accounts = list.accounts.iter().map(|a| {
        format!("{:X}|{}|{:.3}", a.id.hyphenated(), describe(a, &list.folders), a.created_at)
    });
    let folders = list.folders.iter().map(|f| f.name.clone());
    accounts.chain(folders).collect::<Vec<_>>().join(";")
}

fn run(case: &Value, folder: &std::path::Path) -> String {
    let text = |key: &str| case[key].as_str().unwrap_or_default();
    match text("case") {
        "code" => {
            let mut account = Account::new("", "", text("secret"));
            account.kind = serde_json::from_value(case["kind"].clone()).unwrap();
            account.algorithm = serde_json::from_value(case["algorithm"].clone()).unwrap();
            account.digits = case["digits"].as_i64().unwrap();
            account.period = case["period"].as_i64().unwrap();
            account.counter = case["counter"].as_i64().unwrap();
            let time = case["time"].as_f64().unwrap();
            let left = otp::expires_at(account.period, time) - time;
            let code = otp::code(&account, time).unwrap_or("-".into());
            format!("{code} {left:.3} {}", base32::normalize(text("secret")))
        }
        "link" => match uri::parse(text("text")) {
            Ok(account) => describe(&account, &[]),
            Err(error) => format!("{error:?}").to_lowercase(),
        },
        "backup" => {
            let backup = lastpass::parse(text("text").as_bytes()).unwrap();
            let all = backup.accounts.iter().map(|a| describe(a, &backup.folders));
            format!("{} {}", backup.skipped, all.collect::<Vec<_>>().join(";"))
        }
        "badge" => {
            let badge = brand::badge(text("text"));
            format!("{:06X} {}", badge.background, badge.dark_letter)
        }
        _ => {
            let mut list = Accounts::default();
            for step in case["steps"].as_array().unwrap() {
                let [a, b] = [1, 2].map(|i| step[i].as_u64().unwrap() as usize);
                apply(&mut list, step[0].as_str().unwrap(), a, b, text("backup"));
            }
            let path = folder.join(format!("rust-{}.json", case["seed"]));
            let secrets = list.clone();
            let mut vault = Vault::open(path, NoStore, false);
            vault.change(|saved| *saved = secrets).unwrap();
            let sections = list.sections(text("query"));
            let sections = sections.iter().map(|s| {
                let accounts = s.accounts.iter().map(|a| describe(a, &list.folders));
                let name = match s.kind {
                    SectionKind::Favorites => "favorites".into(),
                    SectionKind::Unfiled => "unfiled".into(),
                    SectionKind::Folder(id) => {
                        list.folders.iter().find(|f| f.id == id).unwrap().name.clone()
                    }
                };
                format!("[{name}] {}", accounts.collect::<Vec<_>>().join(";"))
            });
            sections.collect::<Vec<_>>().join(" ")
        }
    }
}

fn apply(list: &mut Accounts, step: &str, a: usize, b: usize, backup: &str) {
    let account =
        (!list.accounts.is_empty()).then(|| list.accounts[a % list.accounts.len().max(1)].id);
    let folder = (!list.folders.is_empty()).then(|| list.folders[b % list.folders.len().max(1)].id);
    match (step, account, folder) {
        ("add", ..) => {
            let name = format!("{}{}", NAMES[b % NAMES.len()], a % 7);
            list.add(Account::new(NAMES[a % NAMES.len()], &name, "JBSWY3DPEHPK3PXP"));
        }
        ("newFolder", ..) => {
            list.add_folder(NAMES[a % NAMES.len()]);
        }
        ("merge", ..) => {
            list.merge(lastpass::parse(backup.as_bytes()).unwrap());
        }
        ("favorite", Some(id), _) => list.toggle_favorite(id),
        ("folder", Some(id), _) => list.set_folder(id, folder),
        ("next", Some(id), _) => list.next_code(id),
        ("delete", Some(id), _) => list.delete(id),
        ("move", Some(id), _) => list.move_account(id, b % 9),
        ("deleteFolder", _, Some(id)) => list.delete_folder(id),
        ("renameFolder", _, Some(id)) => list.rename_folder(id, NAMES[a % NAMES.len()]),
        ("moveFolder", _, Some(id)) => list.move_folder(id, a % 5),
        _ => {}
    }
}

struct NoStore;

impl SecretStore for NoStore {
    fn load(&self) -> Result<Secrets, String> {
        Err("not used".into())
    }
    fn save(&self, _: &Secrets) -> Result<(), String> {
        Err("not used".into())
    }
    fn delete(&self) -> Result<(), String> {
        Ok(())
    }
}

fn main() {
    let arguments: Vec<String> = std::env::args().collect();
    let folder = PathBuf::from(&arguments[2]);
    match arguments[1].as_str() {
        "inputs" => (0..arguments[2].parse().unwrap()).for_each(|seed| println!("{}", case(seed))),
        "run" => std::io::stdin().lock().lines().for_each(|line| {
            println!("{}", run(&serde_json::from_str(&line.unwrap()).unwrap(), &folder));
        }),
        // Prints every vault of one author: `read DIR rust` or `read DIR swift`.
        "read" => {
            let author = &arguments[3];
            let mut paths: Vec<PathBuf> =
                folder.read_dir().unwrap().map(|entry| entry.unwrap().path()).collect();
            paths.retain(|p| p.file_name().unwrap().to_string_lossy().starts_with(author.as_str()));
            paths.sort();
            for path in paths {
                let vault = Vault::open(path, NoStore, false);
                assert_eq!(vault.problem(), None);
                println!("{}", describe_all(vault.accounts()));
            }
        }
        other => panic!("unknown mode {other}"),
    }
}
