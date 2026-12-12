use salvage_probe::{FingerprintStore, probe};
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let database = args
        .next()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("salvage.db"));
    if args.next().is_some() {
        return Err("usage: salvage-probe [database-path]".into());
    }
    let fingerprint = probe()?;
    FingerprintStore::open(database)?.save(&fingerprint)?;
    println!("{fingerprint:#?}");
    Ok(())
}
