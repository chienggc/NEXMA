#!/usr/bin/env node

import { Command } from "commander";
import { initCommand } from "./commands/init.js";
import { doctorCommand } from "./commands/doctor.js";
import { devicesCommand } from "./commands/devices.js";
import { testCommand } from "./commands/test.js";
import { inspectCommand } from "./commands/inspect.js";

const program = new Command();

program
  .name("mobileflow")
  .description("MobileFlow — next-generation mobile automation framework")
  .version("0.1.0");

program.addCommand(initCommand());
program.addCommand(doctorCommand());
program.addCommand(devicesCommand());
program.addCommand(testCommand());
program.addCommand(inspectCommand());

program.parse();
