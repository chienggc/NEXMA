use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceInfo {
    pub id: String,
    pub name: String,
    pub platform: Platform,
    pub os_version: String,
    pub is_emulator: bool,
    pub screen_width: u32,
    pub screen_height: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Platform {
    Android,
    Ios,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ElementRef {
    pub element_id: String,
    pub session_id: String,
    pub bounds: Option<Rect>,
    pub text: Option<String>,
    pub label: Option<String>,
    pub role: Option<String>,
    pub enabled: bool,
    pub visible: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LocatorStrategy {
    TestId(String),
    AccessibilityLabel(String),
    Role { role: String, name: Option<String> },
    Text(String),
    Placeholder(String),
    XPath(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Command {
    Tap { element: ElementRef },
    Fill { element: ElementRef, text: String },
    Swipe { gesture: Gesture },
    Screenshot,
    Launch { app_id: String },
    Terminate { app_id: String },
    GetHierarchy,
    FindElement { locator: LocatorStrategy },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CommandResult {
    Ok,
    Element(ElementRef),
    Elements(Vec<ElementRef>),
    Hierarchy(UiSnapshot),
    Screenshot(Vec<u8>),
    Error(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Gesture {
    pub start_x: i32,
    pub start_y: i32,
    pub end_x: i32,
    pub end_y: i32,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiSnapshot {
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub root: UiElement,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiElement {
    pub id: Option<String>,
    pub text: Option<String>,
    pub label: Option<String>,
    pub role: Option<String>,
    pub test_id: Option<String>,
    pub placeholder: Option<String>,
    pub bounds: Option<Rect>,
    pub enabled: bool,
    pub visible: bool,
    pub children: Vec<UiElement>,
}

#[derive(Debug, Clone)]
pub struct SessionId(pub String);

impl SessionId {
    pub fn new() -> Self {
        Self(Uuid::new_v4().to_string())
    }
}

impl Default for SessionId {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, thiserror::Error)]
pub enum MobileFlowError {
    #[error("Device not found: {0}")]
    DeviceNotFound(String),

    #[error("Element not found with locator: {0}")]
    ElementNotFound(String),

    #[error("Multiple elements matched locator: {0} ({1} found)")]
    AmbiguousLocator(String, usize),

    #[error("Command timed out after {0}ms")]
    Timeout(u64),

    #[error("Session error: {0}")]
    Session(String),

    #[error("Adapter error: {0}")]
    Adapter(String),

    #[error("Protocol error: {0}")]
    Protocol(String),

    #[error("Platform not supported: {0}")]
    PlatformNotSupported(String),

    #[error("{0}")]
    Other(String),
}
