import { Command } from "commander";

export function devicesCommand(): Command {
  return new Command("devices")
    .description("List connected and available devices")
    .option("--android", "Show Android devices only")
    .option("--ios", "Show iOS devices only")
    .action(async (options: { android?: boolean; ios?: boolean }) => {
      console.log("\n📱 Available Devices\n");

      if (!options.ios) {
        console.log("  Android:");
        console.log("    (device discovery not yet implemented)");
        console.log("");
      }

      if (!options.android) {
        console.log("  iOS:");
        console.log("    (device discovery not yet implemented)");
        console.log("");
      }
    });
}
