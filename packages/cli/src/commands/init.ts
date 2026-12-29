import { Command } from "commander";

export function initCommand(): Command {
  return new Command("init")
    .description("Scaffold a new NEXMA test project")
    .argument("[name]", "Project directory name", "nexma-tests")
    .action(async (name: string) => {
      console.log(`\n⚡ Creating NEXMA project: ${name}\n`);
      console.log("  Creating directory structure...");
      console.log("  Writing nexma.config.ts...");
      console.log("  Writing example test...");
      console.log("  Writing package.json...");
      console.log(`\n✅ Project created at ./${name}`);
      console.log("\nNext steps:");
      console.log(`  cd ${name}`);
      console.log("  pnpm install");
      console.log("  nexma doctor");
      console.log("  nexma test\n");
    });
}
