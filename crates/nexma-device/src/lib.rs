pub mod mock;

use async_trait::async_trait;
use nexma_core::{
    DeviceInfo, ElementRef, Gesture, LocatorStrategy, NEXMAError, Platform, UiSnapshot,
};
use std::collections::HashMap;

#[async_trait]
pub trait DeviceAdapter: Send + Sync {
    async fn connect(&mut self) -> Result<DeviceInfo, NEXMAError>;
    async fn disconnect(&mut self) -> Result<(), NEXMAError>;
    async fn is_connected(&self) -> bool;
    async fn launch_app(&mut self, app_id: &str) -> Result<(), NEXMAError>;
    async fn terminate_app(&mut self, app_id: &str) -> Result<(), NEXMAError>;
    async fn get_hierarchy(&mut self) -> Result<UiSnapshot, NEXMAError>;
    async fn find_element(&mut self, locator: &LocatorStrategy) -> Result<ElementRef, NEXMAError>;
    async fn tap(&mut self, element: &ElementRef) -> Result<(), NEXMAError>;
    async fn input_text(&mut self, element: &ElementRef, text: &str) -> Result<(), NEXMAError>;
    async fn clear_text(&mut self, element: &ElementRef) -> Result<(), NEXMAError>;
    async fn swipe(&mut self, gesture: &Gesture) -> Result<(), NEXMAError>;
    async fn screenshot(&mut self) -> Result<Vec<u8>, NEXMAError>;
    fn platform(&self) -> Platform;
}

pub struct DeviceManager {
    adapters: HashMap<String, Box<dyn DeviceAdapter>>,
}

impl DeviceManager {
    pub fn new() -> Self {
        Self {
            adapters: HashMap::new(),
        }
    }

    pub fn register(&mut self, device_id: String, adapter: Box<dyn DeviceAdapter>) {
        self.adapters.insert(device_id, adapter);
    }

    pub fn get(&self, device_id: &str) -> Option<&dyn DeviceAdapter> {
        self.adapters.get(device_id).map(|a| a.as_ref())
    }

    pub fn get_mut(&mut self, device_id: &str) -> Option<&mut Box<dyn DeviceAdapter>> {
        self.adapters.get_mut(device_id)
    }

    pub fn list_devices(&self) -> Vec<&str> {
        self.adapters.keys().map(|k| k.as_str()).collect()
    }

    pub async fn discover_android() -> Vec<DeviceInfo> {
        match tokio::process::Command::new("adb")
            .args(["devices", "-l"])
            .output()
            .await
        {
            Ok(output) => {
                let stdout = String::from_utf8_lossy(&output.stdout);
                parse_adb_devices(&stdout)
            }
            Err(_) => Vec::new(),
        }
    }

    #[cfg(target_os = "macos")]
    pub async fn discover_ios() -> Vec<DeviceInfo> {
        match tokio::process::Command::new("xcrun")
            .args(["simctl", "list", "devices", "--json"])
            .output()
            .await
        {
            Ok(output) => {
                let stdout = String::from_utf8_lossy(&output.stdout);
                parse_simctl_devices(&stdout)
            }
            Err(_) => Vec::new(),
        }
    }

    #[cfg(not(target_os = "macos"))]
    pub async fn discover_ios() -> Vec<DeviceInfo> {
        Vec::new()
    }

    pub async fn discover_all() -> Vec<DeviceInfo> {
        let mut devices = Self::discover_android().await;
        devices.extend(Self::discover_ios().await);
        devices
    }
}

impl Default for DeviceManager {
    fn default() -> Self {
        Self::new()
    }
}

fn parse_adb_devices(output: &str) -> Vec<DeviceInfo> {
    let mut devices = Vec::new();
    for line in output.lines().skip(1) {
        let line = line.trim();
        if line.is_empty() || line.starts_with('*') {
            continue;
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 2 && parts[1] == "device" {
            let serial = parts[0].to_string();
            let mut name = serial.clone();
            let mut is_emulator = serial.starts_with("emulator-");

            for part in &parts[2..] {
                if let Some(model) = part.strip_prefix("model:") {
                    name = model.replace('_', " ");
                }
                if let Some(transport) = part.strip_prefix("transport_id:") {
                    let _ = transport;
                }
            }

            if serial.contains("emulator") || serial.contains(":5") {
                is_emulator = true;
            }

            devices.push(DeviceInfo {
                id: serial,
                name,
                platform: Platform::Android,
                os_version: String::new(),
                is_emulator,
                screen_width: 0,
                screen_height: 0,
            });
        }
    }
    devices
}

#[cfg(target_os = "macos")]
fn parse_simctl_devices(json_str: &str) -> Vec<DeviceInfo> {
    let mut devices = Vec::new();
    let parsed: Result<serde_json::Value, _> = serde_json::from_str(json_str);
    if let Ok(val) = parsed {
        if let Some(device_map) = val.get("devices").and_then(|d| d.as_object()) {
            for (runtime, dev_list) in device_map {
                if let Some(arr) = dev_list.as_array() {
                    for dev in arr {
                        let state = dev.get("state").and_then(|s| s.as_str()).unwrap_or("");
                        if state != "Booted" && state != "Shutdown" {
                            continue;
                        }
                        let udid = dev.get("udid").and_then(|s| s.as_str()).unwrap_or("").to_string();
                        let name = dev.get("name").and_then(|s| s.as_str()).unwrap_or("").to_string();
                        let os_version = runtime
                            .rsplit('.')
                            .next()
                            .unwrap_or("")
                            .replace("SimRuntime-", "")
                            .replace('-', ".");

                        devices.push(DeviceInfo {
                            id: udid,
                            name,
                            platform: Platform::Ios,
                            os_version,
                            is_emulator: true,
                            screen_width: 0,
                            screen_height: 0,
                        });
                    }
                }
            }
        }
    }
    devices
}
