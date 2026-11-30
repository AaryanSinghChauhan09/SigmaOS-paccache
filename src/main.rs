use std::env; use std::fs; use std::path::PathBuf;
fn state_path() -> PathBuf { dirs::state_dir().map(|p| p.join("sigmaos/paccache.json")).unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/paccache.json")) }
fn load() -> sigmaos_paccache::CacheConfig {
    let path = state_path();
    if path.exists() { sigmaos_paccache::CacheConfig::from_json(&fs::read_to_string(&path).unwrap()).unwrap_or_else(|_| sigmaos_paccache::CacheConfig::new()) }
    else { sigmaos_paccache::CacheConfig::new() }
}
fn save(cfg: &sigmaos_paccache::CacheConfig) -> Result<(), Box<dyn std::error::Error>> {
    let path = state_path();
    if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
    fs::write(&path, cfg.to_json()?)?;
    Ok(())
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() { eprintln!("usage: sigmaos-paccache <command>\ncommands: add list remove clear path"); return Ok(()); }
    match args[0].as_str() {
        "add" => {
            if args.len() < 5 { return Err("usage: sigmaos-paccache add <name> <version> <size> <path>".into()); }
            let mut cfg = load();
            cfg.add_package(sigmaos_paccache::CachedPackage { name: args[1].clone(), version: args[2].clone(), size: args[3].parse()?, path: args[4].clone() })?;
            save(&cfg)?;
            println!("package '{}' added", args[1]);
        }
        "list" => { for pkg in load().list_packages() { println!("{} {} ({} bytes)", pkg.name, pkg.version, pkg.size); } }
        "remove" => {
            if args.len() != 2 { return Err("usage: sigmaos-paccache remove <name>".into()); }
            let mut cfg = load();
            cfg.packages.remove(&args[1]);
            save(&cfg)?;
            println!("package '{}' removed", args[1]);
        }
        "clear" => { let cfg = sigmaos_paccache::CacheConfig::new(); save(&cfg)?; println!("cache cleared"); }
        "path" => println!("{}", state_path().display()),
        _ => return Err(format!("unknown command: {}", args[0]).into()),
    }
    Ok(())
}
