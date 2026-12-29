use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TestStatus {
    Passed,
    Failed,
    Skipped,
}

impl TestStatus {
    fn css_class(&self) -> &'static str {
        match self {
            TestStatus::Passed => "passed",
            TestStatus::Failed => "failed",
            TestStatus::Skipped => "skipped",
        }
    }

    fn label(&self) -> &'static str {
        match self {
            TestStatus::Passed => "PASSED",
            TestStatus::Failed => "FAILED",
            TestStatus::Skipped => "SKIPPED",
        }
    }

    fn icon(&self) -> &'static str {
        match self {
            TestStatus::Passed => "&#10003;",
            TestStatus::Failed => "&#10007;",
            TestStatus::Skipped => "&#8212;",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestError {
    pub message: String,
    pub stack: Option<String>,
    pub screenshot: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestStep {
    pub action: String,
    pub target: String,
    pub status: TestStatus,
    pub duration_ms: u64,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestResult {
    pub name: String,
    pub status: TestStatus,
    pub duration_ms: u64,
    pub error: Option<TestError>,
    pub screenshot: Option<String>,
    pub steps: Vec<TestStep>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestSuite {
    pub name: String,
    pub platform: String,
    pub device: String,
    pub started_at: DateTime<Utc>,
    pub finished_at: DateTime<Utc>,
    pub results: Vec<TestResult>,
}

impl TestSuite {
    fn total_duration_ms(&self) -> i64 {
        (self.finished_at - self.started_at).num_milliseconds()
    }

    fn count_by_status(&self, status: TestStatus) -> usize {
        self.results.iter().filter(|r| r.status == status).count()
    }
}

pub struct Reporter {
    output_dir: PathBuf,
    suite: TestSuite,
}

impl Reporter {
    pub fn new(output_dir: PathBuf, name: String, platform: String, device: String) -> Self {
        let now = Utc::now();
        Self {
            output_dir,
            suite: TestSuite {
                name,
                platform,
                device,
                started_at: now,
                finished_at: now,
                results: Vec::new(),
            },
        }
    }

    pub fn add_result(&mut self, result: TestResult) {
        self.suite.results.push(result);
        self.suite.finished_at = Utc::now();
    }

    pub fn generate_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(&self.suite)
    }

    pub fn generate_html(&self) -> String {
        let suite = &self.suite;
        let total = suite.results.len();
        let passed = suite.count_by_status(TestStatus::Passed);
        let failed = suite.count_by_status(TestStatus::Failed);
        let skipped = suite.count_by_status(TestStatus::Skipped);
        let duration = format_duration(suite.total_duration_ms() as u64);

        let mut test_cards = String::new();
        for (i, result) in suite.results.iter().enumerate() {
            test_cards.push_str(&render_test_card(i, result));
        }

        format!(
            r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>{title} — Test Report</title>
<style>
*{{margin:0;padding:0;box-sizing:border-box}}
body{{background:#0d1117;color:#c9d1d9;font-family:-apple-system,BlinkMacSystemFont,'Segoe UI',Helvetica,Arial,sans-serif;line-height:1.5;padding:24px;max-width:1200px;margin:0 auto}}
a{{color:#58a6ff;text-decoration:none}}
.header{{margin-bottom:24px}}
.header h1{{font-size:1.6rem;color:#fff;margin-bottom:4px}}
.header .meta{{color:#8b949e;font-size:0.85rem}}
.summary{{display:flex;gap:12px;margin-bottom:24px;flex-wrap:wrap}}
.stat{{background:#161b22;border:1px solid #30363d;border-radius:8px;padding:16px 24px;min-width:120px;text-align:center}}
.stat .value{{font-size:1.8rem;font-weight:700;color:#fff}}
.stat .label{{font-size:0.78rem;color:#8b949e;text-transform:uppercase;letter-spacing:0.5px;margin-top:2px}}
.stat.passed .value{{color:#3fb950}}
.stat.failed .value{{color:#f85149}}
.stat.skipped .value{{color:#d29922}}
.filters{{display:flex;gap:8px;margin-bottom:20px;flex-wrap:wrap}}
.filters button{{background:#21262d;border:1px solid #30363d;color:#c9d1d9;padding:6px 16px;border-radius:20px;cursor:pointer;font-size:0.82rem;transition:all .15s}}
.filters button:hover{{border-color:#58a6ff;color:#58a6ff}}
.filters button.active{{background:#1f6feb;border-color:#1f6feb;color:#fff}}
.card{{background:#161b22;border:1px solid #30363d;border-radius:10px;margin-bottom:10px;overflow:hidden;transition:border-color .15s}}
.card:hover{{border-color:#484f58}}
.card-header{{display:flex;align-items:center;gap:12px;padding:14px 18px;cursor:pointer;user-select:none}}
.card-header .icon{{width:24px;height:24px;border-radius:50%;display:flex;align-items:center;justify-content:center;font-size:0.85rem;flex-shrink:0}}
.card-header .icon.passed{{background:#23863633;color:#3fb950}}
.card-header .icon.failed{{background:#f8514933;color:#f85149}}
.card-header .icon.skipped{{background:#d2992233;color:#d29922}}
.card-header .name{{flex:1;font-weight:600;color:#e6edf3;font-size:0.95rem}}
.card-header .badge{{font-size:0.72rem;font-weight:700;padding:2px 10px;border-radius:12px;text-transform:uppercase;letter-spacing:0.3px}}
.badge.passed{{background:#23863633;color:#3fb950}}
.badge.failed{{background:#f8514933;color:#f85149}}
.badge.skipped{{background:#d2992233;color:#d29922}}
.card-header .dur{{color:#8b949e;font-size:0.82rem;margin-left:8px}}
.card-header .arrow{{color:#484f58;font-size:0.9rem;transition:transform .2s}}
.card-header .arrow.open{{transform:rotate(90deg)}}
.card-body{{display:none;padding:0 18px 16px;border-top:1px solid #21262d}}
.card-body.open{{display:block}}
.steps{{margin-top:12px}}
.step{{display:flex;align-items:flex-start;gap:10px;padding:8px 0;border-bottom:1px solid #21262d;font-size:0.85rem}}
.step:last-child{{border-bottom:none}}
.step .s-icon{{width:18px;height:18px;border-radius:50%;display:flex;align-items:center;justify-content:center;font-size:0.65rem;flex-shrink:0;margin-top:2px}}
.step .s-action{{color:#58a6ff;font-weight:600;min-width:70px}}
.step .s-target{{flex:1;color:#c9d1d9}}
.step .s-dur{{color:#8b949e;font-size:0.78rem;white-space:nowrap}}
.step .s-err{{color:#f85149;font-size:0.82rem;margin-top:4px}}
.error-block{{background:#1c0d0e;border:1px solid #f8514944;border-radius:8px;padding:14px;margin-top:12px}}
.error-block .err-msg{{color:#f85149;font-weight:600;margin-bottom:6px}}
.error-block .err-stack{{color:#8b949e;font-size:0.78rem;white-space:pre-wrap;font-family:'SF Mono',Monaco,Menlo,monospace}}
.screenshot{{margin-top:12px}}
.screenshot img{{max-width:320px;border-radius:6px;border:1px solid #30363d;cursor:pointer;transition:transform .15s}}
.screenshot img:hover{{transform:scale(1.02)}}
.empty{{text-align:center;color:#8b949e;padding:40px;font-size:0.95rem}}
</style>
</head>
<body>
<div class="header">
<h1>{title}</h1>
<div class="meta">{platform} &middot; {device} &middot; {started} &middot; {duration}</div>
</div>

<div class="summary">
<div class="stat"><div class="value">{total}</div><div class="label">Total</div></div>
<div class="stat passed"><div class="value">{passed}</div><div class="label">Passed</div></div>
<div class="stat failed"><div class="value">{failed}</div><div class="label">Failed</div></div>
<div class="stat skipped"><div class="value">{skipped}</div><div class="label">Skipped</div></div>
<div class="stat"><div class="value">{duration_short}</div><div class="label">Duration</div></div>
</div>

<div class="filters">
<button class="active" onclick="filterTests('all')">All ({total})</button>
<button onclick="filterTests('passed')">Passed ({passed})</button>
<button onclick="filterTests('failed')">Failed ({failed})</button>
<button onclick="filterTests('skipped')">Skipped ({skipped})</button>
</div>

<div id="tests">
{test_cards}
</div>

{empty_msg}

<script>
function toggleCard(id){{
  var b=document.getElementById('body-'+id);
  var a=document.getElementById('arrow-'+id);
  if(b.classList.contains('open')){{b.classList.remove('open');a.classList.remove('open')}}
  else{{b.classList.add('open');a.classList.add('open')}}
}}
function filterTests(status){{
  var cards=document.querySelectorAll('.card');
  cards.forEach(function(c){{
    if(status==='all'||c.dataset.status===status)c.style.display='';
    else c.style.display='none';
  }});
  var btns=document.querySelectorAll('.filters button');
  btns.forEach(function(b){{b.classList.remove('active')}});
  event.target.classList.add('active');
}}
</script>
</body>
</html>"##,
            title = html_escape(&suite.name),
            platform = html_escape(&suite.platform),
            device = html_escape(&suite.device),
            started = suite.started_at.format("%Y-%m-%d %H:%M:%S UTC"),
            duration = duration,
            duration_short = format_duration_short(suite.total_duration_ms() as u64),
            total = total,
            passed = passed,
            failed = failed,
            skipped = skipped,
            test_cards = test_cards,
            empty_msg = if total == 0 { r#"<div class="empty">No test results to display.</div>"# } else { "" },
        )
    }

    pub fn write_report(&self) -> std::io::Result<PathBuf> {
        std::fs::create_dir_all(&self.output_dir)?;

        let html_path = self.output_dir.join("report.html");
        std::fs::write(&html_path, self.generate_html())?;

        let json_path = self.output_dir.join("report.json");
        if let Ok(json) = self.generate_json() {
            std::fs::write(&json_path, json)?;
        }

        Ok(html_path)
    }

    pub fn from_suite(output_dir: PathBuf, suite: TestSuite) -> Self {
        Self { output_dir, suite }
    }
}

fn render_test_card(index: usize, result: &TestResult) -> String {
    let status_class = result.status.css_class();
    let status_label = result.status.label();
    let status_icon = result.status.icon();
    let duration = format_duration(result.duration_ms);

    let mut steps_html = String::new();
    for step in &result.steps {
        let s_class = step.status.css_class();
        let s_icon = step.status.icon();
        let s_dur = format_duration(step.duration_ms);
        let s_err = match &step.error {
            Some(e) => format!(r#"<div class="s-err">{}</div>"#, html_escape(e)),
            None => String::new(),
        };
        steps_html.push_str(&format!(
            r#"<div class="step"><span class="s-icon {s_class}">{s_icon}</span><span class="s-action">{action}</span><span class="s-target">{target}{s_err}</span><span class="s-dur">{s_dur}</span></div>"#,
            s_class = s_class,
            s_icon = s_icon,
            action = html_escape(&step.action),
            target = html_escape(&step.target),
            s_err = s_err,
            s_dur = s_dur,
        ));
    }

    let error_html = match &result.error {
        Some(err) => {
            let stack = match &err.stack {
                Some(s) => format!(r#"<div class="err-stack">{}</div>"#, html_escape(s)),
                None => String::new(),
            };
            let err_screenshot = match &err.screenshot {
                Some(b64) => format!(
                    r#"<div class="screenshot"><img src="data:image/png;base64,{}" alt="Error screenshot"></div>"#,
                    b64
                ),
                None => String::new(),
            };
            format!(
                r#"<div class="error-block"><div class="err-msg">{msg}</div>{stack}{err_screenshot}</div>"#,
                msg = html_escape(&err.message),
                stack = stack,
                err_screenshot = err_screenshot,
            )
        }
        None => String::new(),
    };

    let screenshot_html = match &result.screenshot {
        Some(b64) if !b64.is_empty() => format!(
            r#"<div class="screenshot"><img src="data:image/png;base64,{}" alt="Test screenshot"></div>"#,
            b64
        ),
        _ => String::new(),
    };

    let steps_section = if result.steps.is_empty() {
        String::new()
    } else {
        format!(r#"<div class="steps">{}</div>"#, steps_html)
    };

    format!(
        r##"<div class="card" data-status="{status_class}">
<div class="card-header" onclick="toggleCard({idx})">
<span class="icon {status_class}">{status_icon}</span>
<span class="name">{name}</span>
<span class="badge {status_class}">{status_label}</span>
<span class="dur">{duration}</span>
<span class="arrow" id="arrow-{idx}">&#9654;</span>
</div>
<div class="card-body" id="body-{idx}">
{steps_section}
{error_html}
{screenshot_html}
</div>
</div>"##,
        idx = index,
        status_class = status_class,
        status_icon = status_icon,
        name = html_escape(&result.name),
        status_label = status_label,
        duration = duration,
        steps_section = steps_section,
        error_html = error_html,
        screenshot_html = screenshot_html,
    )
}

fn format_duration(ms: u64) -> String {
    if ms < 1000 {
        format!("{}ms", ms)
    } else if ms < 60_000 {
        format!("{:.1}s", ms as f64 / 1000.0)
    } else {
        let mins = ms / 60_000;
        let secs = (ms % 60_000) / 1000;
        format!("{}m {}s", mins, secs)
    }
}

fn format_duration_short(ms: u64) -> String {
    if ms < 1000 {
        format!("{}ms", ms)
    } else if ms < 60_000 {
        format!("{:.1}s", ms as f64 / 1000.0)
    } else {
        let mins = ms / 60_000;
        let secs = (ms % 60_000) / 1000;
        format!("{}:{:02}", mins, secs)
    }
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#x27;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_empty_report() {
        let reporter = Reporter::new(
            PathBuf::from("/tmp"),
            "Test Suite".into(),
            "Android".into(),
            "Pixel 7".into(),
        );
        let html = reporter.generate_html();
        assert!(html.contains("Test Suite"));
        assert!(html.contains("No test results to display"));
    }

    #[test]
    fn test_generate_report_with_results() {
        let mut reporter = Reporter::new(
            PathBuf::from("/tmp"),
            "Login Tests".into(),
            "Android".into(),
            "emulator-5554".into(),
        );
        reporter.add_result(TestResult {
            name: "Customer login".into(),
            status: TestStatus::Passed,
            duration_ms: 3200,
            error: None,
            screenshot: None,
            steps: vec![
                TestStep {
                    action: "fill".into(),
                    target: "Username".into(),
                    status: TestStatus::Passed,
                    duration_ms: 450,
                    error: None,
                },
                TestStep {
                    action: "fill".into(),
                    target: "Password".into(),
                    status: TestStatus::Passed,
                    duration_ms: 380,
                    error: None,
                },
                TestStep {
                    action: "tap".into(),
                    target: "Login button".into(),
                    status: TestStatus::Passed,
                    duration_ms: 1200,
                    error: None,
                },
                TestStep {
                    action: "assert".into(),
                    target: "Dashboard visible".into(),
                    status: TestStatus::Passed,
                    duration_ms: 800,
                    error: None,
                },
            ],
        });
        reporter.add_result(TestResult {
            name: "Invalid credentials".into(),
            status: TestStatus::Failed,
            duration_ms: 5100,
            error: Some(TestError {
                message: "Expected error toast to be visible".into(),
                stack: Some("at login.test.ts:28:5\n  at runTest (runner.ts:44:3)".into()),
                screenshot: None,
            }),
            screenshot: None,
            steps: vec![
                TestStep {
                    action: "fill".into(),
                    target: "Username".into(),
                    status: TestStatus::Passed,
                    duration_ms: 400,
                    error: None,
                },
                TestStep {
                    action: "tap".into(),
                    target: "Login button".into(),
                    status: TestStatus::Passed,
                    duration_ms: 300,
                    error: None,
                },
                TestStep {
                    action: "assert".into(),
                    target: "Error toast visible".into(),
                    status: TestStatus::Failed,
                    duration_ms: 5000,
                    error: Some("Timed out waiting for element".into()),
                },
            ],
        });

        let html = reporter.generate_html();
        assert!(html.contains("Login Tests"));
        assert!(html.contains("Customer login"));
        assert!(html.contains("PASSED"));
        assert!(html.contains("FAILED"));
        assert!(html.contains("Expected error toast"));
    }

    #[test]
    fn test_json_report() {
        let reporter = Reporter::new(
            PathBuf::from("/tmp"),
            "Suite".into(),
            "iOS".into(),
            "iPhone 15".into(),
        );
        let json = reporter.generate_json().unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed["name"], "Suite");
        assert_eq!(parsed["platform"], "iOS");
    }

    #[test]
    fn test_format_duration() {
        assert_eq!(format_duration(50), "50ms");
        assert_eq!(format_duration(1500), "1.5s");
        assert_eq!(format_duration(65000), "1m 5s");
    }

    #[test]
    fn test_html_escape() {
        assert_eq!(html_escape("<script>alert('xss')</script>"), "&lt;script&gt;alert(&#x27;xss&#x27;)&lt;/script&gt;");
    }
}
