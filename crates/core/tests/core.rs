//! Rules, with synthetic data only.

use std::cell::RefCell;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::rc::Rc;

use proptest::prelude::*;
use twofa_core::vault::{SaveError, Secrets};
use twofa_core::*;

const SECRET: &str = "JBSWY3DPEHPK3PXP";

fn account(issuer: &str) -> Account {
    Account::new(issuer, "me", SECRET)
}

fn list_of(issuers: &[&str]) -> Accounts {
    let accounts = issuers.iter().map(|issuer| account(issuer)).collect();
    Accounts { accounts, folders: Vec::new() }
}

fn issuers(accounts: &Accounts) -> Vec<&str> {
    accounts.accounts.iter().map(|a| a.issuer.as_str()).collect()
}

// Codes

fn rfc(key: &str, algorithm: Algorithm, time: f64) -> String {
    let mut account = Account::new("t", "t", &base32::encode(key.as_bytes()));
    (account.algorithm, account.digits) = (algorithm, 8);
    otp::code(&account, time).unwrap()
}

#[test]
fn clock_codes_match_rfc_6238() {
    let key = "1234567890".repeat(7);
    let times = [59.0, 1111111109.0, 1111111111.0, 1234567890.0, 2000000000.0, 20000000000.0];
    let expected = [
        (Algorithm::Sha1, 20, "94287082 07081804 14050471 89005924 69279037 65353130"),
        (Algorithm::Sha256, 32, "46119246 68084774 67062674 91819424 90698825 77737706"),
        (Algorithm::Sha512, 64, "90693936 25091201 99943326 93441116 38618901 47863826"),
    ];
    for (algorithm, length, codes) in expected {
        let codes_now = times.map(|time| rfc(&key[..length], algorithm, time));
        assert_eq!(codes_now.join(" "), codes);
    }
}

#[test]
fn counter_codes_match_rfc_4226() {
    let expected = "755224 287082 359152 969429 338314 254676 287922 162583 399871 520489";
    let mut account = Account::new("t", "t", &base32::encode(b"12345678901234567890"));
    account.kind = Kind::Hotp;
    for (counter, code) in expected.split(' ').enumerate() {
        account.counter = counter as i64;
        assert_eq!(otp::code(&account, 0.0).unwrap(), code);
    }
}

#[test]
fn steam_codes_have_five_letters() {
    let mut account = account("Steam");
    account.kind = Kind::Steam;
    let code = otp::code(&account, 59.0).unwrap();
    assert!(code.len() == 5 && code.chars().all(|c| "23456789BCDFGHJKMNPQRTVWXY".contains(c)));
}

#[test]
fn a_code_expires_when_its_period_ends() {
    assert_eq!(otp::expires_at(30, 60.0), 90.0);
    assert_eq!(otp::expires_at(30, 89.5), 90.0);
    assert_eq!(otp::expires_at(0, 5.0), 6.0);
}

#[test]
fn invalid_keys_give_no_code() {
    for secret in ["", "!!!", "1890", "A"] {
        assert!(!base32::is_valid(secret));
        assert_eq!(otp::code(&Account::new("t", "t", secret), 0.0), None);
    }
}

#[test]
fn base32_accepts_what_people_paste() {
    assert_eq!(base32::decode("mzxw 6ytb-oi======").unwrap(), b"foobar");
    assert_eq!(base32::normalize("jbsw\r\ny3dp"), "JBSWY3DP");
}

proptest! {
    #[test]
    fn base32_round_trips(bytes in proptest::collection::vec(any::<u8>(), 1..80)) {
        prop_assert_eq!(base32::decode(&base32::encode(&bytes)).unwrap(), bytes);
    }

    #[test]
    fn any_text_is_safe_to_parse(text in "\\PC{0,60}") {
        let _ = uri::parse(&text);
        let _ = uri::parse(&format!("otpauth://totp/{text}?secret=JBSWY3DP&{text}"));
        let _ = lastpass::parse(text.as_bytes());
        let _ = brand::badge(&text);
    }

    #[test]
    fn moving_keeps_every_account(
        favorites in proptest::collection::vec(any::<bool>(), 1..12),
        from in 0usize..12,
        to in 0usize..15,
    ) {
        let mut list = Accounts::default();
        for (index, favorite) in favorites.iter().enumerate() {
            let mut account = account(&index.to_string());
            account.is_favorite = *favorite;
            list.add(account);
        }
        let before = list.clone();
        list.move_account(list.accounts[from % favorites.len()].id, to);
        prop_assert_eq!(list.accounts.len(), before.accounts.len());
        prop_assert!(before.accounts.iter().all(|a| list.get(a.id) == Some(a)));
        let mut pairs = list.accounts.iter().zip(&before.accounts);
        prop_assert!(pairs.all(|(a, b)| a.is_favorite == b.is_favorite));
    }
}

// Links

#[test]
fn links_fill_every_field() {
    let link = "otpauth://totp/Example%20Co:alice@example.com?secret=jbswy3dpehpk3pxp\
                &issuer=Example%20Co&digits=8&algorithm=SHA256&period=60";
    let account = uri::parse(link).unwrap();
    assert_eq!((&*account.issuer, &*account.name), ("Example Co", "alice@example.com"));
    assert_eq!((account.digits, account.period), (8, 60));
    assert_eq!((account.algorithm, &*account.secret), (Algorithm::Sha256, SECRET));
    let steam = uri::parse(" OTPAUTH://totp/Steam:x?secret=JBSWY3DP&encoder=steam\n").unwrap();
    assert_eq!((steam.kind, steam.digits), (Kind::Steam, 5));
    let hotp = uri::parse("otpauth://hotp/x?secret=JBSWY3DP&counter=7&digits=99&period=-1");
    let hotp = hotp.unwrap();
    assert_eq!((hotp.kind, hotp.counter, hotp.digits, hotp.period), (Kind::Hotp, 7, 6, 30));
}

#[test]
fn percent_signs_are_decoded_once() {
    assert_eq!(uri::parse("otpauth://totp/a%2520b?secret=JBSWY3DP").unwrap().name, "a%20b");
    assert_eq!(uri::parse("otpauth://totp/100%?secret=JBSWY3DP").unwrap().name, "100%");
}

#[test]
fn bad_links_say_why() {
    let error = |link| uri::parse(link).unwrap_err();
    assert_eq!(error("https://example.com"), uri::LinkError::NotOtpauth);
    assert_eq!(error("nothing"), uri::LinkError::NotOtpauth);
    assert_eq!(error("otpauth://push/x?secret=JBSWY3DP"), uri::LinkError::UnsupportedType);
    assert_eq!(error("otpauth://totp/x?issuer=y"), uri::LinkError::MissingSecret);
    assert_eq!(error("otpauth://totp/x?secret=1890"), uri::LinkError::InvalidSecret);
}

// LastPass

const BACKUP: &str = r#"{"accounts":[
  {"issuerName":"B","userName":" bob ","secret":"JBSWY3DPEHPK3PXP","digits":6,"timeStep":30,
   "algorithm":"SHA1","isFavorite":true,"creationTimestamp":1700000000,
   "folderData":{"folderId":7,"position":1}},
  {"originalIssuerName":"A","userName":"al","secret":"JBSWY3DPEHPK3PXP","digits":"8",
   "timeStep":60.0,"folderData":{"folderId":0,"position":0}},
  {"issuerName":"Bad","userName":"x","secret":"!!","folderData":{"folderId":0,"position":2}},
  "broken"
],"folders":[{"id":1,"name":"Favoritos"},{"id":0,"name":"Otras cuentas"},
  {"id":7,"name":"Work"},{"id":"?"}]}"#;

#[test]
fn a_backup_keeps_order_folders_and_favorites() {
    let backup = lastpass::parse(BACKUP.as_bytes()).unwrap();
    let [a, b] = &backup.accounts[..] else { panic!("two accounts") };
    assert_eq!((&*a.issuer, a.digits, a.period, a.folder_id), ("A", 8, 60, None));
    assert_eq!((&*b.name, b.is_favorite, b.created_at), ("bob", true, 721_692_800.0));
    assert_eq!(b.folder_id, Some(backup.folders[0].id));
    assert_eq!((backup.folders.len(), backup.skipped), (1, 2));
    for file in ["nope", "{}", r#"{"accounts":3}"#, "[]"] {
        assert!(lastpass::parse(file.as_bytes()).is_err());
    }
}

#[test]
fn importing_twice_adds_nothing() {
    let mut list = Accounts::default();
    list.add_folder("work");
    let first = list.merge(lastpass::parse(BACKUP.as_bytes()).unwrap());
    assert_eq!((first.added, first.duplicates, first.skipped), (2, 0, 2));
    let second = list.merge(lastpass::parse(BACKUP.as_bytes()).unwrap());
    assert_eq!((second.added, second.duplicates), (0, 2));
    assert_eq!(list.folders.len(), 1);
    assert_eq!(list.accounts[1].folder_id, Some(list.folders[0].id));
}

// List

#[test]
fn sections_follow_favorites_folders_and_search() {
    let mut list = Accounts::default();
    assert!(!list.add_folder("  "));
    list.add_folder("Work");
    list.add_folder("Empty");
    for issuer in ["Fav", "Slack", "Other"] {
        assert!(list.add(account(issuer)));
        assert!(!list.add(account(issuer)));
    }
    list.toggle_favorite(list.accounts[0].id);
    list.set_folder(list.accounts[1].id, Some(list.folders[0].id));
    let kinds: Vec<_> = list.sections("").iter().map(|s| s.kind).collect();
    let [work, empty] = [0, 1].map(|i| SectionKind::Folder(list.folders[i].id));
    assert_eq!(kinds, [SectionKind::Favorites, work, empty, SectionKind::Unfiled]);
    let found = list.sections(" SLA ");
    assert_eq!((found.len(), &*found[0].accounts[0].issuer), (1, "Slack"));

    list.move_folder(list.folders[1].id, 0);
    assert_eq!(list.folders[0].name, "Empty");
    list.rename_folder(list.folders[0].id, " New ");
    list.rename_folder(list.folders[0].id, " ");
    assert_eq!(list.folders[0].name, "New");
    list.delete_folder(list.folders[1].id);
    assert_eq!(list.accounts[1].folder_id, None);
}

#[test]
fn moving_stays_inside_the_section() {
    let mut list = list_of(&["A", "F", "B"]);
    list.toggle_favorite(list.accounts[1].id);
    list.move_account(list.accounts[2].id, 0);
    assert_eq!(issuers(&list), ["B", "F", "A"]);
    list.move_account(list.accounts[0].id, 99);
    assert_eq!(issuers(&list), ["A", "F", "B"]);
}

#[test]
fn other_changes_touch_one_account() {
    let mut list = list_of(&["A", "B"]);
    let id = list.accounts[0].id;
    list.next_code(id);
    assert_eq!((list.accounts[0].counter, list.accounts[1].counter), (1, 0));
    let mut changed = list.accounts[0].clone();
    changed.issuer = String::new();
    list.update(changed);
    assert_eq!((list.accounts[0].title(), list.accounts[0].subtitle()), ("me", ""));
    assert_eq!((list.accounts[1].title(), list.accounts[1].subtitle()), ("B", "me"));
    list.delete(id);
    assert_eq!(issuers(&list), ["B"]);
}

// Vault

#[derive(Default)]
struct Keychain {
    secrets: Secrets,
    fails: bool,
    saves: usize,
}

#[derive(Clone, Default)]
struct Shared(Rc<RefCell<Keychain>>);

impl SecretStore for Shared {
    fn load(&self) -> Result<Secrets, String> {
        let keychain = self.0.borrow();
        if keychain.fails {
            Err("denied".into())
        } else {
            Ok(keychain.secrets.clone())
        }
    }
    fn save(&self, secrets: &Secrets) -> Result<(), String> {
        let mut keychain = self.0.borrow_mut();
        if keychain.fails {
            return Err("denied".into());
        }
        keychain.saves += 1;
        keychain.secrets = secrets.clone();
        Ok(())
    }
    fn delete(&self) -> Result<(), String> {
        self.0.borrow_mut().secrets.clear();
        Ok(())
    }
}

/// A throwaway vault, removed on drop.
struct Place(PathBuf, Shared);

impl Place {
    fn new() -> Self {
        let folder = std::env::temp_dir().join(format!("twofa-core-{}", Uuid::new_v4()));
        Self(folder, Shared::default())
    }
    fn file(&self) -> PathBuf {
        self.0.join("data/vault.json")
    }
    fn open(&self, use_store: bool) -> Vault<Shared> {
        Vault::open(self.file(), self.1.clone(), use_store)
    }
    fn text(&self) -> String {
        fs::read_to_string(self.file()).unwrap()
    }
    fn keychain_fails(&self, fails: bool) {
        self.1 .0.borrow_mut().fails = fails;
    }
    fn in_keychain(&self) -> usize {
        self.1 .0.borrow().secrets.len()
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let _ = fs::set_permissions(self.0.join("data"), fs::Permissions::from_mode(0o700));
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn the_keychain_keeps_secrets_out_of_the_file() {
    let place = Place::new();
    let mut vault = place.open(true);
    vault.change(|list| list.add(account("A"))).unwrap();
    assert!(!place.text().contains(SECRET));
    assert_eq!(fs::metadata(place.file()).unwrap().permissions().mode() & 0o777, 0o600);
    assert_eq!(fs::read_dir(place.0.join("data")).unwrap().count(), 1);
    assert_eq!(place.open(true).accounts(), vault.accounts());

    let saves = place.1 .0.borrow().saves;
    let id = vault.accounts().accounts[0].id;
    vault.change(|list| list.toggle_favorite(id)).unwrap();
    assert_eq!(place.1 .0.borrow().saves, saves, "secrets did not change");
    vault.change(|list| list.delete(id)).unwrap();
    assert_eq!(place.in_keychain(), 0);
}

#[test]
fn secrets_move_between_the_file_and_the_keychain() {
    let place = Place::new();
    let mut vault = place.open(false);
    vault.change(|list| list.add(account("A"))).unwrap();
    assert!(place.text().contains(SECRET));
    vault.set_use_store(true).unwrap();
    assert!(!place.text().contains(SECRET) && place.in_keychain() == 1);
    vault.set_use_store(false).unwrap();
    assert!(place.text().contains(SECRET) && place.in_keychain() == 0);
}

#[test]
fn a_failing_keychain_falls_back_to_the_file() {
    let place = Place::new();
    place.keychain_fails(true);
    let mut vault = place.open(true);
    vault.change(|list| list.add(account("A"))).unwrap();
    assert_eq!(vault.problem(), Some(Problem::KeptInFile));
    assert_eq!(place.open(true).accounts().accounts[0].secret, SECRET);
    place.keychain_fails(false);
    vault.change(|list| list.add(account("B"))).unwrap();
    assert_eq!((vault.problem(), place.in_keychain()), (None, 2));
}

#[test]
fn a_locked_keychain_loses_nothing() {
    let place = Place::new();
    place.open(true).change(|list| list.add(account("A"))).unwrap();
    let file = place.text();
    place.keychain_fails(true);
    let mut vault = place.open(true);
    assert_eq!(vault.problem(), Some(Problem::KeychainLocked));
    assert_eq!(vault.change(|list| list.add(account("B"))), Err(SaveError::Blocked));
    assert_eq!(vault.set_use_store(false), Err(SaveError::Blocked));
    place.keychain_fails(false);
    vault.reload();
    assert_eq!(vault.accounts().accounts[0].secret, SECRET);
    assert_eq!((place.text(), place.in_keychain()), (file, 1));
}

#[test]
fn a_damaged_or_newer_file_is_left_alone() {
    for content in ["{\"version\":1", "{\"version\":2,\"accounts\":[],\"folders\":[]}", ""] {
        let place = Place::new();
        fs::create_dir_all(place.0.join("data")).unwrap();
        fs::write(place.file(), content).unwrap();
        let mut vault = place.open(false);
        assert_eq!(vault.problem(), Some(Problem::Damaged));
        assert_eq!(vault.change(|list| list.add(account("A"))), Err(SaveError::Blocked));
        assert_eq!(place.text(), content);
    }
}

#[test]
fn a_change_that_cannot_be_written_is_undone() {
    let place = Place::new();
    let mut vault = place.open(true);
    vault.change(|list| list.add(account("A"))).unwrap();
    fs::set_permissions(place.0.join("data"), fs::Permissions::from_mode(0o500)).unwrap();
    let id = vault.accounts().accounts[0].id;
    assert!(matches!(vault.change(|list| list.delete(id)), Err(SaveError::Write(_))));
    assert_eq!(vault.accounts().accounts.len(), 1);
    assert!(matches!(vault.set_use_store(false), Err(SaveError::Write(_))));
    assert_eq!(place.in_keychain(), 1);
}

#[test]
fn repeated_identifiers_do_not_mix_accounts() {
    let place = Place::new();
    let mut vault = place.open(false);
    vault.change(|list| list.add(account("A"))).unwrap();
    vault.change(|list| list.add(account("B"))).unwrap();
    let ids: Vec<String> =
        vault.accounts().accounts.iter().map(|a| a.id.to_string().to_uppercase()).collect();
    fs::write(place.file(), place.text().replace(&ids[1], &ids[0])).unwrap();
    let vault = place.open(false);
    assert_eq!(vault.accounts().accounts.len(), 2);
    assert_ne!(vault.accounts().accounts[0].id, vault.accounts().accounts[1].id);
}

// The rest

#[test]
fn badges_are_stable() {
    assert_eq!(brand::badge("My GitHub").background, 0x24292F);
    assert!(brand::badge("Amazon").dark_letter);
    assert_eq!(brand::badge("Acme"), brand::badge("ACME"));
}

#[test]
fn texts_exist_in_both_languages() {
    let table = include_str!("../../../src/lib/texts.json");
    let table: std::collections::HashMap<String, [String; 2]> =
        serde_json::from_str(table).unwrap();
    assert!(table.values().flatten().all(|text| !text.is_empty()));
    assert_eq!(text(Language::Spanish, "save"), "Guardar");
    assert_eq!(text(Language::English, "missing"), "missing");
}

#[test]
fn secrets_never_reach_a_log() {
    assert!(!format!("{:?}", account("A")).contains(SECRET));
}
