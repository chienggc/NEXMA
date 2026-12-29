import { Command } from "commander";

export function inspectCommand(): Command {
  return new Command("inspect")
    .description("Launch the interactive element inspector")
    .option("--platform <platform>", "Target platform (android|ios)")
    .option("--device <device>", "Target device ID")
    .action(
      async (options: { platform?: string; device?: string }) => {
        console.log("\n🔎 MobileFlow Inspector\n");
        console.log(`  Platform: ${options.platform ?? "auto"}`);
        console.log(`  Device: ${options.device ?? "auto"}`);
        console.log("\n  (inspector not yet implemented)\n");
      },
    );
}
