//! SigmaOS package cache manager.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug)]
pub enum CacheError { InvalidPackage(String), }
impl fmt::Display for CacheError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self { Self::InvalidPackage(e) => write!(f, "invalid package: {e}"), }
    }
}
impl std::error::Error for CacheError {}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CachedPackage { pub name: String, pub version: String, pub size: u64, pub path: String }

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CacheConfig { pub max_size_gb: u64, pub packages: BTreeMap<String, CachedPackage> }

impl CacheConfig {
    pub fn new() -> Self { Self { max_size_gb: 10, packages: BTreeMap::new() } }
    pub fn add_package(&mut self, pkg: CachedPackage) -> Result<(), CacheError> {
        if pkg.name.is_empty() { return Err(CacheError::InvalidPackage("name empty".into())); }
        self.packages.insert(pkg.name.clone(), pkg);
        Ok(())
    }
    pub fn list_packages(&self) -> Vec<&CachedPackage> { self.packages.values().collect() }
    pub fn total_size(&self) -> u64 { self.packages.values().map(|p| p.size).sum() }
    pub fn to_json(&self) -> Result<String, serde_json::Error> { serde_json::to_string_pretty(self) }
    pub fn from_json(s: &str) -> Result<Self, serde_json::Error> { serde_json::from_str(s) }
}

#[cfg(test)]
mod tests { use super::*; #[test] fn test_add_package() { let mut cfg = CacheConfig::new(); cfg.add_package(CachedPackage { name: "kernel".to_string(), version: "6.0".to_string(), size: 1000000, path: "/var/cache".to_string() }).unwrap(); assert_eq!(cfg.list_packages().len(), 1); } }
