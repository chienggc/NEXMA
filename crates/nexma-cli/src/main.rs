use clap::{Parser, Subcommand};
use std::path::Path;

mod serve;

#[derive(Parser)]
#[command(
    name = "nexma",
    version,
    about = "NEXMA — cross-platform mobile automation framework"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Create a new NEXMA test project
    Init {
        /// Project directory name
        name: Option<String>,
    },

    /// Check environment setup and dependencies
    Doctor,

    /// List connected devices and emulators
    Devices,

    /// Run tests
    Test {
        /// Test file or directory
        path: Option<String>,

        /// Filter tests by name
        #[arg(short, long)]
        grep: Option<String>,

        /// Target platform (android, ios)
        #[arg(short, long)]
        platform: Option<String>,

        /// Number of parallel workers
        #[arg(short, long, default_value = "1")]
        workers: u32,
    },

    /// Launch the interactive element inspector
    Inspect {
        /// Target platform (android, ios)
        #[arg(short, long)]
        platform: Option<String>,

        /// Device serial or UDID
        #[arg(short, long)]
        device: Option<String>,
    },

    /// Start the engine in IPC mode (stdin/stdout JSON)
    Serve {
        /// Target platform (android, ios, mock)
        #[arg(short, long)]
        platform: Option<String>,

        /// Device serial or UDID
        #[arg(short, long)]
        device: Option<String>,

        /// App ID to automate
        #[arg(short, long)]
        app: Option<String>,

        /// Use mock adapter (simulates a device without real hardware)
        #[arg(long)]
        mock: bool,
    },

    /// Run a demo with the mock adapter to verify NEXMA works
    Demo,
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Serve {
            platform,
            device,
            app,
            mock,
        } => {
            tracing_subscriber::fmt().with_writer(std::io::stderr).init();

            let effective_platform = if mock {
                Some("mock".to_string())
            } else {
                platform
            };

            if let Err(e) = serve::run_serve(effective_platform, device, app).await {
                tracing::error!("Serve failed: {}", e);
                std::process::exit(1);
            }
        }

        Commands::Demo => {
            run_demo().await;
        }

        Commands::Init { name } => {
            tracing_subscriber::fmt::init();
            let project_name = name.unwrap_or_else(|| "nexma-tests".to_string());
            if let Err(e) = scaffold_project(&project_name) {
                eprintln!("Error creating project: {}", e);
                std::process::exit(1);
            }
        }

        Commands::Doctor => {
            tracing_subscriber::fmt::init();
            println!("NEXMA Environment Check");
            println!("============================");
            println!();
            check_tool("node", "Node.js");
            check_tool("npx", "npx");
            check_tool("adb", "Android Debug Bridge");
            check_tool("emulator", "Android Emulator");

            #[cfg(target_os = "macos")]
            {
                check_tool("xcrun", "Xcode CLI tools");
                check_tool("xcodebuild", "Xcode");
                check_simctl();
            }

            #[cfg(not(target_os = "macos"))]
            {
                println!("  [skip] Xcode (macOS only)");
                println!("  [skip] iOS simulator (macOS only)");
            }

            println!();
            println!("Run 'nexma devices' to see connected devices.");
        }

        Commands::Devices => {
            tracing_subscriber::fmt::init();
            println!("Scanning for connected devices...");
            println!();
            println!("Android:");
            list_android_devices();
            println!();

            #[cfg(target_os = "macos")]
            {
                println!("iOS Simulators:");
                list_ios_simulators();
            }

            #[cfg(not(target_os = "macos"))]
            {
                println!("iOS: not available (requires macOS)");
            }
        }

        Commands::Test {
            path,
            grep,
            platform,
            workers,
        } => {
            tracing_subscriber::fmt::init();
            let target = path.unwrap_or_else(|| ".".to_string());
            println!("Running tests from: {}", target);
            if let Some(ref g) = grep {
                println!("  Filter: {}", g);
            }
            if let Some(ref p) = platform {
                println!("  Platform: {}", p);
            }
            println!("  Workers: {}", workers);

            let mut cmd = std::process::Command::new("npx");
            cmd.arg("vitest").arg("run").arg(&target);
            if let Some(ref g) = grep {
                cmd.arg("--testNamePattern").arg(g);
            }
            let status = cmd.status();
            match status {
                Ok(s) if s.success() => println!("\nAll tests passed."),
                Ok(s) => {
                    eprintln!("\nTests failed with exit code: {}", s.code().unwrap_or(1));
                    std::process::exit(1);
                }
                Err(e) => {
                    eprintln!("Failed to run vitest: {}", e);
                    eprintln!("Make sure vitest is installed: npm install -D vitest");
                    std::process::exit(1);
                }
            }
        }

        Commands::Inspect { platform, device } => {
            tracing_subscriber::fmt::init();
            let plat = platform.unwrap_or_else(|| "android".to_string());
            println!("Launching inspector for {}...", plat);
            if let Some(d) = device {
                println!("  Device: {}", d);
            }
            println!("TODO: launch interactive inspector");
        }
    }
}

fn check_tool(cmd: &str, label: &str) {
    let check_cmd = if cfg!(target_os = "windows") {
        "where"
    } else {
        "which"
    };
    let status = std::process::Command::new(check_cmd)
        .arg(cmd)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();

    match status {
        Ok(s) if s.success() => println!("  [ok]   {} ({})", label, cmd),
        _ => println!("  [miss] {} ({}) — not found in PATH", label, cmd),
    }
}

#[cfg(target_os = "macos")]
fn check_simctl() {
    let output = std::process::Command::new("xcrun")
        .args(["simctl", "list", "devices", "booted", "-j"])
        .output();

    match output {
        Ok(o) if o.status.success() => {
            println!("  [ok]   simctl (iOS simulator control)");
        }
        _ => {
            println!("  [miss] simctl — Xcode CLI tools may not be installed");
        }
    }
}

fn list_android_devices() {
    let output = std::process::Command::new("adb").arg("devices").output();

    match output {
        Ok(o) if o.status.success() => {
            let text = String::from_utf8_lossy(&o.stdout);
            let mut found = false;
            for line in text.lines().skip(1) {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 2 {
                    println!("  {} ({})", parts[0], parts[1]);
                    found = true;
                }
            }
            if !found {
                println!("  No devices connected");
            }
        }
        Ok(_) => println!("  adb returned an error"),
        Err(_) => println!("  adb not found — install Android SDK platform-tools"),
    }
}

#[cfg(target_os = "macos")]
fn list_ios_simulators() {
    let output = std::process::Command::new("xcrun")
        .args(["simctl", "list", "devices", "available", "-j"])
        .output();

    match output {
        Ok(o) if o.status.success() => {
            let text = String::from_utf8_lossy(&o.stdout);
            if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(&text) {
                if let Some(devices) = parsed.get("devices").and_then(|d| d.as_object()) {
                    let mut found = false;
                    for (runtime, devs) in devices {
                        if let Some(arr) = devs.as_array() {
                            for dev in arr {
                                let name = dev
                                    .get("name")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("unknown");
                                let udid = dev
                                    .get("udid")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("unknown");
                                let state = dev
                                    .get("state")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("unknown");

                                let rt_short = runtime.rsplit('.').next().unwrap_or(runtime);
                                println!("  {} ({}) [{}] — {}", name, rt_short, state, udid);
                                found = true;
                            }
                        }
                    }
                    if !found {
                        println!("  No simulators available");
                    }
                }
            } else {
                println!("  Failed to parse simctl output");
            }
        }
        _ => println!("  simctl not available"),
    }
}

async fn run_demo() {
    use nexma_core::LocatorStrategy;
    use nexma_device::mock::MockAdapter;
    use nexma_engine::{Engine, EngineConfig};

    println!("\x1b[1;36m");
    println!("  ╔══════════════════════════════════════╗");
    println!("  ║        NEXMA Demo Mode               ║");
    println!("  ║  Mock device — no real phone needed   ║");
    println!("  ╚══════════════════════════════════════╝");
    println!("\x1b[0m");

    let adapter = MockAdapter::new(nexma_core::Platform::Android).with_login_screen();
    let engine = Engine::new(EngineConfig::default());
    let mut session = engine.create_session(Box::new(adapter));

    // Connect
    print!("  [1/8] Connecting to mock device...");
    match session.connect().await {
        Ok(info) => {
            println!(" \x1b[32m✓\x1b[0m");
            println!("        Device: {} ({})", info.name, info.id);
            println!(
                "        Platform: {:?} {}",
                info.platform, info.os_version
            );
            println!("        Screen: {}x{}", info.screen_width, info.screen_height);
        }
        Err(e) => {
            println!(" \x1b[31m✗\x1b[0m {}", e);
            return;
        }
    }

    // Launch app
    print!("  [2/8] Launching app com.example.demo...");
    match session.launch_app("com.example.demo").await {
        Ok(()) => println!(" \x1b[32m✓\x1b[0m"),
        Err(e) => {
            println!(" \x1b[31m✗\x1b[0m {}", e);
            return;
        }
    }

    // Find welcome text
    print!("  [3/8] Finding 'Welcome' text...");
    match session
        .find_element(&LocatorStrategy::Text("Welcome".to_string()))
        .await
    {
        Ok(el) => {
            println!(" \x1b[32m✓\x1b[0m");
            println!(
                "        Found: text=\"{}\" bounds={:?}",
                el.text.as_deref().unwrap_or(""),
                el.bounds
            );
        }
        Err(e) => {
            println!(" \x1b[31m✗\x1b[0m {}", e);
            return;
        }
    }

    // Find username field by test ID
    print!("  [4/8] Locating username field (testId: username-input)...");
    let username = session
        .find_element(&LocatorStrategy::TestId("username-input".to_string()))
        .await;
    match &username {
        Ok(el) => {
            println!(" \x1b[32m✓\x1b[0m");
            println!(
                "        Found: label=\"{}\" role=\"{}\"",
                el.label.as_deref().unwrap_or(""),
                el.role.as_deref().unwrap_or("")
            );
        }
        Err(e) => {
            println!(" \x1b[31m✗\x1b[0m {}", e);
            return;
        }
    }

    // Fill username
    print!("  [5/8] Typing 'testuser' into username...");
    match session
        .fill(&LocatorStrategy::TestId("username-input".to_string()), "testuser")
        .await
    {
        Ok(()) => println!(" \x1b[32m✓\x1b[0m"),
        Err(e) => {
            println!(" \x1b[31m✗\x1b[0m {}", e);
            return;
        }
    }

    // Fill password
    print!("  [6/8] Typing '••••••••' into password...");
    match session
        .fill(
            &LocatorStrategy::TestId("password-input".to_string()),
            "secret123",
        )
        .await
    {
        Ok(()) => println!(" \x1b[32m✓\x1b[0m"),
        Err(e) => {
            println!(" \x1b[31m✗\x1b[0m {}", e);
            return;
        }
    }

    // Tap login button
    print!("  [7/8] Tapping 'Sign In' button...");
    match session
        .tap(&LocatorStrategy::TestId("login-btn".to_string()))
        .await
    {
        Ok(()) => println!(" \x1b[32m✓\x1b[0m"),
        Err(e) => {
            println!(" \x1b[31m✗\x1b[0m {}", e);
            return;
        }
    }

    // Take screenshot
    print!("  [8/8] Taking screenshot...");
    match session.screenshot().await {
        Ok(data) => {
            println!(" \x1b[32m✓\x1b[0m ({} bytes)", data.len());
        }
        Err(e) => {
            println!(" \x1b[31m✗\x1b[0m {}", e);
            return;
        }
    }

    // Get hierarchy
    println!();
    println!("  \x1b[1mUI Hierarchy:\x1b[0m");
    match session.get_hierarchy().await {
        Ok(snapshot) => {
            print_element(&snapshot.root, 2);
        }
        Err(e) => println!("    Error: {}", e),
    }

    // Disconnect
    let _ = session.disconnect().await;

    println!();
    println!("  \x1b[1;32m✓ Demo complete!\x1b[0m All 8 steps passed.");
    println!();
    println!("  This demo used a mock adapter. With a real device:");
    println!("    nexma serve --platform android   (needs ADB + emulator)");
    println!("    nexma serve --platform ios        (needs Xcode + macOS)");
    println!();
}

fn print_element(el: &nexma_core::UiElement, indent: usize) {
    let pad = " ".repeat(indent);
    let role = el.role.as_deref().unwrap_or("?");
    let name = el
        .text
        .as_deref()
        .or(el.label.as_deref())
        .unwrap_or("");
    let test_id = el
        .test_id
        .as_ref()
        .map(|t| format!(" [testId={}]", t))
        .unwrap_or_default();
    let bounds = el
        .bounds
        .map(|b| format!(" ({}x{} @ {},{})", b.width, b.height, b.x, b.y))
        .unwrap_or_default();

    if !name.is_empty() {
        println!(
            "{}├─ \x1b[33m{}\x1b[0m \"{}\"{}{}",
            pad, role, name, test_id, bounds
        );
    } else {
        println!("{}├─ \x1b[33m{}\x1b[0m{}{}", pad, role, test_id, bounds);
    }

    for child in &el.children {
        print_element(child, indent + 3);
    }
}

fn scaffold_project(name: &str) -> std::io::Result<()> {
    let root = Path::new(name);
    std::fs::create_dir_all(root.join("tests"))?;

    // package.json
    let package_json = serde_json::json!({
        "name": name,
        "version": "1.0.0",
        "private": true,
        "type": "module",
        "scripts": {
            "test": "vitest run",
            "test:watch": "vitest",
            "test:android": "vitest run --reporter verbose",
            "test:ios": "vitest run --reporter verbose"
        },
        "devDependencies": {
            "@nexma/test": "^0.1.0",
            "vitest": "^3.0.0",
            "typescript": "^5.7.0"
        }
    });
    std::fs::write(
        root.join("package.json"),
        serde_json::to_string_pretty(&package_json).unwrap(),
    )?;

    // tsconfig.json
    std::fs::write(
        root.join("tsconfig.json"),
        r#"{
  "compilerOptions": {
    "target": "ES2022",
    "module": "NodeNext",
    "moduleResolution": "NodeNext",
    "strict": true,
    "esModuleInterop": true,
    "skipLibCheck": true,
    "outDir": "dist"
  },
  "include": ["tests/**/*.ts"]
}
"#,
    )?;

    // nexma.config.ts
    std::fs::write(
        root.join("nexma.config.ts"),
        r#"import { defineConfig } from "@nexma/test";

export default defineConfig({
  project: "My App Tests",
  platforms: ["android"],
  timeout: 10000,
  expect: {
    timeout: 5000,
  },
  execution: {
    workers: 1,
    retries: 0,
    screenshot: "on-failure",
  },
  devices: {
    android: {
      appId: "com.example.myapp",
    },
    // ios: {
    //   bundleId: "com.example.myapp",
    // },
  },
});
"#,
    )?;

    // tests/example.test.ts
    std::fs::write(
        root.join("tests/example.test.ts"),
        r#"import { test, expect } from "@nexma/test";

test("app launches successfully", async ({ device }) => {
  await device.launch();

  await expect(
    device.getByText("Welcome")
  ).toBeVisible();
});

test("login flow", async ({ device }) => {
  await device.launch();

  const login = device.screen("Login");

  await login.get("username").fill("testuser");
  await login.get("password").fill("password123");
  await login.get("submit").tap();

  await expect(
    device.getByText("Dashboard")
  ).toBeVisible();
});
"#,
    )?;

    println!("Created NEXMA project: {}/", name);
    println!();
    println!("  {}/package.json", name);
    println!("  {}/tsconfig.json", name);
    println!("  {}/nexma.config.ts", name);
    println!("  {}/tests/example.test.ts", name);
    println!();
    println!("Next steps:");
    println!("  cd {}", name);
    println!("  npm install");
    println!("  nexma doctor");
    println!("  nexma test");

    Ok(())
}
