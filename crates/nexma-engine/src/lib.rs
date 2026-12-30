use nexma_core::{
    ElementRef, Gesture, LocatorStrategy, NEXMAError, SessionId, UiSnapshot,
};
use nexma_device::DeviceAdapter;
use nexma_locator::LocatorResolver;
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct EngineConfig {
    pub default_timeout: Duration,
    pub action_timeout: Duration,
    pub assertion_timeout: Duration,
    pub poll_interval: Duration,
    pub auto_wait: bool,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            default_timeout: Duration::from_secs(10),
            action_timeout: Duration::from_secs(5),
            assertion_timeout: Duration::from_secs(5),
            poll_interval: Duration::from_millis(200),
            auto_wait: true,
        }
    }
}

pub struct Engine {
    pub config: EngineConfig,
}

impl Engine {
    pub fn new(config: EngineConfig) -> Self {
        Self { config }
    }

    pub fn create_session(&self, adapter: Box<dyn DeviceAdapter>) -> Session {
        Session {
            id: SessionId::new(),
            adapter,
            config: self.config.clone(),
        }
    }
}

impl Default for Engine {
    fn default() -> Self {
        Self::new(EngineConfig::default())
    }
}

pub struct Session {
    pub id: SessionId,
    pub adapter: Box<dyn DeviceAdapter>,
    pub config: EngineConfig,
}

impl Session {
    pub async fn connect(&mut self) -> Result<nexma_core::DeviceInfo, NEXMAError> {
        self.adapter.connect().await
    }

    pub async fn disconnect(&mut self) -> Result<(), NEXMAError> {
        self.adapter.disconnect().await
    }

    pub async fn launch_app(&mut self, app_id: &str) -> Result<(), NEXMAError> {
        self.adapter.launch_app(app_id).await
    }

    pub async fn terminate_app(&mut self, app_id: &str) -> Result<(), NEXMAError> {
        self.adapter.terminate_app(app_id).await
    }

    pub async fn get_hierarchy(&mut self) -> Result<UiSnapshot, NEXMAError> {
        self.adapter.get_hierarchy().await
    }

    pub async fn screenshot(&mut self) -> Result<Vec<u8>, NEXMAError> {
        self.adapter.screenshot().await
    }

    pub async fn swipe(&mut self, gesture: &Gesture) -> Result<(), NEXMAError> {
        self.adapter.swipe(gesture).await
    }

    pub async fn find_element(&mut self, locator: &LocatorStrategy) -> Result<ElementRef, NEXMAError> {
        if !self.config.auto_wait {
            let snapshot = self.adapter.get_hierarchy().await?;
            return LocatorResolver::resolve(&snapshot, locator);
        }

        let timeout = self.config.default_timeout;
        let poll = self.config.poll_interval;
        let start = Instant::now();
        let mut last_error = None::<NEXMAError>;

        loop {
            let snapshot = self.adapter.get_hierarchy().await?;
            match LocatorResolver::resolve(&snapshot, locator) {
                Ok(element) if element.visible && element.enabled => return Ok(element),
                Ok(element) if element.visible => return Ok(element),
                Ok(_) => {
                    last_error = Some(NEXMAError::ElementNotFound(
                        format!("{:?} (found but not visible/enabled)", locator),
                    ));
                }
                Err(e) => {
                    last_error = Some(e);
                }
            }

            if start.elapsed() >= timeout {
                return Err(last_error.unwrap_or_else(|| {
                    NEXMAError::Timeout(timeout.as_millis() as u64)
                }));
            }

            tokio::time::sleep(poll).await;
        }
    }

    pub async fn tap(&mut self, locator: &LocatorStrategy) -> Result<(), NEXMAError> {
        let element = self.find_element(locator).await?;
        self.adapter.tap(&element).await
    }

    pub async fn fill(&mut self, locator: &LocatorStrategy, text: &str) -> Result<(), NEXMAError> {
        let element = self.find_element(locator).await?;
        self.adapter.input_text(&element, text).await
    }

    pub async fn clear(&mut self, locator: &LocatorStrategy) -> Result<(), NEXMAError> {
        let element = self.find_element(locator).await?;
        self.adapter.clear_text(&element).await
    }
}
