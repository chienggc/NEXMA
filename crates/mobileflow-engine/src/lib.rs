use mobileflow_core::{
    CommandResult, ElementRef, Gesture, LocatorStrategy, MobileFlowError, SessionId,
};
use mobileflow_device::DeviceAdapter;
use mobileflow_locator::LocatorResolver;
use std::time::Duration;

pub struct EngineConfig {
    pub default_timeout: Duration,
    pub action_timeout: Duration,
    pub assertion_timeout: Duration,
    pub auto_wait: bool,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            default_timeout: Duration::from_secs(10),
            action_timeout: Duration::from_secs(5),
            assertion_timeout: Duration::from_secs(5),
            auto_wait: true,
        }
    }
}

pub struct Engine {
    config: EngineConfig,
}

impl Engine {
    pub fn new(config: EngineConfig) -> Self {
        Self { config }
    }

    pub fn create_session(&self) -> Session {
        Session {
            id: SessionId::new(),
            config: &self.config,
        }
    }
}

pub struct Session<'a> {
    pub id: SessionId,
    config: &'a EngineConfig,
}

impl<'a> Session<'a> {
    pub async fn find_element(
        &self,
        adapter: &dyn DeviceAdapter,
        locator: &LocatorStrategy,
    ) -> Result<ElementRef, MobileFlowError> {
        let timeout = self.config.default_timeout;
        let start = std::time::Instant::now();

        loop {
            let snapshot = adapter.get_hierarchy().await?;
            match LocatorResolver::resolve(&snapshot, locator) {
                Ok(element) if element.visible => return Ok(element),
                Ok(_) if start.elapsed() < timeout => {
                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
                Ok(_) => {
                    return Err(MobileFlowError::Timeout(timeout.as_millis() as u64));
                }
                Err(_) if start.elapsed() < timeout => {
                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
                Err(e) => return Err(e),
            }
        }
    }

    pub async fn tap(
        &self,
        adapter: &dyn DeviceAdapter,
        locator: &LocatorStrategy,
    ) -> Result<(), MobileFlowError> {
        let element = self.find_element(adapter, locator).await?;
        adapter.tap(&element).await
    }

    pub async fn fill(
        &self,
        adapter: &dyn DeviceAdapter,
        locator: &LocatorStrategy,
        text: &str,
    ) -> Result<(), MobileFlowError> {
        let element = self.find_element(adapter, locator).await?;
        adapter.input_text(&element, text).await
    }

    pub async fn swipe(
        &self,
        adapter: &dyn DeviceAdapter,
        gesture: &Gesture,
    ) -> Result<(), MobileFlowError> {
        adapter.swipe(gesture).await
    }

    pub async fn screenshot(
        &self,
        adapter: &dyn DeviceAdapter,
    ) -> Result<Vec<u8>, MobileFlowError> {
        adapter.screenshot().await
    }

    pub async fn launch(
        &self,
        adapter: &dyn DeviceAdapter,
        app_id: &str,
    ) -> Result<(), MobileFlowError> {
        adapter.launch(app_id).await
    }

    pub async fn execute_command(
        &self,
        adapter: &dyn DeviceAdapter,
        command: &mobileflow_core::Command,
    ) -> Result<CommandResult, MobileFlowError> {
        match command {
            mobileflow_core::Command::Tap { element } => {
                adapter.tap(element).await?;
                Ok(CommandResult::Ok)
            }
            mobileflow_core::Command::Fill { element, text } => {
                adapter.input_text(element, text).await?;
                Ok(CommandResult::Ok)
            }
            mobileflow_core::Command::Swipe { gesture } => {
                adapter.swipe(gesture).await?;
                Ok(CommandResult::Ok)
            }
            mobileflow_core::Command::Screenshot => {
                let data = adapter.screenshot().await?;
                Ok(CommandResult::Screenshot(data))
            }
            mobileflow_core::Command::Launch { app_id } => {
                adapter.launch(app_id).await?;
                Ok(CommandResult::Ok)
            }
            mobileflow_core::Command::Terminate { app_id } => {
                adapter.terminate(app_id).await?;
                Ok(CommandResult::Ok)
            }
            mobileflow_core::Command::GetHierarchy => {
                let snapshot = adapter.get_hierarchy().await?;
                Ok(CommandResult::Hierarchy(snapshot))
            }
            mobileflow_core::Command::FindElement { locator } => {
                let element = self.find_element(adapter, locator).await?;
                Ok(CommandResult::Element(element))
            }
        }
    }
}
