use async_trait::async_trait;
use mobileflow_core::{
    DeviceInfo, ElementRef, Gesture, LocatorStrategy, MobileFlowError, Platform, UiSnapshot,
};
use mobileflow_device::DeviceAdapter;

pub struct IosAdapter {
    pub simulator_udid: Option<String>,
}

impl IosAdapter {
    pub fn new() -> Self {
        Self {
            simulator_udid: None,
        }
    }

    pub fn with_udid(udid: &str) -> Self {
        Self {
            simulator_udid: Some(udid.to_string()),
        }
    }
}

impl Default for IosAdapter {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl DeviceAdapter for IosAdapter {
    async fn connect(&self) -> Result<DeviceInfo, MobileFlowError> {
        // TODO: Phase 3 — discover via simctl
        Err(MobileFlowError::Adapter(
            "iOS adapter not yet implemented".into(),
        ))
    }

    async fn launch(&self, _app_id: &str) -> Result<(), MobileFlowError> {
        Err(MobileFlowError::Adapter(
            "iOS adapter not yet implemented".into(),
        ))
    }

    async fn terminate(&self, _app_id: &str) -> Result<(), MobileFlowError> {
        Err(MobileFlowError::Adapter(
            "iOS adapter not yet implemented".into(),
        ))
    }

    async fn get_hierarchy(&self) -> Result<UiSnapshot, MobileFlowError> {
        Err(MobileFlowError::Adapter(
            "iOS adapter not yet implemented".into(),
        ))
    }

    async fn find_element(
        &self,
        _locator: &LocatorStrategy,
    ) -> Result<ElementRef, MobileFlowError> {
        Err(MobileFlowError::Adapter(
            "iOS adapter not yet implemented".into(),
        ))
    }

    async fn tap(&self, _element: &ElementRef) -> Result<(), MobileFlowError> {
        Err(MobileFlowError::Adapter(
            "iOS adapter not yet implemented".into(),
        ))
    }

    async fn input_text(
        &self,
        _element: &ElementRef,
        _text: &str,
    ) -> Result<(), MobileFlowError> {
        Err(MobileFlowError::Adapter(
            "iOS adapter not yet implemented".into(),
        ))
    }

    async fn swipe(&self, _gesture: &Gesture) -> Result<(), MobileFlowError> {
        Err(MobileFlowError::Adapter(
            "iOS adapter not yet implemented".into(),
        ))
    }

    async fn screenshot(&self) -> Result<Vec<u8>, MobileFlowError> {
        Err(MobileFlowError::Adapter(
            "iOS adapter not yet implemented".into(),
        ))
    }

    fn platform(&self) -> Platform {
        Platform::Ios
    }
}
