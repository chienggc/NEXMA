use nexma_core::{ElementRef, Gesture, LocatorStrategy, NEXMAError};
use nexma_device::DeviceAdapter;
use nexma_engine::{Engine, EngineConfig, Session};
use nexma_protocol::{ErrorCode, ProtocolRequest, ProtocolResponse};
use serde_json::json;
use std::collections::HashMap;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

struct SessionState {
    session: Session,
    elements: HashMap<String, ElementRef>,
}

fn create_adapter(
    platform: &str,
    device: &Option<String>,
) -> Result<Box<dyn DeviceAdapter>, NEXMAError> {
    match platform {
        "android" => {
            let device_id = device.as_deref().unwrap_or("emulator-5554");
            Ok(Box::new(nexma_android::AndroidAdapter::new(device_id)))
        }
        "ios" => {
            #[cfg(target_os = "macos")]
            {
                let device_id = device.as_deref().unwrap_or("booted");
                Ok(Box::new(nexma_ios::IosAdapter::new(device_id, true)))
            }
            #[cfg(not(target_os = "macos"))]
            {
                Err(NEXMAError::PlatformNotSupported(
                    "iOS requires macOS".into(),
                ))
            }
        }
        "mock" => {
            let plat = nexma_core::Platform::Android;
            Ok(Box::new(
                nexma_device::mock::MockAdapter::new(plat).with_login_screen(),
            ))
        }
        other => Err(NEXMAError::PlatformNotSupported(format!(
            "Unknown platform: {}",
            other
        ))),
    }
}

pub async fn run_serve(
    platform: Option<String>,
    device: Option<String>,
    app: Option<String>,
) -> Result<(), Box<dyn std::error::Error>> {
    let plat = platform.unwrap_or_else(|| "android".to_string());
    let engine = Engine::new(EngineConfig::default());
    let mut active_session: Option<SessionState> = None;

    let stdin = tokio::io::stdin();
    let mut stdout = tokio::io::stdout();
    let mut reader = BufReader::new(stdin);
    let mut line = String::new();

    tracing::info!(platform = %plat, "NEXMA serve started");

    loop {
        line.clear();
        let bytes_read = reader.read_line(&mut line).await?;
        if bytes_read == 0 {
            tracing::info!("stdin closed, shutting down");
            break;
        }

        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let request: ProtocolRequest = match serde_json::from_str(trimmed) {
            Ok(r) => r,
            Err(e) => {
                let resp =
                    ProtocolResponse::error("unknown", ErrorCode::ProtocolMismatch, &e.to_string());
                write_response(&mut stdout, &resp).await?;
                continue;
            }
        };

        let response = handle_request(
            &request,
            &engine,
            &mut active_session,
            &plat,
            &device,
            &app,
        )
        .await;

        write_response(&mut stdout, &response).await?;
    }

    Ok(())
}

async fn write_response(
    stdout: &mut tokio::io::Stdout,
    response: &ProtocolResponse,
) -> Result<(), std::io::Error> {
    let json = serde_json::to_string(response).unwrap_or_else(|_| {
        r#"{"protocolVersion":"1","requestId":"error","success":false}"#.to_string()
    });
    stdout.write_all(json.as_bytes()).await?;
    stdout.write_all(b"\n").await?;
    stdout.flush().await?;
    Ok(())
}

fn parse_locator(payload: &serde_json::Value) -> Result<LocatorStrategy, String> {
    let strategy = payload
        .get("strategy")
        .and_then(|v| v.as_str())
        .ok_or("missing 'strategy' field")?;
    let value = payload
        .get("value")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    match strategy {
        "testId" | "accessibilityId" => Ok(LocatorStrategy::TestId(value)),
        "label" | "accessibilityLabel" => Ok(LocatorStrategy::AccessibilityLabel(value)),
        "text" => Ok(LocatorStrategy::Text(value)),
        "placeholder" => Ok(LocatorStrategy::Placeholder(value)),
        "xpath" => Ok(LocatorStrategy::XPath(value)),
        "role" => {
            let name = payload
                .get("name")
                .and_then(|v| v.as_str())
                .map(String::from);
            Ok(LocatorStrategy::Role { role: value, name })
        }
        other => Err(format!("unknown locator strategy: {}", other)),
    }
}

async fn handle_request(
    request: &ProtocolRequest,
    engine: &Engine,
    active_session: &mut Option<SessionState>,
    platform: &str,
    device: &Option<String>,
    app: &Option<String>,
) -> ProtocolResponse {
    let rid = &request.request_id;
    let cmd = request.command.as_str();
    let payload = &request.payload;

    match cmd {
        "ping" => ProtocolResponse::success(
            rid,
            Some(json!({ "status": "ok", "platform": platform })),
        ),

        "createSession" => {
            let adapter = match create_adapter(platform, device) {
                Ok(a) => a,
                Err(e) => {
                    return ProtocolResponse::error(rid, ErrorCode::AdapterError, &e.to_string())
                }
            };

            let mut session = engine.create_session(adapter);

            if let Err(e) = session.connect().await {
                return ProtocolResponse::error(rid, ErrorCode::AdapterError, &e.to_string());
            }

            let session_id = session.id.0.clone();

            if let Some(ref app_id) = app {
                if let Err(e) = session.launch_app(app_id).await {
                    return ProtocolResponse::error(rid, ErrorCode::AdapterError, &e.to_string());
                }
            }

            *active_session = Some(SessionState {
                session,
                elements: HashMap::new(),
            });

            ProtocolResponse::success(rid, Some(json!({ "sessionId": session_id })))
        }

        "destroySession" => {
            if let Some(ref mut state) = active_session {
                if let Some(ref app_id) = app {
                    let _ = state.session.terminate_app(app_id).await;
                }
                let _ = state.session.disconnect().await;
            }
            *active_session = None;
            ProtocolResponse::success(rid, None)
        }

        "launchApp" => {
            let Some(ref mut state) = active_session else {
                return ProtocolResponse::error(
                    rid,
                    ErrorCode::SessionNotFound,
                    "No active session",
                );
            };
            let app_id = payload
                .get("appId")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            match state.session.launch_app(app_id).await {
                Ok(()) => ProtocolResponse::success(rid, None),
                Err(e) => error_to_response(rid, &e),
            }
        }

        "terminateApp" => {
            let Some(ref mut state) = active_session else {
                return ProtocolResponse::error(
                    rid,
                    ErrorCode::SessionNotFound,
                    "No active session",
                );
            };
            let app_id = payload
                .get("appId")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            match state.session.terminate_app(app_id).await {
                Ok(()) => ProtocolResponse::success(rid, None),
                Err(e) => error_to_response(rid, &e),
            }
        }

        "findElement" | "waitForElement" => {
            let Some(ref mut state) = active_session else {
                return ProtocolResponse::error(
                    rid,
                    ErrorCode::SessionNotFound,
                    "No active session",
                );
            };
            let locator = match parse_locator(payload) {
                Ok(l) => l,
                Err(e) => return ProtocolResponse::error(rid, ErrorCode::InvalidCommand, &e),
            };
            match state.session.find_element(&locator).await {
                Ok(element) => {
                    let eid = element.element_id.clone();
                    let data = serde_json::to_value(&element).unwrap_or_default();
                    state.elements.insert(eid, element);
                    ProtocolResponse::success(rid, Some(data))
                }
                Err(e) => error_to_response(rid, &e),
            }
        }

        "tap" => {
            let Some(ref mut state) = active_session else {
                return ProtocolResponse::error(
                    rid,
                    ErrorCode::SessionNotFound,
                    "No active session",
                );
            };
            let eid = payload
                .get("elementId")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let Some(element) = state.elements.get(eid).cloned() else {
                return ProtocolResponse::error(
                    rid,
                    ErrorCode::ElementNotFound,
                    &format!("Element {} not in cache", eid),
                );
            };
            match state.session.adapter.tap(&element).await {
                Ok(()) => ProtocolResponse::success(rid, None),
                Err(e) => error_to_response(rid, &e),
            }
        }

        "fill" => {
            let Some(ref mut state) = active_session else {
                return ProtocolResponse::error(
                    rid,
                    ErrorCode::SessionNotFound,
                    "No active session",
                );
            };
            let eid = payload
                .get("elementId")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let text = payload
                .get("text")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let Some(element) = state.elements.get(eid).cloned() else {
                return ProtocolResponse::error(
                    rid,
                    ErrorCode::ElementNotFound,
                    &format!("Element {} not in cache", eid),
                );
            };
            match state.session.adapter.input_text(&element, text).await {
                Ok(()) => ProtocolResponse::success(rid, None),
                Err(e) => error_to_response(rid, &e),
            }
        }

        "clear" => {
            let Some(ref mut state) = active_session else {
                return ProtocolResponse::error(
                    rid,
                    ErrorCode::SessionNotFound,
                    "No active session",
                );
            };
            let eid = payload
                .get("elementId")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let Some(element) = state.elements.get(eid).cloned() else {
                return ProtocolResponse::error(
                    rid,
                    ErrorCode::ElementNotFound,
                    &format!("Element {} not in cache", eid),
                );
            };
            match state.session.adapter.clear_text(&element).await {
                Ok(()) => ProtocolResponse::success(rid, None),
                Err(e) => error_to_response(rid, &e),
            }
        }

        "swipe" => {
            let Some(ref mut state) = active_session else {
                return ProtocolResponse::error(
                    rid,
                    ErrorCode::SessionNotFound,
                    "No active session",
                );
            };
            let gesture = Gesture {
                start_x: payload
                    .get("startX")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0) as i32,
                start_y: payload
                    .get("startY")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0) as i32,
                end_x: payload
                    .get("endX")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0) as i32,
                end_y: payload
                    .get("endY")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0) as i32,
                duration_ms: payload
                    .get("durationMs")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(300),
            };
            match state.session.swipe(&gesture).await {
                Ok(()) => ProtocolResponse::success(rid, None),
                Err(e) => error_to_response(rid, &e),
            }
        }

        "screenshot" => {
            let Some(ref mut state) = active_session else {
                return ProtocolResponse::error(
                    rid,
                    ErrorCode::SessionNotFound,
                    "No active session",
                );
            };
            match state.session.screenshot().await {
                Ok(data) => {
                    use base64::Engine as _;
                    let b64 = base64::engine::general_purpose::STANDARD.encode(&data);
                    let size = data.len();
                    ProtocolResponse::success(
                        rid,
                        Some(json!({
                            "data": b64,
                            "format": "png",
                            "size": size,
                        })),
                    )
                }
                Err(e) => error_to_response(rid, &e),
            }
        }

        "getHierarchy" => {
            let Some(ref mut state) = active_session else {
                return ProtocolResponse::error(
                    rid,
                    ErrorCode::SessionNotFound,
                    "No active session",
                );
            };
            match state.session.get_hierarchy().await {
                Ok(snapshot) => {
                    let data = serde_json::to_value(&snapshot).unwrap_or_default();
                    ProtocolResponse::success(rid, Some(data))
                }
                Err(e) => error_to_response(rid, &e),
            }
        }

        "isVisible" => {
            let Some(ref state) = active_session else {
                return ProtocolResponse::error(
                    rid,
                    ErrorCode::SessionNotFound,
                    "No active session",
                );
            };
            let eid = payload
                .get("elementId")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            match state.elements.get(eid) {
                Some(el) => {
                    ProtocolResponse::success(rid, Some(json!({ "visible": el.visible })))
                }
                None => ProtocolResponse::error(
                    rid,
                    ErrorCode::ElementNotFound,
                    &format!("Element {} not in cache", eid),
                ),
            }
        }

        "isEnabled" => {
            let Some(ref state) = active_session else {
                return ProtocolResponse::error(
                    rid,
                    ErrorCode::SessionNotFound,
                    "No active session",
                );
            };
            let eid = payload
                .get("elementId")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            match state.elements.get(eid) {
                Some(el) => {
                    ProtocolResponse::success(rid, Some(json!({ "enabled": el.enabled })))
                }
                None => ProtocolResponse::error(
                    rid,
                    ErrorCode::ElementNotFound,
                    &format!("Element {} not in cache", eid),
                ),
            }
        }

        "getText" => {
            let Some(ref state) = active_session else {
                return ProtocolResponse::error(
                    rid,
                    ErrorCode::SessionNotFound,
                    "No active session",
                );
            };
            let eid = payload
                .get("elementId")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            match state.elements.get(eid) {
                Some(el) => ProtocolResponse::success(rid, Some(json!({ "text": el.text }))),
                None => ProtocolResponse::error(
                    rid,
                    ErrorCode::ElementNotFound,
                    &format!("Element {} not in cache", eid),
                ),
            }
        }

        other => ProtocolResponse::error(
            rid,
            ErrorCode::InvalidCommand,
            &format!("Unknown command: {}", other),
        ),
    }
}

fn error_to_response(request_id: &str, error: &NEXMAError) -> ProtocolResponse {
    let code = match error {
        NEXMAError::ElementNotFound(_) => ErrorCode::ElementNotFound,
        NEXMAError::AmbiguousLocator(_, _) => ErrorCode::ElementNotFound,
        NEXMAError::Timeout(_) => ErrorCode::Timeout,
        NEXMAError::DeviceNotFound(_) => ErrorCode::DeviceNotConnected,
        NEXMAError::Adapter(_) => ErrorCode::AdapterError,
        NEXMAError::Protocol(_) => ErrorCode::ProtocolMismatch,
        _ => ErrorCode::Unknown,
    };
    ProtocolResponse::error(request_id, code, &error.to_string())
}
