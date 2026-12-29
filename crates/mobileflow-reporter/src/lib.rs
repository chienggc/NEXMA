use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestReport {
    pub name: String,
    pub started_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
    pub results: Vec<TestResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestResult {
    pub test_name: String,
    pub status: TestStatus,
    pub duration_ms: u64,
    pub error: Option<String>,
    pub screenshots: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TestStatus {
    Passed,
    Failed,
    Skipped,
    TimedOut,
}

pub struct Reporter;

impl Reporter {
    pub fn new() -> Self {
        Self
    }

    pub fn generate_html(_report: &TestReport) -> String {
        // TODO: Phase 5 — generate HTML report
        String::from("<html><body>Report not yet implemented</body></html>")
    }

    pub fn generate_json(report: &TestReport) -> String {
        serde_json::to_string_pretty(report).unwrap_or_default()
    }
}

impl Default for Reporter {
    fn default() -> Self {
        Self::new()
    }
}
