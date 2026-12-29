use async_trait::async_trait;
use mobileflow_core::{
    DeviceInfo, ElementRef, Gesture, LocatorStrategy, MobileFlowError, Platform, UiSnapshot,
};
use std::collections::HashMap;

#[async_trait]
pub trait DeviceAdapter: Send + Sync {
    async fn connect(&self) -> Result<DeviceInfo, MobileFlowError>;
    async fn launch(&self, app_id: &str) -> Result<(), MobileFlowError>;
    async fn terminate(&self, app_id: &str) -> Result<(), MobileFlowError>;
    async fn get_hierarchy(&self) -> Result<UiSnapshot, MobileFlowError>;
    async fn find_element(&self, locator: &LocatorStrategy) -> Result<ElementRef, MobileFlowError>;
    async fn tap(&self, element: &ElementRef) -> Result<(), MobileFlowError>;
    async fn input_text(&self, element: &ElementRef, text: &str) -> Result<(), MobileFlowError>;
    async fn swipe(&self, gesture: &Gesture) -> Result<(), MobileFlowError>;
    async fn screenshot(&self) -> Result<Vec<u8>, MobileFlowError>;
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

    pub fn list_devices(&self) -> Vec<&str> {
        self.adapters.keys().map(|k| k.as_str()).collect()
    }
}

impl Default for DeviceManager {
    fn default() -> Self {
        Self::new()
    }
}
