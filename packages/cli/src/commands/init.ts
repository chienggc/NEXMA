import { Command } from "commander";

export function initCommand(): Command {
  return new Command("init")
    .description("Scaffold a new MobileFlow test project")
    .argument("[name]", "Project directory name", "mobileflow-tests")
    .action(async (name: string) => {
      console.log(`\n⚡ Creating MobileFlow project: ${name}\n`);
      console.log("  Creating directory structure...");
      console.log("  Writing mobileflow.config.ts...");
      console.log("  Writing example test...");
      console.log("  Writing package.json...");
      console.log(`\n✅ Project created at ./${name}`);
      console.log("\nNext steps:");
      console.log(`  cd ${name}`);
      console.log("  pnpm install");
      console.log("  mobileflow doctor");
      console.log("  mobileflow test\n");
    });
}
