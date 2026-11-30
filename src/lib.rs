//! SigmaOS swap manager for swap device and swappiness management.

#![forbid(unsafe_code)]

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use thiserror::Error;

/// Errors that can occur in swap management.
#[derive(Debug, Error)]
pub enum SwapError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("Invalid swap configuration: {0}")]
    InvalidConfig(String),
    #[error("Swap device not found: {0}")]
    DeviceNotFound(String),
}

/// Swap device type.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SwapDeviceType {
    Partition,
    File,
    Zram,
    Zswap,
}

/// Swap device status.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SwapDeviceStatus {
    Active,
    Inactive,
    Disabled,
}

/// Swap device configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwapDevice {
    pub id: String,
    pub path: String,
    pub device_type: SwapDeviceType,
    pub size_bytes: u64,
    pub priority: i32,
    pub status: SwapDeviceStatus,
    pub used_bytes: u64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl SwapDevice {
    /// Creates a new swap device.
    pub fn new(path: String, device_type: SwapDeviceType, size_bytes: u64) -> Self {
        let now = Utc::now();
        Self {
            id: format!("swap-{}", now.timestamp()),
            path,
            device_type,
            size_bytes,
            priority: 0,
            status: SwapDeviceStatus::Inactive,
            used_bytes: 0,
            created_at: now,
            updated_at: now,
        }
    }

    /// Sets the priority.
    pub fn set_priority(&mut self, priority: i32) {
        self.priority = priority;
        self.updated_at = Utc::now();
    }

    /// Sets the status.
    pub fn set_status(&mut self, status: SwapDeviceStatus) {
        self.status = status;
        self.updated_at = Utc::now();
    }

    /// Sets the used bytes.
    pub fn set_used_bytes(&mut self, used: u64) {
        self.used_bytes = used;
        self.updated_at = Utc::now();
    }

    /// Checks if device is active.
    pub fn is_active(&self) -> bool {
        self.status == SwapDeviceStatus::Active
    }

    /// Checks if device is disabled.
    pub fn is_disabled(&self) -> bool {
        self.status == SwapDeviceStatus::Disabled
    }

    /// Gets usage percentage.
    pub fn usage_percent(&self) -> f64 {
        if self.size_bytes == 0 {
            0.0
        } else {
            (self.used_bytes as f64 / self.size_bytes as f64) * 100.0
        }
    }
}

/// Swap statistics.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwapStats {
    pub total_bytes: u64,
    pub used_bytes: u64,
    pub free_bytes: u64,
    pub usage_percent: f64,
    pub swappiness: u8,
    pub timestamp: DateTime<Utc>,
}

/// Swap configuration state.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwapConfigState {
    pub devices: HashMap<String, SwapDevice>,
    pub swappiness: u8,
    pub vfs_cache_pressure: u8,
    pub page_clustering: u8,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl SwapConfigState {
    /// Creates a new swap configuration state.
    pub fn new() -> Self {
        let now = Utc::now();
        Self {
            devices: HashMap::new(),
            swappiness: 60,
            vfs_cache_pressure: 100,
            page_clustering: 3,
            created_at: now,
            updated_at: now,
        }
    }

    /// Sets swappiness.
    pub fn set_swappiness(&mut self, swappiness: u8) {
        self.swappiness = swappiness;
        self.updated_at = Utc::now();
    }

    /// Sets VFS cache pressure.
    pub fn set_vfs_cache_pressure(&mut self, pressure: u8) {
        self.vfs_cache_pressure = pressure;
        self.updated_at = Utc::now();
    }

    /// Sets page clustering.
    pub fn set_page_clustering(&mut self, clustering: u8) {
        self.page_clustering = clustering;
        self.updated_at = Utc::now();
    }
}

impl Default for SwapConfigState {
    fn default() -> Self {
        Self::new()
    }
}

/// Swap manager for swap device and swappiness management.
pub struct SwapManager {
    pub state: SwapConfigState,
    pub state_path: PathBuf,
}

impl SwapManager {
    /// Creates a new swap manager.
    pub fn new(state_path: PathBuf) -> Result<Self, SwapError> {
        let state = if state_path.exists() {
            let content = fs::read_to_string(&state_path)?;
            serde_json::from_str(&content)?
        } else {
            SwapConfigState::new()
        };

        Ok(Self {
            state,
            state_path,
        })
    }

    /// Saves the current state.
    pub fn save(&self) -> Result<(), SwapError> {
        if let Some(parent) = self.state_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(&self.state)?;
        fs::write(&self.state_path, json)?;
        Ok(())
    }

    /// Adds a swap device.
    pub fn add_device(&mut self, device: SwapDevice) -> Result<(), SwapError> {
        self.state.devices.insert(device.id.clone(), device);
        self.state.updated_at = Utc::now();
        Ok(())
    }

    /// Removes a swap device.
    pub fn remove_device(&mut self, device_id: &str) -> Result<bool, SwapError> {
        let removed = self.state.devices.remove(device_id).is_some();
        if removed {
            self.state.updated_at = Utc::now();
        }
        Ok(removed)
    }

    /// Gets a swap device by ID.
    pub fn get_device(&self, device_id: &str) -> Option<&SwapDevice> {
        self.state.devices.get(device_id)
    }

    /// Gets a mutable swap device by ID.
    pub fn get_device_mut(&mut self, device_id: &str) -> Option<&mut SwapDevice> {
        self.state.devices.get_mut(device_id)
    }

    /// Lists all swap devices.
    pub fn list_devices(&self) -> Vec<&SwapDevice> {
        self.state.devices.values().collect()
    }

    /// Lists active swap devices.
    pub fn list_active_devices(&self) -> Vec<&SwapDevice> {
        self.state
            .devices
            .values()
            .filter(|d| d.is_active())
            .collect()
    }

    /// Sets swappiness.
    pub fn set_swappiness(&mut self, swappiness: u8) -> Result<(), SwapError> {
        if swappiness > 200 {
            return Err(SwapError::InvalidConfig("swappiness must be 0-200".into()));
        }
        self.state.set_swappiness(swappiness);
        Ok(())
    }

    /// Sets VFS cache pressure.
    pub fn set_vfs_cache_pressure(&mut self, pressure: u8) -> Result<(), SwapError> {
        if pressure > 200 {
            return Err(SwapError::InvalidConfig("vfs_cache_pressure must be 0-200".into()));
        }
        self.state.set_vfs_cache_pressure(pressure);
        Ok(())
    }

    /// Sets page clustering.
    pub fn set_page_clustering(&mut self, clustering: u8) -> Result<(), SwapError> {
        if clustering > 15 {
            return Err(SwapError::InvalidConfig("page_clustering must be 0-15".into()));
        }
        self.state.set_page_clustering(clustering);
        Ok(())
    }

    /// Enables a swap device.
    pub fn enable_device(&mut self, device_id: &str) -> Result<(), SwapError> {
        if let Some(device) = self.state.devices.get_mut(device_id) {
            device.set_status(SwapDeviceStatus::Active);
            self.state.updated_at = Utc::now();
            Ok(())
        } else {
            Err(SwapError::DeviceNotFound(device_id.to_string()))
        }
    }

    /// Disables a swap device.
    pub fn disable_device(&mut self, device_id: &str) -> Result<(), SwapError> {
        if let Some(device) = self.state.devices.get_mut(device_id) {
            device.set_status(SwapDeviceStatus::Disabled);
            self.state.updated_at = Utc::now();
            Ok(())
        } else {
            Err(SwapError::DeviceNotFound(device_id.to_string()))
        }
    }

    /// Gets swap statistics.
    pub fn get_stats(&self) -> SwapStats {
        let total_bytes: u64 = self.state.devices.values()
            .filter(|d| d.is_active())
            .map(|d| d.size_bytes)
            .sum();
        let used_bytes: u64 = self.state.devices.values()
            .filter(|d| d.is_active())
            .map(|d| d.used_bytes)
            .sum();
        let free_bytes = total_bytes.saturating_sub(used_bytes);
        let usage_percent = if total_bytes == 0 {
            0.0
        } else {
            (used_bytes as f64 / total_bytes as f64) * 100.0
        };

        SwapStats {
            total_bytes,
            used_bytes,
            free_bytes,
            usage_percent,
            swappiness: self.state.swappiness,
            timestamp: Utc::now(),
        }
    }

    /// Detects swap devices (simulated).
    pub fn detect_devices(&mut self) -> Result<Vec<SwapDevice>, SwapError> {
        // Simulate device detection
        let devices = vec![
            SwapDevice::new("/swapfile".to_string(), SwapDeviceType::File, 8 * 1024 * 1024 * 1024),
            SwapDevice::new("/dev/zram0".to_string(), SwapDeviceType::Zram, 4 * 1024 * 1024 * 1024),
        ];
        Ok(devices)
    }

    /// Optimizes swap configuration.
    pub fn optimize(&mut self) -> Result<(), SwapError> {
        // Set recommended swappiness for desktop
        self.state.set_swappiness(60);
        // Set recommended VFS cache pressure
        self.state.set_vfs_cache_pressure(100);
        // Set recommended page clustering
        self.state.set_page_clustering(3);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_swap_device_creation() {
        let device = SwapDevice::new(
            "/swapfile".to_string(),
            SwapDeviceType::File,
            8 * 1024 * 1024 * 1024,
        );
        assert_eq!(device.path, "/swapfile");
        assert_eq!(device.device_type, SwapDeviceType::File);
        assert!(!device.is_active());
        assert!(!device.is_disabled());
    }

    #[test]
    fn test_swap_device_settings() {
        let mut device = SwapDevice::new(
            "/swapfile".to_string(),
            SwapDeviceType::File,
            8 * 1024 * 1024 * 1024,
        );
        device.set_priority(-2);
        device.set_used_bytes(4 * 1024 * 1024 * 1024);
        device.set_status(SwapDeviceStatus::Active);

        assert_eq!(device.priority, -2);
        assert_eq!(device.used_bytes, 4 * 1024 * 1024 * 1024);
        assert!(device.is_active());
        assert_eq!(device.usage_percent(), 50.0);
    }

    #[test]
    fn test_swap_config_state_creation() {
        let state = SwapConfigState::new();
        assert_eq!(state.swappiness, 60);
        assert_eq!(state.vfs_cache_pressure, 100);
        assert_eq!(state.page_clustering, 3);
        assert_eq!(state.devices.len(), 0);
    }

    #[test]
    fn test_swap_manager_creation() {
        let temp_dir = tempdir().unwrap();
        let state_path = temp_dir.path().join("swap.json");
        let manager = SwapManager::new(state_path).unwrap();
        assert_eq!(manager.state.devices.len(), 0);
    }

    #[test]
    fn test_add_device() {
        let temp_dir = tempdir().unwrap();
        let state_path = temp_dir.path().join("swap.json");
        let mut manager = SwapManager::new(state_path).unwrap();

        let device = SwapDevice::new(
            "/swapfile".to_string(),
            SwapDeviceType::File,
            8 * 1024 * 1024 * 1024,
        );
        let device_id = device.id.clone();
        manager.add_device(device).unwrap();

        assert_eq!(manager.state.devices.len(), 1);
        assert!(manager.get_device(&device_id).is_some());
    }

    #[test]
    fn test_remove_device() {
        let temp_dir = tempdir().unwrap();
        let state_path = temp_dir.path().join("swap.json");
        let mut manager = SwapManager::new(state_path).unwrap();

        let device = SwapDevice::new(
            "/swapfile".to_string(),
            SwapDeviceType::File,
            8 * 1024 * 1024 * 1024,
        );
        let device_id = device.id.clone();
        manager.add_device(device).unwrap();
        assert_eq!(manager.state.devices.len(), 1);

        let removed = manager.remove_device(&device_id).unwrap();
        assert!(removed);
        assert_eq!(manager.state.devices.len(), 0);
    }

    #[test]
    fn test_set_swappiness() {
        let temp_dir = tempdir().unwrap();
        let state_path = temp_dir.path().join("swap.json");
        let mut manager = SwapManager::new(state_path).unwrap();

        manager.set_swappiness(80).unwrap();
        assert_eq!(manager.state.swappiness, 80);

        // Test invalid swappiness
        assert!(manager.set_swappiness(250).is_err());
    }

    #[test]
    fn test_enable_disable_device() {
        let temp_dir = tempdir().unwrap();
        let state_path = temp_dir.path().join("swap.json");
        let mut manager = SwapManager::new(state_path).unwrap();

        let device = SwapDevice::new(
            "/swapfile".to_string(),
            SwapDeviceType::File,
            8 * 1024 * 1024 * 1024,
        );
        let device_id = device.id.clone();
        manager.add_device(device).unwrap();

        manager.enable_device(&device_id).unwrap();
        assert!(manager.get_device(&device_id).unwrap().is_active());

        manager.disable_device(&device_id).unwrap();
        assert!(manager.get_device(&device_id).unwrap().is_disabled());
    }

    #[test]
    fn test_get_stats() {
        let temp_dir = tempdir().unwrap();
        let state_path = temp_dir.path().join("swap.json");
        let mut manager = SwapManager::new(state_path).unwrap();

        let mut device1 = SwapDevice::new(
            "/swapfile".to_string(),
            SwapDeviceType::File,
            8 * 1024 * 1024 * 1024,
        );
        device1.set_status(SwapDeviceStatus::Active);
        device1.set_used_bytes(4 * 1024 * 1024 * 1024);
        manager.add_device(device1).unwrap();

        let stats = manager.get_stats();
        assert_eq!(stats.total_bytes, 8 * 1024 * 1024 * 1024);
        assert_eq!(stats.used_bytes, 4 * 1024 * 1024 * 1024);
        assert_eq!(stats.free_bytes, 4 * 1024 * 1024 * 1024);
        assert_eq!(stats.usage_percent, 50.0);
    }

    #[test]
    fn test_detect_devices() {
        let temp_dir = tempdir().unwrap();
        let state_path = temp_dir.path().join("swap.json");
        let mut manager = SwapManager::new(state_path).unwrap();

        let devices = manager.detect_devices().unwrap();
        assert_eq!(devices.len(), 2);
    }

    #[test]
    fn test_optimize() {
        let temp_dir = tempdir().unwrap();
        let state_path = temp_dir.path().join("swap.json");
        let mut manager = SwapManager::new(state_path).unwrap();

        manager.optimize().unwrap();
        assert_eq!(manager.state.swappiness, 60);
        assert_eq!(manager.state.vfs_cache_pressure, 100);
        assert_eq!(manager.state.page_clustering, 3);
    }
}
