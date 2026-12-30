use async_trait::async_trait;
use nexma_core::{
    DeviceInfo, ElementRef, Gesture, LocatorStrategy, NEXMAError, Platform, UiSnapshot,
};
use nexma_device::DeviceAdapter;

#[cfg(target_os = "macos")]
use nexma_core::{Rect, UiElement};
#[cfg(target_os = "macos")]
use nexma_protocol::AdapterConnection;
#[cfg(target_os = "macos")]
use std::process::Stdio;
#[cfg(target_os = "macos")]
use tokio::process::Command as TokioCommand;

const DEFAULT_ADAPTER_PORT: u16 = 6791;

#[allow(dead_code)]
pub struct IosAdapter {
    device_id: String,
    adapter_port: u16,
    is_simulator: bool,
    #[cfg(target_os = "macos")]
    connection: Option<AdapterConnection>,
}

impl IosAdapter {
    pub fn new(device_id: &str, is_simulator: bool) -> Self {
        Self {
            device_id: device_id.to_string(),
            adapter_port: DEFAULT_ADAPTER_PORT,
            is_simulator,
            #[cfg(target_os = "macos")]
            connection: None,
        }
    }

    pub fn with_port(mut self, port: u16) -> Self {
        self.adapter_port = port;
        self
    }

    #[cfg(target_os = "macos")]
    async fn send(&mut self, cmd: &str, payload: serde_json::Value) -> Result<serde_json::Value, NEXMAError> {
        let conn = self.connection.as_mut().ok_or_else(|| {
            NEXMAError::Adapter("Not connected to iOS adapter".into())
        })?;

        let resp = conn.send_command(cmd, payload).await?;
        if resp.success {
            Ok(resp.data.unwrap_or(serde_json::Value::Null))
        } else {
            let msg = resp
                .error
                .map(|e| e.message)
                .unwrap_or_else(|| "Unknown adapter error".into());
            Err(NEXMAError::Adapter(msg))
        }
    }

    #[cfg(target_os = "macos")]
    pub async fn discover_simulators() -> Result<Vec<DeviceInfo>, NEXMAError> {
        let output = TokioCommand::new("xcrun")
            .args(["simctl", "list", "devices", "--json"])
            .output()
            .await
            .map_err(|e| NEXMAError::Adapter(format!("xcrun not found: {}", e)))?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        let parsed: serde_json::Value = serde_json::from_str(&stdout)
            .map_err(|e| NEXMAError::Protocol(format!("Parse simctl: {}", e)))?;

        let mut devices = Vec::new();
        if let Some(device_map) = parsed.get("devices").and_then(|d| d.as_object()) {
            for (runtime, dev_list) in device_map {
                if let Some(arr) = dev_list.as_array() {
                    for dev in arr {
                        let state = dev.get("state").and_then(|s| s.as_str()).unwrap_or("");
                        let udid = dev.get("udid").and_then(|s| s.as_str()).unwrap_or("").to_string();
                        let name = dev.get("name").and_then(|s| s.as_str()).unwrap_or("").to_string();
                        let available = dev.get("isAvailable").and_then(|v| v.as_bool()).unwrap_or(false);

                        if !available {
                            continue;
                        }

                        let os_version = runtime
                            .rsplit('.')
                            .next()
                            .unwrap_or("")
                            .replace("SimRuntime-", "")
                            .replace('-', ".");

                        devices.push(DeviceInfo {
                            id: udid,
                            name: format!("{} [{}]", name, if state == "Booted" { "Booted" } else { "Shutdown" }),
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
        Ok(devices)
    }

    #[cfg(not(target_os = "macos"))]
    pub async fn discover_simulators() -> Result<Vec<DeviceInfo>, NEXMAError> {
        Ok(Vec::new())
    }
}

#[async_trait]
impl DeviceAdapter for IosAdapter {
    #[cfg(target_os = "macos")]
    async fn connect(&mut self) -> Result<DeviceInfo, NEXMAError> {
        tracing::info!(device = %self.device_id, port = self.adapter_port, "Connecting to iOS device");

        if self.is_simulator {
            // Boot simulator if not already booted
            let _ = TokioCommand::new("xcrun")
                .args(["simctl", "boot", &self.device_id])
                .output()
                .await;
        }

        // Launch the XCTest runner in background
        let device_id = self.device_id.clone();
        let port = self.adapter_port;
        tokio::spawn(async move {
            let _ = TokioCommand::new("xcodebuild")
                .args([
                    "test",
                    "-scheme", "NEXMARunner",
                    "-destination", &format!("platform=iOS Simulator,id={}", device_id),
                    "PORT={}", &port.to_string(),
                ])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .await;
        });

        tokio::time::sleep(std::time::Duration::from_secs(5)).await;

        let addr = format!("127.0.0.1:{}", self.adapter_port);
        let conn = AdapterConnection::connect(&addr, &self.device_id).await?;
        self.connection = Some(conn);

        tracing::info!("Connected to iOS adapter");

        Ok(DeviceInfo {
            id: self.device_id.clone(),
            name: "iOS Simulator".into(),
            platform: Platform::Ios,
            os_version: String::new(),
            is_emulator: self.is_simulator,
            screen_width: 0,
            screen_height: 0,
        })
    }

    #[cfg(not(target_os = "macos"))]
    async fn connect(&mut self) -> Result<DeviceInfo, NEXMAError> {
        Err(NEXMAError::PlatformNotSupported(
            "iOS requires macOS".into(),
        ))
    }

    async fn disconnect(&mut self) -> Result<(), NEXMAError> {
        #[cfg(target_os = "macos")]
        {
            self.connection = None;
        }
        Ok(())
    }

    async fn is_connected(&self) -> bool {
        #[cfg(target_os = "macos")]
        {
            self.connection.is_some()
        }
        #[cfg(not(target_os = "macos"))]
        {
            false
        }
    }

    async fn launch_app(&mut self, app_id: &str) -> Result<(), NEXMAError> {
        #[cfg(target_os = "macos")]
        {
            self.send("launchApp", serde_json::json!({ "bundleId": app_id })).await?;
            Ok(())
        }
        #[cfg(not(target_os = "macos"))]
        {
            let _ = app_id;
            Err(NEXMAError::PlatformNotSupported("iOS requires macOS".into()))
        }
    }

    async fn terminate_app(&mut self, app_id: &str) -> Result<(), NEXMAError> {
        #[cfg(target_os = "macos")]
        {
            self.send("terminateApp", serde_json::json!({ "bundleId": app_id })).await?;
            Ok(())
        }
        #[cfg(not(target_os = "macos"))]
        {
            let _ = app_id;
            Err(NEXMAError::PlatformNotSupported("iOS requires macOS".into()))
        }
    }

    async fn get_hierarchy(&mut self) -> Result<UiSnapshot, NEXMAError> {
        #[cfg(target_os = "macos")]
        {
            let data = self.send("getHierarchy", serde_json::json!({})).await?;
            let root = parse_element_tree(&data).unwrap_or_else(|| UiElement {
                id: None, text: None, label: None, role: Some("root".into()),
                test_id: None, placeholder: None, bounds: None,
                enabled: true, visible: true, children: Vec::new(),
            });
            Ok(UiSnapshot { timestamp: chrono::Utc::now(), root })
        }
        #[cfg(not(target_os = "macos"))]
        Err(NEXMAError::PlatformNotSupported("iOS requires macOS".into()))
    }

    async fn find_element(&mut self, locator: &LocatorStrategy) -> Result<ElementRef, NEXMAError> {
        #[cfg(target_os = "macos")]
        {
            let payload = match locator {
                LocatorStrategy::TestId(id) => serde_json::json!({ "strategy": "accessibilityId", "value": id }),
                LocatorStrategy::AccessibilityLabel(label) => serde_json::json!({ "strategy": "accessibilityLabel", "value": label }),
                LocatorStrategy::Role { role, name } => serde_json::json!({ "strategy": "role", "value": role, "name": name }),
                LocatorStrategy::Text(text) => serde_json::json!({ "strategy": "text", "value": text }),
                LocatorStrategy::Placeholder(ph) => serde_json::json!({ "strategy": "placeholder", "value": ph }),
                LocatorStrategy::XPath(xpath) => serde_json::json!({ "strategy": "xpath", "value": xpath }),
            };
            let data = self.send("findElement", payload).await?;
            parse_element_ref(&data).ok_or_else(|| NEXMAError::ElementNotFound(format!("{:?}", locator)))
        }
        #[cfg(not(target_os = "macos"))]
        {
            let _ = locator;
            Err(NEXMAError::PlatformNotSupported("iOS requires macOS".into()))
        }
    }

    async fn tap(&mut self, element: &ElementRef) -> Result<(), NEXMAError> {
        #[cfg(target_os = "macos")]
        {
            self.send("tap", serde_json::json!({ "elementId": element.element_id })).await?;
            Ok(())
        }
        #[cfg(not(target_os = "macos"))]
        {
            let _ = element;
            Err(NEXMAError::PlatformNotSupported("iOS requires macOS".into()))
        }
    }

    async fn input_text(&mut self, element: &ElementRef, text: &str) -> Result<(), NEXMAError> {
        #[cfg(target_os = "macos")]
        {
            self.send("fill", serde_json::json!({ "elementId": element.element_id, "text": text })).await?;
            Ok(())
        }
        #[cfg(not(target_os = "macos"))]
        {
            let _ = (element, text);
            Err(NEXMAError::PlatformNotSupported("iOS requires macOS".into()))
        }
    }

    async fn clear_text(&mut self, element: &ElementRef) -> Result<(), NEXMAError> {
        #[cfg(target_os = "macos")]
        {
            self.send("clearText", serde_json::json!({ "elementId": element.element_id })).await?;
            Ok(())
        }
        #[cfg(not(target_os = "macos"))]
        {
            let _ = element;
            Err(NEXMAError::PlatformNotSupported("iOS requires macOS".into()))
        }
    }

    async fn swipe(&mut self, gesture: &Gesture) -> Result<(), NEXMAError> {
        #[cfg(target_os = "macos")]
        {
            self.send("swipe", serde_json::json!({
                "startX": gesture.start_x, "startY": gesture.start_y,
                "endX": gesture.end_x, "endY": gesture.end_y,
                "durationMs": gesture.duration_ms,
            })).await?;
            Ok(())
        }
        #[cfg(not(target_os = "macos"))]
        {
            let _ = gesture;
            Err(NEXMAError::PlatformNotSupported("iOS requires macOS".into()))
        }
    }

    async fn screenshot(&mut self) -> Result<Vec<u8>, NEXMAError> {
        #[cfg(target_os = "macos")]
        {
            let data = self.send("screenshot", serde_json::json!({})).await?;
            if let Some(b64) = data.as_str() {
                use base64::Engine as _;
                base64::engine::general_purpose::STANDARD
                    .decode(b64)
                    .map_err(|e| NEXMAError::Adapter(format!("Decode screenshot: {}", e)))
            } else {
                Err(NEXMAError::Adapter("Invalid screenshot data".into()))
            }
        }
        #[cfg(not(target_os = "macos"))]
        Err(NEXMAError::PlatformNotSupported("iOS requires macOS".into()))
    }

    fn platform(&self) -> Platform {
        Platform::Ios
    }
}

#[cfg(target_os = "macos")]
fn parse_element_ref(val: &serde_json::Value) -> Option<ElementRef> {
    Some(ElementRef {
        element_id: val.get("elementId")?.as_str()?.to_string(),
        session_id: String::new(),
        bounds: parse_bounds(val.get("bounds")?),
        text: val.get("text").and_then(|v| v.as_str()).map(String::from),
        label: val.get("label").and_then(|v| v.as_str()).map(String::from),
        role: val.get("role").and_then(|v| v.as_str()).map(String::from),
        enabled: val.get("enabled").and_then(|v| v.as_bool()).unwrap_or(true),
        visible: val.get("visible").and_then(|v| v.as_bool()).unwrap_or(true),
    })
}

#[cfg(target_os = "macos")]
fn parse_bounds(val: &serde_json::Value) -> Option<Rect> {
    Some(Rect {
        x: val.get("x")?.as_i64()? as i32,
        y: val.get("y")?.as_i64()? as i32,
        width: val.get("width")?.as_u64()? as u32,
        height: val.get("height")?.as_u64()? as u32,
    })
}

#[cfg(target_os = "macos")]
fn parse_element_tree(val: &serde_json::Value) -> Option<UiElement> {
    Some(UiElement {
        id: val.get("id").and_then(|v| v.as_str()).map(String::from),
        text: val.get("text").and_then(|v| v.as_str()).map(String::from),
        label: val.get("label").and_then(|v| v.as_str()).map(String::from),
        role: val.get("role").and_then(|v| v.as_str()).map(String::from),
        test_id: val.get("testId").and_then(|v| v.as_str()).map(String::from),
        placeholder: val.get("placeholder").and_then(|v| v.as_str()).map(String::from),
        bounds: val.get("bounds").and_then(parse_bounds),
        enabled: val.get("enabled").and_then(|v| v.as_bool()).unwrap_or(true),
        visible: val.get("visible").and_then(|v| v.as_bool()).unwrap_or(true),
        children: val
            .get("children")
            .and_then(|v| v.as_array())
            .map(|arr| arr.iter().filter_map(parse_element_tree).collect())
            .unwrap_or_default(),
    })
}
