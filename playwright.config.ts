import { defineConfig } from "@playwright/test";
export default defineConfig({
  testDir: "./e2e",
  use: {
    channel: "msedge",
    baseURL: "http://127.0.0.1:14200",
    viewport: { width: 1280, height: 800 },
  },
  webServer: {
    command: "npm run dev -- --host 127.0.0.1",
    url: "http://127.0.0.1:14200",
    reuseExistingServer: true,
  },
  reporter: "list",
});
