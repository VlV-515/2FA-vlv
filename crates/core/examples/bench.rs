//! Microseconds per call of the main rules. Usage: `bench VAULT LASTPASS_BACKUP`.

use std::hint::black_box;
use std::path::PathBuf;
use std::time::Instant;

use twofa_core::vault::Secrets;
use twofa_core::*;

struct NoStore;

impl SecretStore for NoStore {
    fn load(&self) -> Result<Secrets, String> {
        Ok(Secrets::new())
    }
    fn save(&self, _: &Secrets) -> Result<(), String> {
        Ok(())
    }
    fn delete(&self) -> Result<(), String> {
        Ok(())
    }
}

/// Best of 7 rounds.
fn bench(name: &str, calls: u32, mut call: impl FnMut()) {
    let round = |call: &mut dyn FnMut()| {
        let start = Instant::now();
        (0..calls).for_each(|_| call());
        start.elapsed().as_secs_f64() * 1e6 / f64::from(calls)
    };
    let best = (0..7).map(|_| round(&mut call)).fold(f64::INFINITY, f64::min);
    println!("{name} {best:.2}");
}

fn main() {
    let mut paths = std::env::args().skip(1).map(PathBuf::from);
    let (vault, backup) = (paths.next().expect("vault"), paths.next().expect("backup"));
    let backup = std::fs::read(backup).expect("readable backup");
    let mut vault = Vault::open(vault, NoStore, false);
    let list = vault.accounts().clone();
    bench("codes", 50, || {
        for account in &list.accounts {
            black_box(otp::code(account, 1e9));
        }
    });
    bench("search", 50, || {
        black_box(list.sections("user7").len());
    });
    bench("load", 20, || vault.reload());
    let id = list.accounts[5].id;
    bench("favorite+save", 20, || vault.change(|list| list.toggle_favorite(id)).expect("saved"));
    bench("import", 20, || {
        black_box(lastpass::parse(&backup).expect("valid backup"));
    });
}
