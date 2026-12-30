use nexma_core::{LocatorStrategy, NEXMAError, Platform};
use nexma_device::mock::MockAdapter;
use nexma_engine::{Engine, EngineConfig};
use std::time::Duration;

fn mock_session() -> nexma_engine::Session {
    let engine = Engine::default();
    let adapter = MockAdapter::new(Platform::Android).with_login_screen();
    engine.create_session(Box::new(adapter))
}

#[tokio::test]
async fn connect_and_disconnect() {
    let mut session = mock_session();
    let info = session.connect().await.unwrap();
    assert_eq!(info.name, "Mock Device");
    assert!(info.is_emulator);
    session.disconnect().await.unwrap();
}

#[tokio::test]
async fn launch_and_terminate_app() {
    let mut session = mock_session();
    session.connect().await.unwrap();
    session.launch_app("com.example.app").await.unwrap();
    session.terminate_app("com.example.app").await.unwrap();
}

#[tokio::test]
async fn find_element_by_test_id() {
    let mut session = mock_session();
    session.connect().await.unwrap();

    let el = session
        .find_element(&LocatorStrategy::TestId("welcome-title".into()))
        .await
        .unwrap();

    assert_eq!(el.text.as_deref(), Some("Welcome"));
    assert!(el.visible);
    assert!(el.enabled);
}

#[tokio::test]
async fn find_element_by_text() {
    let mut session = mock_session();
    session.connect().await.unwrap();

    let el = session
        .find_element(&LocatorStrategy::Text("Sign In".into()))
        .await
        .unwrap();

    assert_eq!(el.role.as_deref(), Some("button"));
}

#[tokio::test]
async fn find_element_by_role_with_name() {
    let mut session = mock_session();
    session.connect().await.unwrap();

    let el = session
        .find_element(&LocatorStrategy::Role {
            role: "button".into(),
            name: Some("Sign In".into()),
        })
        .await
        .unwrap();

    assert_eq!(el.element_id, "login-button");
}

#[tokio::test]
async fn find_element_by_placeholder() {
    let mut session = mock_session();
    session.connect().await.unwrap();

    let el = session
        .find_element(&LocatorStrategy::Placeholder("Enter username".into()))
        .await
        .unwrap();

    assert_eq!(el.element_id, "username-field");
}

#[tokio::test]
async fn element_not_found_returns_error() {
    let config = EngineConfig {
        default_timeout: Duration::from_millis(200),
        poll_interval: Duration::from_millis(50),
        ..Default::default()
    };
    let engine = Engine::new(config);
    let adapter = MockAdapter::new(Platform::Android).with_login_screen();
    let mut session = engine.create_session(Box::new(adapter));
    session.connect().await.unwrap();

    let result = session
        .find_element(&LocatorStrategy::TestId("nonexistent".into()))
        .await;

    assert!(result.is_err());
    match result.unwrap_err() {
        NEXMAError::ElementNotFound(_) => {}
        other => panic!("Expected ElementNotFound, got: {:?}", other),
    }
}

#[tokio::test]
async fn tap_element() {
    let mut session = mock_session();
    session.connect().await.unwrap();

    session
        .tap(&LocatorStrategy::TestId("login-btn".into()))
        .await
        .unwrap();
}

#[tokio::test]
async fn fill_and_clear_text() {
    let mut session = mock_session();
    session.connect().await.unwrap();

    session
        .fill(&LocatorStrategy::TestId("username-input".into()), "testuser")
        .await
        .unwrap();

    session
        .clear(&LocatorStrategy::TestId("username-input".into()))
        .await
        .unwrap();
}

#[tokio::test]
async fn get_hierarchy() {
    let mut session = mock_session();
    session.connect().await.unwrap();

    let snapshot = session.get_hierarchy().await.unwrap();
    assert_eq!(snapshot.root.role.as_deref(), Some("application"));
    assert!(!snapshot.root.children.is_empty());
}

#[tokio::test]
async fn screenshot() {
    let mut session = mock_session();
    session.connect().await.unwrap();

    let data = session.screenshot().await.unwrap();
    assert!(!data.is_empty());
    assert_eq!(&data[..4], &[0x89, 0x50, 0x4E, 0x47]); // PNG magic
}

#[tokio::test]
async fn swipe_gesture() {
    let mut session = mock_session();
    session.connect().await.unwrap();

    let gesture = nexma_core::Gesture {
        start_x: 540,
        start_y: 1500,
        end_x: 540,
        end_y: 500,
        duration_ms: 300,
    };
    session.swipe(&gesture).await.unwrap();
}

#[tokio::test]
async fn auto_wait_disabled_finds_immediately() {
    let config = EngineConfig {
        auto_wait: false,
        ..Default::default()
    };
    let engine = Engine::new(config);
    let adapter = MockAdapter::new(Platform::Android).with_login_screen();
    let mut session = engine.create_session(Box::new(adapter));
    session.connect().await.unwrap();

    let el = session
        .find_element(&LocatorStrategy::TestId("welcome-title".into()))
        .await
        .unwrap();

    assert_eq!(el.text.as_deref(), Some("Welcome"));
}

#[tokio::test]
async fn full_login_flow() {
    let mut session = mock_session();
    session.connect().await.unwrap();
    session.launch_app("com.example.app").await.unwrap();

    let welcome = session
        .find_element(&LocatorStrategy::TestId("welcome-title".into()))
        .await
        .unwrap();
    assert!(welcome.visible);

    session
        .fill(&LocatorStrategy::TestId("username-input".into()), "alice")
        .await
        .unwrap();

    session
        .fill(&LocatorStrategy::TestId("password-input".into()), "s3cret")
        .await
        .unwrap();

    session
        .tap(&LocatorStrategy::TestId("login-btn".into()))
        .await
        .unwrap();

    session.terminate_app("com.example.app").await.unwrap();
    session.disconnect().await.unwrap();
}
