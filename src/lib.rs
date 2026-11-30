//! SigmaOS package cache manager for efficient package caching and cleanup.

#![forbid(unsafe_code)]

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use thiserror::Error;

/// Errors that can occur in package cache operations.
#[derive(Debug, Error)]
pub enum CacheError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("Package not found: {0}")]
    PackageNotFound(String),
    #[error("Invalid package: {0}")]
    InvalidPackage(String),
    #[error("Cache full: {0}")]
    CacheFull(String),
}

/// Package cache entry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CachedPackage {
    pub name: String,
    pub version: String,
    pub size: u64,
    pub path: String,
    pub checksum: Option<String>,
    pub cached_at: DateTime<Utc>,
    pub last_accessed: Option<DateTime<Utc>>,
    pub access_count: u64,
}

impl CachedPackage {
    /// Creates a new cached package.
    pub fn new(name: String, version: String, size: u64, path: String) -> Self {
        Self {
            name,
            version,
            size,
            path,
            checksum: None,
            cached_at: Utc::now(),
            last_accessed: None,
            access_count: 0,
        }
    }

    /// Sets the checksum.
    pub fn set_checksum(&mut self, checksum: String) {
        self.checksum = Some(checksum);
    }

    /// Records an access.
    pub fn record_access(&mut self) {
        self.last_accessed = Some(Utc::now());
        self.access_count += 1;
    }

    /// Checks if package is stale (not accessed in 30 days).
    pub fn is_stale(&self) -> bool {
        if let Some(last) = self.last_accessed {
            let now = Utc::now();
            let duration = now.signed_duration_since(last);
            duration.num_days() > 30
        } else {
            let now = Utc::now();
            let duration = now.signed_duration_since(self.cached_at);
            duration.num_days() > 30
        }
    }
}

/// Package cache configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheConfig {
    pub max_size_gb: u64,
    pub packages: HashMap<String, CachedPackage>,
    pub cleanup_threshold_percent: u8,
    pub auto_cleanup: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl CacheConfig {
    /// Creates a new cache configuration.
    pub fn new() -> Self {
        let now = Utc::now();
        Self {
            max_size_gb: 10,
            packages: HashMap::new(),
            cleanup_threshold_percent: 80,
            auto_cleanup: true,
            created_at: now,
            updated_at: now,
        }
    }

    /// Adds a package to the cache.
    pub fn add_package(&mut self, pkg: CachedPackage) -> Result<(), CacheError> {
        if pkg.name.is_empty() {
            return Err(CacheError::InvalidPackage("name cannot be empty".into()));
        }
        if pkg.version.is_empty() {
            return Err(CacheError::InvalidPackage("version cannot be empty".into()));
        }

        let key = format!("{}:{}", pkg.name, pkg.version);
        self.packages.insert(key, pkg);
        self.updated_at = Utc::now();
        Ok(())
    }

    /// Removes a package from the cache.
    pub fn remove_package(&mut self, name: &str, version: &str) -> Result<bool, CacheError> {
        let key = format!("{}:{}", name, version);
        let removed = self.packages.remove(&key).is_some();
        if removed {
            self.updated_at = Utc::now();
        }
        Ok(removed)
    }

    /// Gets a package from the cache.
    pub fn get_package(&self, name: &str, version: &str) -> Option<&CachedPackage> {
        let key = format!("{}:{}", name, version);
        self.packages.get(&key)
    }

    /// Gets a mutable package from the cache.
    pub fn get_package_mut(&mut self, name: &str, version: &str) -> Option<&mut CachedPackage> {
        let key = format!("{}:{}", name, version);
        self.packages.get_mut(&key)
    }

    /// Lists all cached packages.
    pub fn list_packages(&self) -> Vec<&CachedPackage> {
        self.packages.values().collect()
    }

    /// Lists packages by name.
    pub fn list_packages_by_name(&self, name: &str) -> Vec<&CachedPackage> {
        self.packages.values().filter(|p| p.name == name).collect()
    }

    /// Calculates total cache size.
    pub fn total_size(&self) -> u64 {
        self.packages.values().map(|p| p.size).sum()
    }

    /// Calculates cache usage percentage.
    pub fn usage_percent(&self) -> u8 {
        let max_bytes = self.max_size_gb * 1024 * 1024 * 1024;
        let used_bytes = self.total_size();
        if max_bytes == 0 {
            return 0;
        }
        ((used_bytes * 100) / max_bytes) as u8
    }

    /// Checks if cache is full.
    pub fn is_full(&self) -> bool {
        self.usage_percent() >= self.cleanup_threshold_percent
    }

    /// Finds stale packages for cleanup.
    pub fn find_stale_packages(&self) -> Vec<&CachedPackage> {
        self.packages.values().filter(|p| p.is_stale()).collect()
    }

    /// Finds least recently used packages.
    pub fn find_lru_packages(&self, count: usize) -> Vec<&CachedPackage> {
        let mut packages: Vec<&CachedPackage> = self.packages.values().collect();
        packages.sort_by_key(|p| p.last_accessed.unwrap_or(p.cached_at));
        packages.into_iter().take(count).collect()
    }

    /// Removes stale packages.
    pub fn cleanup_stale(&mut self) -> Result<usize, CacheError> {
        let stale_keys: Vec<String> = self
            .packages
            .iter()
            .filter(|(_, p)| p.is_stale())
            .map(|(k, _)| k.clone())
            .collect();

        let count = stale_keys.len();
        for key in stale_keys {
            self.packages.remove(&key);
        }

        if count > 0 {
            self.updated_at = Utc::now();
        }
        Ok(count)
    }

    /// Removes packages to free up space until usage is below threshold.
    pub fn cleanup_to_threshold(&mut self) -> Result<usize, CacheError> {
        let mut removed = 0;
        while self.is_full() {
            let lru = self.find_lru_packages(1);
            if lru.is_empty() {
                break;
            }
            let package = lru[0];
            let key = format!("{}:{}", package.name, package.version);
            if self.packages.remove(&key).is_some() {
                removed += 1;
            } else {
                break;
            }
        }

        if removed > 0 {
            self.updated_at = Utc::now();
        }
        Ok(removed)
    }

    /// Sets the maximum cache size.
    pub fn set_max_size(&mut self, max_size_gb: u64) {
        self.max_size_gb = max_size_gb;
        self.updated_at = Utc::now();
    }

    /// Sets the cleanup threshold percentage.
    pub fn set_cleanup_threshold(&mut self, percent: u8) {
        self.cleanup_threshold_percent = percent.min(100);
        self.updated_at = Utc::now();
    }

    /// Enables auto cleanup.
    pub fn enable_auto_cleanup(&mut self) {
        self.auto_cleanup = true;
        self.updated_at = Utc::now();
    }

    /// Disables auto cleanup.
    pub fn disable_auto_cleanup(&mut self) {
        self.auto_cleanup = false;
        self.updated_at = Utc::now();
    }
}

impl Default for CacheConfig {
    fn default() -> Self {
        Self::new()
    }
}

/// Package cache manager.
pub struct CacheManager {
    pub config: CacheConfig,
    pub cache_path: PathBuf,
}

impl CacheManager {
    /// Creates a new cache manager.
    pub fn new(cache_path: PathBuf) -> Result<Self, CacheError> {
        let config = if cache_path.exists() {
            let content = fs::read_to_string(&cache_path)?;
            serde_json::from_str(&content)?
        } else {
            CacheConfig::new()
        };

        Ok(Self { config, cache_path })
    }

    /// Saves the current configuration.
    pub fn save(&self) -> Result<(), CacheError> {
        if let Some(parent) = self.cache_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(&self.config)?;
        fs::write(&self.cache_path, json)?;
        Ok(())
    }

    /// Adds a package to the cache.
    pub fn add_package(&mut self, pkg: CachedPackage) -> Result<(), CacheError> {
        self.config.add_package(pkg)?;

        // Auto cleanup if enabled and cache is full
        if self.config.auto_cleanup && self.config.is_full() {
            self.config.cleanup_to_threshold()?;
        }

        Ok(())
    }

    /// Removes a package from the cache.
    pub fn remove_package(&mut self, name: &str, version: &str) -> Result<bool, CacheError> {
        self.config.remove_package(name, version)
    }

    /// Gets a package from the cache.
    pub fn get_package(&self, name: &str, version: &str) -> Option<&CachedPackage> {
        self.config.get_package(name, version)
    }

    /// Records access to a package.
    pub fn record_access(&mut self, name: &str, version: &str) -> Result<bool, CacheError> {
        if let Some(pkg) = self.config.get_package_mut(name, version) {
            pkg.record_access();
            self.config.updated_at = Utc::now();
            Ok(true)
        } else {
            Ok(false)
        }
    }

    /// Lists all cached packages.
    pub fn list_packages(&self) -> Vec<&CachedPackage> {
        self.config.list_packages()
    }

    /// Lists packages by name.
    pub fn list_packages_by_name(&self, name: &str) -> Vec<&CachedPackage> {
        self.config.list_packages_by_name(name)
    }

    /// Gets cache statistics.
    pub fn stats(&self) -> CacheStats {
        CacheStats {
            total_packages: self.config.packages.len(),
            total_size_bytes: self.config.total_size(),
            max_size_bytes: self.config.max_size_gb * 1024 * 1024 * 1024,
            usage_percent: self.config.usage_percent(),
            is_full: self.config.is_full(),
            stale_packages: self.config.find_stale_packages().len(),
        }
    }

    /// Cleans up stale packages.
    pub fn cleanup_stale(&mut self) -> Result<usize, CacheError> {
        self.config.cleanup_stale()
    }

    /// Cleans up packages to threshold.
    pub fn cleanup_to_threshold(&mut self) -> Result<usize, CacheError> {
        self.config.cleanup_to_threshold()
    }

    /// Sets the maximum cache size.
    pub fn set_max_size(&mut self, max_size_gb: u64) {
        self.config.set_max_size(max_size_gb);
    }

    /// Sets the cleanup threshold.
    pub fn set_cleanup_threshold(&mut self, percent: u8) {
        self.config.set_cleanup_threshold(percent);
    }

    /// Enables auto cleanup.
    pub fn enable_auto_cleanup(&mut self) {
        self.config.enable_auto_cleanup();
    }

    /// Disables auto cleanup.
    pub fn disable_auto_cleanup(&mut self) {
        self.config.disable_auto_cleanup();
    }
}

/// Cache statistics.
#[derive(Debug, Clone)]
pub struct CacheStats {
    pub total_packages: usize,
    pub total_size_bytes: u64,
    pub max_size_bytes: u64,
    pub usage_percent: u8,
    pub is_full: bool,
    pub stale_packages: usize,
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_cached_package_creation() {
        let pkg = CachedPackage::new(
            "kernel".to_string(),
            "6.0".to_string(),
            1000000,
            "/var/cache/kernel-6.0.tar.gz".to_string(),
        );
        assert_eq!(pkg.name, "kernel");
        assert_eq!(pkg.version, "6.0");
        assert_eq!(pkg.size, 1000000);
        assert_eq!(pkg.access_count, 0);
    }

    #[test]
    fn test_cached_package_access() {
        let mut pkg = CachedPackage::new(
            "kernel".to_string(),
            "6.0".to_string(),
            1000000,
            "/var/cache/kernel-6.0.tar.gz".to_string(),
        );
        pkg.record_access();
        assert_eq!(pkg.access_count, 1);
        assert!(pkg.last_accessed.is_some());
    }

    #[test]
    fn test_cached_package_stale() {
        let mut pkg = CachedPackage::new(
            "kernel".to_string(),
            "6.0".to_string(),
            1000000,
            "/var/cache/kernel-6.0.tar.gz".to_string(),
        );
        // Not stale initially
        assert!(!pkg.is_stale());

        // Manually set last_accessed to 31 days ago
        pkg.last_accessed = Some(Utc::now() - chrono::Duration::days(31));
        assert!(pkg.is_stale());
    }

    #[test]
    fn test_cache_config_creation() {
        let config = CacheConfig::new();
        assert_eq!(config.max_size_gb, 10);
        assert_eq!(config.cleanup_threshold_percent, 80);
        assert!(config.auto_cleanup);
        assert_eq!(config.packages.len(), 0);
    }

    #[test]
    fn test_add_package() {
        let mut config = CacheConfig::new();
        let pkg = CachedPackage::new(
            "kernel".to_string(),
            "6.0".to_string(),
            1000000,
            "/var/cache/kernel-6.0.tar.gz".to_string(),
        );
        config.add_package(pkg).unwrap();
        assert_eq!(config.packages.len(), 1);
    }

    #[test]
    fn test_add_package_validation() {
        let mut config = CacheConfig::new();
        let pkg = CachedPackage::new(
            "".to_string(),
            "6.0".to_string(),
            1000000,
            "/var/cache/kernel-6.0.tar.gz".to_string(),
        );
        assert!(config.add_package(pkg).is_err());
    }

    #[test]
    fn test_remove_package() {
        let mut config = CacheConfig::new();
        let pkg = CachedPackage::new(
            "kernel".to_string(),
            "6.0".to_string(),
            1000000,
            "/var/cache/kernel-6.0.tar.gz".to_string(),
        );
        config.add_package(pkg).unwrap();
        assert_eq!(config.packages.len(), 1);

        let removed = config.remove_package("kernel", "6.0").unwrap();
        assert!(removed);
        assert_eq!(config.packages.len(), 0);
    }

    #[test]
    fn test_total_size() {
        let mut config = CacheConfig::new();
        config
            .add_package(CachedPackage::new(
                "kernel".to_string(),
                "6.0".to_string(),
                1000000,
                "/var/cache/kernel-6.0.tar.gz".to_string(),
            ))
            .unwrap();
        config
            .add_package(CachedPackage::new(
                "gcc".to_string(),
                "12.0".to_string(),
                2000000,
                "/var/cache/gcc-12.0.tar.gz".to_string(),
            ))
            .unwrap();

        assert_eq!(config.total_size(), 3000000);
    }

    #[test]
    fn test_usage_percent() {
        let mut config = CacheConfig::new();
        config.set_max_size(1); // 1 GB
        config
            .add_package(CachedPackage::new(
                "kernel".to_string(),
                "6.0".to_string(),
                1024 * 1024 * 1024, // 1 GB
                "/var/cache/kernel-6.0.tar.gz".to_string(),
            ))
            .unwrap();

        assert_eq!(config.usage_percent(), 100);
        assert!(config.is_full());
    }

    #[test]
    fn test_find_stale_packages() {
        let mut config = CacheConfig::new();
        let mut pkg1 = CachedPackage::new(
            "kernel".to_string(),
            "6.0".to_string(),
            1000000,
            "/var/cache/kernel-6.0.tar.gz".to_string(),
        );
        pkg1.last_accessed = Some(Utc::now() - chrono::Duration::days(31));

        let pkg2 = CachedPackage::new(
            "gcc".to_string(),
            "12.0".to_string(),
            2000000,
            "/var/cache/gcc-12.0.tar.gz".to_string(),
        );

        config.add_package(pkg1).unwrap();
        config.add_package(pkg2).unwrap();

        let stale = config.find_stale_packages();
        assert_eq!(stale.len(), 1);
        assert_eq!(stale[0].name, "kernel");
    }

    #[test]
    fn test_cleanup_stale() {
        let mut config = CacheConfig::new();
        let mut pkg1 = CachedPackage::new(
            "kernel".to_string(),
            "6.0".to_string(),
            1000000,
            "/var/cache/kernel-6.0.tar.gz".to_string(),
        );
        pkg1.last_accessed = Some(Utc::now() - chrono::Duration::days(31));

        let pkg2 = CachedPackage::new(
            "gcc".to_string(),
            "12.0".to_string(),
            2000000,
            "/var/cache/gcc-12.0.tar.gz".to_string(),
        );

        config.add_package(pkg1).unwrap();
        config.add_package(pkg2).unwrap();

        let removed = config.cleanup_stale().unwrap();
        assert_eq!(removed, 1);
        assert_eq!(config.packages.len(), 1);
    }

    #[test]
    fn test_cache_manager_creation() {
        let temp_dir = tempdir().unwrap();
        let cache_path = temp_dir.path().join("cache.json");
        let manager = CacheManager::new(cache_path).unwrap();
        assert_eq!(manager.config.packages.len(), 0);
    }

    #[test]
    fn test_cache_manager_add_package() {
        let temp_dir = tempdir().unwrap();
        let cache_path = temp_dir.path().join("cache.json");
        let mut manager = CacheManager::new(cache_path).unwrap();

        let pkg = CachedPackage::new(
            "kernel".to_string(),
            "6.0".to_string(),
            1000000,
            "/var/cache/kernel-6.0.tar.gz".to_string(),
        );
        manager.add_package(pkg).unwrap();

        assert_eq!(manager.config.packages.len(), 1);
    }

    #[test]
    fn test_cache_manager_stats() {
        let temp_dir = tempdir().unwrap();
        let cache_path = temp_dir.path().join("cache.json");
        let mut manager = CacheManager::new(cache_path).unwrap();

        let pkg = CachedPackage::new(
            "kernel".to_string(),
            "6.0".to_string(),
            1000000,
            "/var/cache/kernel-6.0.tar.gz".to_string(),
        );
        manager.add_package(pkg).unwrap();

        let stats = manager.stats();
        assert_eq!(stats.total_packages, 1);
        assert_eq!(stats.total_size_bytes, 1000000);
    }

    #[test]
    fn test_enable_disable_auto_cleanup() {
        let temp_dir = tempdir().unwrap();
        let cache_path = temp_dir.path().join("cache.json");
        let mut manager = CacheManager::new(cache_path).unwrap();

        assert!(manager.config.auto_cleanup);
        manager.disable_auto_cleanup();
        assert!(!manager.config.auto_cleanup);
        manager.enable_auto_cleanup();
        assert!(manager.config.auto_cleanup);
    }
}
