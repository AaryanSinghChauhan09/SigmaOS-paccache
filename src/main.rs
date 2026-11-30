use sigmaos_paccache::{CacheManager, CachedPackage};
use std::path::PathBuf;
use std::process;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <command> [args]", args[0]);
        eprintln!("Commands:");
        eprintln!("  add <name> <version> <size> <path> - Add package to cache");
        eprintln!("  remove <name> <version> - Remove package from cache");
        eprintln!("  get <name> <version> - Get package info");
        eprintln!("  list - List all cached packages");
        eprintln!("  list-by-name <name> - List packages by name");
        eprintln!("  record-access <name> <version> - Record package access");
        eprintln!("  stats - Show cache statistics");
        eprintln!("  cleanup-stale - Clean up stale packages");
        eprintln!("  cleanup-threshold - Clean up to threshold");
        eprintln!("  set-max-size <gb> - Set maximum cache size");
        eprintln!("  set-threshold <percent> - Set cleanup threshold");
        eprintln!("  enable-auto-cleanup - Enable auto cleanup");
        eprintln!("  disable-auto-cleanup - Disable auto cleanup");
        eprintln!("  clear - Clear entire cache");
        eprintln!("  path - Show cache path");
        process::exit(1);
    }

    let cache_path = dirs::state_dir()
        .map(|p| p.join("sigmaos/paccache.json"))
        .unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/paccache.json"));

    let mut manager = match CacheManager::new(cache_path) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("Failed to initialize cache manager: {}", e);
            process::exit(1);
        }
    };

    let result = match args[1].as_str() {
        "add" => {
            if args.len() < 6 {
                eprintln!("Usage: {} add <name> <version> <size> <path>", args[0]);
                process::exit(1);
            }
            let size: u64 = args[4].parse().unwrap_or(0);
            let pkg = CachedPackage::new(args[2].clone(), args[3].clone(), size, args[5].clone());
            manager.add_package(pkg)?;
            manager.save()?;
            println!("Package '{}' version '{}' added to cache", args[2], args[3]);
            Ok(())
        }
        "remove" => {
            if args.len() < 4 {
                eprintln!("Usage: {} remove <name> <version>", args[0]);
                process::exit(1);
            }
            let removed = manager.remove_package(&args[2], &args[3])?;
            if removed {
                manager.save()?;
                println!("Package removed from cache");
            } else {
                eprintln!("Package not found");
                process::exit(1);
            }
            Ok(())
        }
        "get" => {
            if args.len() < 4 {
                eprintln!("Usage: {} get <name> <version>", args[0]);
                process::exit(1);
            }
            match manager.get_package(&args[2], &args[3]) {
                Some(pkg) => {
                    println!("Package: {}", pkg.name);
                    println!("  Version: {}", pkg.version);
                    println!("  Size: {} bytes", pkg.size);
                    println!("  Path: {}", pkg.path);
                    println!("  Cached at: {}", pkg.cached_at);
                    println!("  Access count: {}", pkg.access_count);
                    if let Some(last) = pkg.last_accessed {
                        println!("  Last accessed: {}", last);
                    }
                    Ok(())
                }
                None => {
                    eprintln!("Package not found");
                    process::exit(1);
                }
            }
        }
        "list" => {
            let packages = manager.list_packages();
            println!("Cached Packages: {}", packages.len());
            for pkg in packages {
                println!(
                    "  {} {} - {} bytes - {} accesses",
                    pkg.name, pkg.version, pkg.size, pkg.access_count
                );
            }
            Ok(())
        }
        "list-by-name" => {
            if args.len() < 3 {
                eprintln!("Usage: {} list-by-name <name>", args[0]);
                process::exit(1);
            }
            let packages = manager.list_packages_by_name(&args[2]);
            println!("Packages named '{}': {}", args[2], packages.len());
            for pkg in packages {
                println!(
                    "  {} - {} bytes - {} accesses",
                    pkg.version, pkg.size, pkg.access_count
                );
            }
            Ok(())
        }
        "record-access" => {
            if args.len() < 4 {
                eprintln!("Usage: {} record-access <name> <version>", args[0]);
                process::exit(1);
            }
            let recorded = manager.record_access(&args[2], &args[3])?;
            if recorded {
                manager.save()?;
                println!("Access recorded");
            } else {
                eprintln!("Package not found");
                process::exit(1);
            }
            Ok(())
        }
        "stats" => {
            let stats = manager.stats();
            println!("Cache Statistics:");
            println!("  Total packages: {}", stats.total_packages);
            println!("  Total size: {} bytes", stats.total_size_bytes);
            println!("  Max size: {} bytes", stats.max_size_bytes);
            println!("  Usage: {}%", stats.usage_percent);
            println!("  Is full: {}", stats.is_full);
            println!("  Stale packages: {}", stats.stale_packages);
            Ok(())
        }
        "cleanup-stale" => {
            let removed = manager.cleanup_stale()?;
            manager.save()?;
            println!("Removed {} stale packages", removed);
            Ok(())
        }
        "cleanup-threshold" => {
            let removed = manager.cleanup_to_threshold()?;
            manager.save()?;
            println!("Removed {} packages to reach threshold", removed);
            Ok(())
        }
        "set-max-size" => {
            if args.len() < 3 {
                eprintln!("Usage: {} set-max-size <gb>", args[0]);
                process::exit(1);
            }
            let size_gb: u64 = args[2].parse().unwrap_or(10);
            manager.set_max_size(size_gb);
            manager.save()?;
            println!("Max cache size set to {} GB", size_gb);
            Ok(())
        }
        "set-threshold" => {
            if args.len() < 3 {
                eprintln!("Usage: {} set-threshold <percent>", args[0]);
                process::exit(1);
            }
            let percent: u8 = args[2].parse().unwrap_or(80);
            manager.set_cleanup_threshold(percent);
            manager.save()?;
            println!("Cleanup threshold set to {}%", percent);
            Ok(())
        }
        "enable-auto-cleanup" => {
            manager.enable_auto_cleanup();
            manager.save()?;
            println!("Auto cleanup enabled");
            Ok(())
        }
        "disable-auto-cleanup" => {
            manager.disable_auto_cleanup();
            manager.save()?;
            println!("Auto cleanup disabled");
            Ok(())
        }
        "clear" => {
            manager.config.packages.clear();
            manager.save()?;
            println!("Cache cleared");
            Ok(())
        }
        "path" => {
            println!("{}", manager.cache_path.display());
            Ok(())
        }
        _ => {
            eprintln!("Unknown command: {}", args[1]);
            process::exit(1);
        }
    };

    result
}
