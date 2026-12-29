use async_trait::async_trait;
use mobileflow_core::{
    DeviceInfo, ElementRef, Gesture, LocatorStrategy, MobileFlowError, Platform, UiSnapshot,
};
use mobileflow_device::DeviceAdapter;

pub struct AndroidAdapter {
    pub device_serial: Option<String>,
}

impl AndroidAdapter {
    pub fn new() -> Self {
        Self {
            device_serial: None,
        }
    }

    pub fn with_serial(serial: &str) -> Self {
        Self {
            device_serial: Some(serial.to_string()),
        }
    }
}

impl Default for AndroidAdapter {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl DeviceAdapter for AndroidAdapter {
    async fn connect(&self) -> Result<DeviceInfo, MobileFlowError> {
        // TODO: Phase 2 — discover via ADB
        Err(MobileFlowError::Adapter(
            "Android adapter not yet implemented".into(),
        ))
    }

    async fn launch(&self, _app_id: &str) -> Result<(), MobileFlowError> {
        Err(MobileFlowError::Adapter(
            "Android adapter not yet implemented".into(),
        ))
    }

    async fn terminate(&self, _app_id: &str) -> Result<(), MobileFlowError> {
        Err(MobileFlowError::Adapter(
            "Android adapter not yet implemented".into(),
        ))
    }

    async fn get_hierarchy(&self) -> Result<UiSnapshot, MobileFlowError> {
        Err(MobileFlowError::Adapter(
            "Android adapter not yet implemented".into(),
        ))
    }

    async fn find_element(
        &self,
        _locator: &LocatorStrategy,
    ) -> Result<ElementRef, MobileFlowError> {
        Err(MobileFlowError::Adapter(
            "Android adapter not yet implemented".into(),
        ))
    }

    async fn tap(&self, _element: &ElementRef) -> Result<(), MobileFlowError> {
        Err(MobileFlowError::Adapter(
            "Android adapter not yet implemented".into(),
        ))
    }

    async fn input_text(
        &self,
        _element: &ElementRef,
        _text: &str,
    ) -> Result<(), MobileFlowError> {
        Err(MobileFlowError::Adapter(
            "Android adapter not yet implemented".into(),
        ))
    }

    async fn swipe(&self, _gesture: &Gesture) -> Result<(), MobileFlowError> {
        Err(MobileFlowError::Adapter(
            "Android adapter not yet implemented".into(),
        ))
    }

    async fn screenshot(&self) -> Result<Vec<u8>, MobileFlowError> {
        Err(MobileFlowError::Adapter(
            "Android adapter not yet implemented".into(),
        ))
    }

    fn platform(&self) -> Platform {
        Platform::Android
    }
}
