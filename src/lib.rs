//! SigmaOS swap manager.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug)]
pub enum SwapError { InvalidSwap(String), }
impl fmt::Display for SwapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self { Self::InvalidSwap(e) => write!(f, "invalid swap: {e}"), }
    }
}
impl std::error::Error for SwapError {}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SwapDevice { pub id: String, pub path: String, pub size_gb: u64, pub priority: i32 }

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SwapConfig { pub swappiness: u8, pub devices: BTreeMap<String, SwapDevice> }

impl SwapConfig {
    pub fn new() -> Self { Self { swappiness: 60, devices: BTreeMap::new() } }
    pub fn add_device(&mut self, device: SwapDevice) -> Result<(), SwapError> {
        if device.path.is_empty() { return Err(SwapError::InvalidSwap("path empty".into())); }
        self.devices.insert(device.id.clone(), device);
        Ok(())
    }
    pub fn list_devices(&self) -> Vec<&SwapDevice> { self.devices.values().collect() }
    pub fn to_json(&self) -> Result<String, serde_json::Error> { serde_json::to_string_pretty(self) }
    pub fn from_json(s: &str) -> Result<Self, serde_json::Error> { serde_json::from_str(s) }
}

#[cfg(test)]
mod tests { use super::*; #[test] fn test_add_device() { let mut cfg = SwapConfig::new(); cfg.add_device(SwapDevice { id: "1".to_string(), path: "/swapfile".to_string(), size_gb: 8, priority: -2 }).unwrap(); assert_eq!(cfg.list_devices().len(), 1); } }
