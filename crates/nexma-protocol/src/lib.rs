use serde::{Deserialize, Serialize};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;

pub const PROTOCOL_VERSION: &str = "1";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProtocolRequest {
    pub protocol_version: String,
    pub session_id: String,
    pub request_id: String,
    pub command: String,
    pub payload: serde_json::Value,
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
    InvalidCommand,
    PlatformNotSupported,
    ProtocolMismatch,
    Unknown,
}

impl ProtocolRequest {
    pub fn new(session_id: &str, command: &str, payload: serde_json::Value) -> Self {
        Self {
            protocol_version: PROTOCOL_VERSION.to_string(),
            session_id: session_id.to_string(),
            request_id: uuid::Uuid::new_v4().to_string(),
            command: command.to_string(),
            payload,
        }
    }

    pub fn to_line(&self) -> Result<String, serde_json::Error> {
        let mut line = serde_json::to_string(self)?;
        line.push('\n');
        Ok(line)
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

    pub fn from_line(line: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(line.trim())
    }
}

/// Persistent TCP connection to a native adapter (Android or iOS).
pub struct AdapterConnection {
    reader: BufReader<tokio::io::ReadHalf<TcpStream>>,
    writer: tokio::io::WriteHalf<TcpStream>,
    session_id: String,
}

impl AdapterConnection {
    pub async fn connect(addr: &str, session_id: &str) -> Result<Self, nexma_core::NEXMAError> {
        let stream = TcpStream::connect(addr)
            .await
            .map_err(|e| nexma_core::NEXMAError::Adapter(format!("TCP connect to {}: {}", addr, e)))?;

        let (read_half, write_half) = tokio::io::split(stream);
        Ok(Self {
            reader: BufReader::new(read_half),
            writer: write_half,
            session_id: session_id.to_string(),
        })
    }

    pub async fn send_command(
        &mut self,
        command: &str,
        payload: serde_json::Value,
    ) -> Result<ProtocolResponse, nexma_core::NEXMAError> {
        let request = ProtocolRequest::new(&self.session_id, command, payload);
        let line = request
            .to_line()
            .map_err(|e| nexma_core::NEXMAError::Protocol(format!("Serialize: {}", e)))?;

        self.writer
            .write_all(line.as_bytes())
            .await
            .map_err(|e| nexma_core::NEXMAError::Adapter(format!("Write: {}", e)))?;
        self.writer
            .flush()
            .await
            .map_err(|e| nexma_core::NEXMAError::Adapter(format!("Flush: {}", e)))?;

        let mut response_line = String::new();
        self.reader
            .read_line(&mut response_line)
            .await
            .map_err(|e| nexma_core::NEXMAError::Adapter(format!("Read: {}", e)))?;

        if response_line.is_empty() {
            return Err(nexma_core::NEXMAError::Adapter("Adapter closed connection".into()));
        }

        let response = ProtocolResponse::from_line(&response_line)
            .map_err(|e| nexma_core::NEXMAError::Protocol(format!("Parse response: {}", e)))?;

        if !response.success {
            if let Some(ref err) = response.error {
                tracing::warn!(code = ?err.code, msg = %err.message, "Adapter error");
            }
        }

        Ok(response)
    }

    pub fn session_id(&self) -> &str {
        &self.session_id
    }
}
