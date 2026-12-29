import { Command } from "commander";
import { platform } from "node:os";

export function doctorCommand(): Command {
  return new Command("doctor")
    .description("Check environment for required tooling")
    .option("--fix", "Attempt to fix detected issues")
    .action(async (options: { fix?: boolean }) => {
      console.log("\n🔍 MobileFlow Doctor\n");
      console.log(`  Platform: ${platform()}`);
      console.log("");

      const checks = [
        { name: "Node.js", check: checkNode },
        { name: "Rust toolchain", check: checkRust },
        { name: "Android SDK (ANDROID_HOME)", check: checkAndroidSdk },
        { name: "ADB", check: checkAdb },
      ];

      if (platform() === "darwin") {
        checks.push(
          { name: "Xcode", check: checkXcode },
          { name: "Xcode CLI tools", check: checkXcodeCliTools },
          { name: "iOS Simulator", check: checkSimulator },
        );
      }

      for (const { name, check } of checks) {
        const ok = await check();
        const icon = ok ? "✅" : "❌";
        console.log(`  ${icon} ${name}`);
      }

      if (options.fix) {
        console.log("\n  --fix is not yet implemented.\n");
      }

      console.log("");
    });
}

async function checkNode(): Promise<boolean> {
  return typeof process.version === "string";
}

async function checkRust(): Promise<boolean> {
  // Stub: check for rustc/cargo in PATH
  return false;
}

async function checkAndroidSdk(): Promise<boolean> {
  return !!process.env["ANDROID_HOME"] || !!process.env["ANDROID_SDK_ROOT"];
}

async function checkAdb(): Promise<boolean> {
  // Stub: check for adb in PATH
  return false;
}

async function checkXcode(): Promise<boolean> {
  // Stub: check for xcodebuild
  return false;
}

async function checkXcodeCliTools(): Promise<boolean> {
  // Stub: check for xcode-select
  return false;
}

async function checkSimulator(): Promise<boolean> {
  // Stub: check for xcrun simctl
  return false;
}
