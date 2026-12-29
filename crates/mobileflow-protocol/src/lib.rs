use mobileflow_core::LocatorStrategy;
use serde::{Deserialize, Serialize};

pub const PROTOCOL_VERSION: &str = "1";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProtocolRequest {
    pub protocol_version: String,
    pub session_id: String,
    pub request_id: String,
    pub command: ProtocolCommand,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ProtocolCommand {
    FindElement {
        strategy: LocatorStrategy,
    },
    Tap {
        element_id: String,
    },
    Fill {
        element_id: String,
        text: String,
    },
    Swipe {
        start_x: i32,
        start_y: i32,
        end_x: i32,
        end_y: i32,
        duration_ms: u64,
    },
    Screenshot,
    GetHierarchy,
    LaunchApp {
        app_id: String,
    },
    TerminateApp {
        app_id: String,
    },
    CreateSession,
    DestroySession,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProtocolResponse {
    pub protocol_version: String,
    pub request_id: String,
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<ProtocolError>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProtocolError {
    pub code: ErrorCode,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ErrorCode {
    SessionNotFound,
    ElementNotFound,
    ElementNotInteractable,
    Timeout,
    AppNotInstalled,
    DeviceNotConnected,
    AdapterError,
    ProtocolMismatch,
    Unknown,
}

impl ProtocolRequest {
    pub fn new(session_id: &str, command: ProtocolCommand) -> Self {
        Self {
            protocol_version: PROTOCOL_VERSION.to_string(),
            session_id: session_id.to_string(),
            request_id: uuid::Uuid::new_v4().to_string(),
            command,
        }
    }
}

impl ProtocolResponse {
    pub fn success(request_id: &str, data: Option<serde_json::Value>) -> Self {
        Self {
            protocol_version: PROTOCOL_VERSION.to_string(),
            request_id: request_id.to_string(),
            success: true,
            data,
            error: None,
        }
    }

    pub fn error(request_id: &str, code: ErrorCode, message: &str) -> Self {
        Self {
            protocol_version: PROTOCOL_VERSION.to_string(),
            request_id: request_id.to_string(),
            success: false,
            data: None,
            error: Some(ProtocolError {
                code,
                message: message.to_string(),
            }),
        }
    }
}
