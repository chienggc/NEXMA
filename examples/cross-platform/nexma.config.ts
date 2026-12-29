import { defineConfig } from "@nexma/test";

export default defineConfig({
  project: "NEXMA Cross-Platform Demo",

  platforms: ["android"],

  timeout: 10_000,

  expect: {
    timeout: 5_000,
  },

  execution: {
    workers: 1,
    retries: 0,
    screenshot: "on-failure",
    video: "off",
  },

  devices: {
    android: {
      appId: "com.example.app",
    },
    ios: {
      bundleId: "com.example.app",
    },
  },
});
