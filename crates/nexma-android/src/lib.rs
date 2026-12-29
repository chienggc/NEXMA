use async_trait::async_trait;
use nexma_core::{
    DeviceInfo, ElementRef, Gesture, LocatorStrategy, NEXMAError, Platform, Rect, UiElement,
    UiSnapshot,
};
use nexma_device::DeviceAdapter;
use nexma_protocol::AdapterConnection;
use std::process::Stdio;
use tokio::process::Command as TokioCommand;

const DEFAULT_ADAPTER_PORT: u16 = 6790;

pub struct AndroidAdapter {
    device_id: String,
    adapter_port: u16,
    connection: Option<AdapterConnection>,
}

impl AndroidAdapter {
    pub fn new(device_id: &str) -> Self {
        Self {
            device_id: device_id.to_string(),
            adapter_port: DEFAULT_ADAPTER_PORT,
            connection: None,
        }
    }

    pub fn with_port(mut self, port: u16) -> Self {
        self.adapter_port = port;
        self
    }

    async fn adb(&self, args: &[&str]) -> Result<String, NEXMAError> {
        let output = TokioCommand::new("adb")
            .arg("-s")
            .arg(&self.device_id)
            .args(args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .await
            .map_err(|e| NEXMAError::Adapter(format!("adb exec: {}", e)))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(NEXMAError::Adapter(format!("adb error: {}", stderr.trim())));
        }

        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    }

    async fn send(&mut self, cmd: &str, payload: serde_json::Value) -> Result<serde_json::Value, NEXMAError> {
        let conn = self.connection.as_mut().ok_or_else(|| {
            NEXMAError::Adapter("Not connected to adapter".into())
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

    pub async fn discover_devices() -> Result<Vec<DeviceInfo>, NEXMAError> {
        let output = TokioCommand::new("adb")
            .args(["devices", "-l"])
            .output()
            .await
            .map_err(|e| NEXMAError::Adapter(format!("adb not found: {}", e)))?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        let mut devices = Vec::new();

        for line in stdout.lines().skip(1) {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 2 && parts[1] == "device" {
                let serial = parts[0].to_string();
                let mut name = serial.clone();
                let is_emulator = serial.starts_with("emulator-") || serial.contains(":5");

                for part in &parts[2..] {
                    if let Some(model) = part.strip_prefix("model:") {
                        name = model.replace('_', " ");
                    }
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
        Ok(devices)
    }
}

#[async_trait]
impl DeviceAdapter for AndroidAdapter {
    async fn connect(&mut self) -> Result<DeviceInfo, NEXMAError> {
        tracing::info!(device = %self.device_id, port = self.adapter_port, "Connecting to Android device");

        // Forward port from host to device
        self.adb(&[
            "forward",
            &format!("tcp:{}", self.adapter_port),
            &format!("tcp:{}", self.adapter_port),
        ])
        .await?;

        // Start the adapter instrumentation in background
        let device_id = self.device_id.clone();
        let port = self.adapter_port;
        tokio::spawn(async move {
            let _ = TokioCommand::new("adb")
                .arg("-s")
                .arg(&device_id)
                .args([
                    "shell",
                    "am",
                    "instrument",
                    "-w",
                    "-e",
                    "port",
                    &port.to_string(),
                    "com.nexma.adapter.test/androidx.test.runner.AndroidJUnitRunner",
                ])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .await;
        });

        // Wait for adapter to start listening
        tokio::time::sleep(std::time::Duration::from_secs(3)).await;

        let addr = format!("127.0.0.1:{}", self.adapter_port);
        let conn = AdapterConnection::connect(&addr, &self.device_id).await?;
        self.connection = Some(conn);

        tracing::info!("Connected to Android adapter");

        // Get device info
        let info_str = self.adb(&["shell", "getprop", "ro.build.version.release"]).await?;
        let os_version = info_str.trim().to_string();

        let model_str = self.adb(&["shell", "getprop", "ro.product.model"]).await?;
        let name = model_str.trim().to_string();

        let is_emulator = self.device_id.starts_with("emulator-") || self.device_id.contains(":5");

        Ok(DeviceInfo {
            id: self.device_id.clone(),
            name,
            platform: Platform::Android,
            os_version,
            is_emulator,
            screen_width: 0,
            screen_height: 0,
        })
    }

    async fn disconnect(&mut self) -> Result<(), NEXMAError> {
        self.connection = None;
        let _ = self.adb(&["forward", "--remove", &format!("tcp:{}", self.adapter_port)]).await;
        Ok(())
    }

    async fn is_connected(&self) -> bool {
        self.connection.is_some()
    }

    async fn launch_app(&mut self, app_id: &str) -> Result<(), NEXMAError> {
        self.send("launchApp", serde_json::json!({ "appId": app_id })).await?;
        Ok(())
    }

    async fn terminate_app(&mut self, app_id: &str) -> Result<(), NEXMAError> {
        self.send("terminateApp", serde_json::json!({ "appId": app_id })).await?;
        Ok(())
    }

    async fn get_hierarchy(&mut self) -> Result<UiSnapshot, NEXMAError> {
        let data = self.send("getHierarchy", serde_json::json!({})).await?;

        let root = parse_element_tree(&data).unwrap_or_else(|| UiElement {
            id: None,
            text: None,
            label: None,
            role: Some("root".into()),
            test_id: None,
            placeholder: None,
            bounds: None,
            enabled: true,
            visible: true,
            children: Vec::new(),
        });

        Ok(UiSnapshot {
            timestamp: chrono::Utc::now(),
            root,
        })
    }

    async fn find_element(&mut self, locator: &LocatorStrategy) -> Result<ElementRef, NEXMAError> {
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

    async fn tap(&mut self, element: &ElementRef) -> Result<(), NEXMAError> {
        self.send("tap", serde_json::json!({ "elementId": element.element_id })).await?;
        Ok(())
    }

    async fn input_text(&mut self, element: &ElementRef, text: &str) -> Result<(), NEXMAError> {
        self.send("fill", serde_json::json!({ "elementId": element.element_id, "text": text })).await?;
        Ok(())
    }

    async fn clear_text(&mut self, element: &ElementRef) -> Result<(), NEXMAError> {
        self.send("clearText", serde_json::json!({ "elementId": element.element_id })).await?;
        Ok(())
    }

    async fn swipe(&mut self, gesture: &Gesture) -> Result<(), NEXMAError> {
        self.send(
            "swipe",
            serde_json::json!({
                "startX": gesture.start_x,
                "startY": gesture.start_y,
                "endX": gesture.end_x,
                "endY": gesture.end_y,
                "durationMs": gesture.duration_ms,
            }),
        )
        .await?;
        Ok(())
    }

    async fn screenshot(&mut self) -> Result<Vec<u8>, NEXMAError> {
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

    fn platform(&self) -> Platform {
        Platform::Android
    }
}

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

fn parse_bounds(val: &serde_json::Value) -> Option<Rect> {
    Some(Rect {
        x: val.get("x")?.as_i64()? as i32,
        y: val.get("y")?.as_i64()? as i32,
        width: val.get("width")?.as_u64()? as u32,
        height: val.get("height")?.as_u64()? as u32,
    })
}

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
