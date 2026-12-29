use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "mobileflow",
    version,
    about = "MobileFlow — cross-platform mobile automation framework"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Create a new MobileFlow test project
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
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let cli = Cli::parse();

    match cli.command {
        Commands::Init { name } => {
            let project_name = name.unwrap_or_else(|| "mobileflow-tests".to_string());
            println!("Creating new MobileFlow project: {}", project_name);
            println!("TODO: scaffold project files");
        }

        Commands::Doctor => {
            println!("MobileFlow Environment Check");
            println!("============================");
            println!();
            check_tool("rustc", "Rust compiler");
            check_tool("node", "Node.js");
            check_tool("adb", "Android Debug Bridge");
            check_tool("emulator", "Android Emulator");

            #[cfg(target_os = "macos")]
            {
                check_tool("xcrun", "Xcode CLI tools");
                check_tool("xcodebuild", "Xcode");
            }

            #[cfg(not(target_os = "macos"))]
            {
                println!("  [skip] Xcode (macOS only)");
                println!("  [skip] iOS simulator (macOS only)");
            }
        }

        Commands::Devices => {
            println!("Scanning for connected devices...");
            println!();
            println!("Android:");
            println!("  TODO: query ADB for devices");
            println!();

            #[cfg(target_os = "macos")]
            {
                println!("iOS:");
                println!("  TODO: query simctl for simulators");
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
            let target = path.unwrap_or_else(|| ".".to_string());
            println!("Running tests from: {}", target);
            if let Some(g) = grep {
                println!("  Filter: {}", g);
            }
            if let Some(p) = platform {
                println!("  Platform: {}", p);
            }
            println!("  Workers: {}", workers);
            println!("TODO: execute test runner");
        }

        Commands::Inspect { platform, device } => {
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
    let status = std::process::Command::new("which")
        .arg(cmd)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();

    match status {
        Ok(s) if s.success() => println!("  [ok]   {} ({})", label, cmd),
        _ => println!("  [miss] {} ({}) — not found in PATH", label, cmd),
    }
}
