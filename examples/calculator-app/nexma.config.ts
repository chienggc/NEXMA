import { defineConfig, Platform } from "@nexma/core";

export default defineConfig({
  project: "Calculator App Tests",
  platforms: [Platform.Android],
  timeout: 15_000,
  expect: {
    timeout: 5_000,
  },
  execution: {
    workers: 1,
    retries: 1,
    screenshot: "on-failure",
  },
  devices: {
    android: {
      appId: "com.example.calculator",
      device: "emulator-5554",
    },
    // Uncomment to run on iOS simulator:
    // ios: {
    //   bundleId: "com.example.calculator",
    //   device: "iPhone 16",
    // },
  },
});
