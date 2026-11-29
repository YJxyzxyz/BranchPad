import { defineConfig } from "@playwright/test";

export default defineConfig({
  testDir: "./tests/e2e",
  fullyParallel: false,
  workers: 1,
  reporter: "list",
  use: {
    baseURL: "http://127.0.0.1:1420",
    browserName: "firefox",
    headless: true,
  },
  webServer: {
    command: "npm run dev:web",
    url: "http://127.0.0.1:1420",
    reuseExistingServer: false,
  },
});
