use async_trait::async_trait;
use nexma_core::{
    DeviceInfo, ElementRef, Gesture, LocatorStrategy, NEXMAError, Platform, Rect, UiElement,
    UiSnapshot,
};
use std::collections::HashMap;

use crate::DeviceAdapter;

pub struct MockAdapter {
    connected: bool,
    platform: Platform,
    device_id: String,
    launched_app: Option<String>,
    elements: HashMap<String, MockElement>,
    screenshot_data: Vec<u8>,
}

struct MockElement {
    id: String,
    text: Option<String>,
    label: Option<String>,
    role: Option<String>,
    test_id: Option<String>,
    placeholder: Option<String>,
    bounds: Rect,
    enabled: bool,
    visible: bool,
}

impl MockAdapter {
    pub fn new(platform: Platform) -> Self {
        Self {
            connected: false,
            platform,
            device_id: "mock-device-001".to_string(),
            launched_app: None,
            elements: HashMap::new(),
            screenshot_data: vec![0x89, 0x50, 0x4E, 0x47], // PNG magic bytes
        }
    }

    pub fn with_login_screen(mut self) -> Self {
        self.elements.insert(
            "welcome-title".to_string(),
            MockElement {
                id: "welcome-title".to_string(),
                text: Some("Welcome".to_string()),
                label: Some("Welcome".to_string()),
                role: Some("text".to_string()),
                test_id: Some("welcome-title".to_string()),
                placeholder: None,
                bounds: Rect { x: 100, y: 100, width: 200, height: 40 },
                enabled: true,
                visible: true,
            },
        );
        self.elements.insert(
            "username-field".to_string(),
            MockElement {
                id: "username-field".to_string(),
                text: None,
                label: Some("Username".to_string()),
                role: Some("textfield".to_string()),
                test_id: Some("username-input".to_string()),
                placeholder: Some("Enter username".to_string()),
                bounds: Rect { x: 50, y: 200, width: 300, height: 48 },
                enabled: true,
                visible: true,
            },
        );
        self.elements.insert(
            "password-field".to_string(),
            MockElement {
                id: "password-field".to_string(),
                text: None,
                label: Some("Password".to_string()),
                role: Some("textfield".to_string()),
                test_id: Some("password-input".to_string()),
                placeholder: Some("Enter password".to_string()),
                bounds: Rect { x: 50, y: 270, width: 300, height: 48 },
                enabled: true,
                visible: true,
            },
        );
        self.elements.insert(
            "login-button".to_string(),
            MockElement {
                id: "login-button".to_string(),
                text: Some("Sign In".to_string()),
                label: Some("Sign In".to_string()),
                role: Some("button".to_string()),
                test_id: Some("login-btn".to_string()),
                placeholder: None,
                bounds: Rect { x: 50, y: 340, width: 300, height: 48 },
                enabled: true,
                visible: true,
            },
        );
        self
    }

    fn build_ui_tree(&self) -> UiElement {
        let children: Vec<UiElement> = self
            .elements
            .values()
            .map(|el| UiElement {
                id: Some(el.id.clone()),
                text: el.text.clone(),
                label: el.label.clone(),
                role: el.role.clone(),
                test_id: el.test_id.clone(),
                placeholder: el.placeholder.clone(),
                bounds: Some(el.bounds),
                enabled: el.enabled,
                visible: el.visible,
                children: Vec::new(),
            })
            .collect();

        UiElement {
            id: Some("root".to_string()),
            text: None,
            label: None,
            role: Some("application".to_string()),
            test_id: None,
            placeholder: None,
            bounds: Some(Rect { x: 0, y: 0, width: 1080, height: 2340 }),
            enabled: true,
            visible: true,
            children,
        }
    }

    fn find_matching_element(&self, locator: &LocatorStrategy) -> Option<&MockElement> {
        self.elements.values().find(|el| match locator {
            LocatorStrategy::TestId(id) => el.test_id.as_deref() == Some(id.as_str()),
            LocatorStrategy::AccessibilityLabel(label) => {
                el.label.as_deref() == Some(label.as_str())
            }
            LocatorStrategy::Role { role, name } => {
                let role_match = el.role.as_deref() == Some(role.as_str());
                let name_match = match name {
                    Some(n) => {
                        el.label.as_deref() == Some(n.as_str())
                            || el.text.as_deref() == Some(n.as_str())
                    }
                    None => true,
                };
                role_match && name_match
            }
            LocatorStrategy::Text(text) => el.text.as_deref() == Some(text.as_str()),
            LocatorStrategy::Placeholder(ph) => el.placeholder.as_deref() == Some(ph.as_str()),
            LocatorStrategy::XPath(_) => false,
        })
    }

    fn mock_element_ref(&self, el: &MockElement) -> ElementRef {
        ElementRef {
            element_id: el.id.clone(),
            session_id: String::new(),
            bounds: Some(el.bounds),
            text: el.text.clone(),
            label: el.label.clone(),
            role: el.role.clone(),
            enabled: el.enabled,
            visible: el.visible,
        }
    }
}

#[async_trait]
impl DeviceAdapter for MockAdapter {
    async fn connect(&mut self) -> Result<DeviceInfo, NEXMAError> {
        self.connected = true;
        Ok(DeviceInfo {
            id: self.device_id.clone(),
            name: "Mock Device".to_string(),
            platform: self.platform,
            os_version: "14.0".to_string(),
            is_emulator: true,
            screen_width: 1080,
            screen_height: 2340,
        })
    }

    async fn disconnect(&mut self) -> Result<(), NEXMAError> {
        self.connected = false;
        Ok(())
    }

    async fn is_connected(&self) -> bool {
        self.connected
    }

    async fn launch_app(&mut self, app_id: &str) -> Result<(), NEXMAError> {
        self.launched_app = Some(app_id.to_string());
        Ok(())
    }

    async fn terminate_app(&mut self, _app_id: &str) -> Result<(), NEXMAError> {
        self.launched_app = None;
        Ok(())
    }

    async fn get_hierarchy(&mut self) -> Result<UiSnapshot, NEXMAError> {
        Ok(UiSnapshot {
            timestamp: chrono::Utc::now(),
            root: self.build_ui_tree(),
        })
    }

    async fn find_element(&mut self, locator: &LocatorStrategy) -> Result<ElementRef, NEXMAError> {
        match self.find_matching_element(locator) {
            Some(el) => Ok(self.mock_element_ref(el)),
            None => Err(NEXMAError::ElementNotFound(format!("{:?}", locator))),
        }
    }

    async fn tap(&mut self, _element: &ElementRef) -> Result<(), NEXMAError> {
        Ok(())
    }

    async fn input_text(&mut self, element: &ElementRef, text: &str) -> Result<(), NEXMAError> {
        if let Some(el) = self.elements.get_mut(&element.element_id) {
            el.text = Some(text.to_string());
        }
        Ok(())
    }

    async fn clear_text(&mut self, element: &ElementRef) -> Result<(), NEXMAError> {
        if let Some(el) = self.elements.get_mut(&element.element_id) {
            el.text = None;
        }
        Ok(())
    }

    async fn swipe(&mut self, _gesture: &Gesture) -> Result<(), NEXMAError> {
        Ok(())
    }

    async fn screenshot(&mut self) -> Result<Vec<u8>, NEXMAError> {
        Ok(self.screenshot_data.clone())
    }

    fn platform(&self) -> Platform {
        self.platform
    }
}
