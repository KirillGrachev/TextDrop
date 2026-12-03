import { defineConfig, devices } from '@playwright/test';

/**
 * Playwright runs against the browser demo backend, so the suite needs neither
 * Rust nor a network seed. It exercises the real screens, routing and IPC
 * contract; the native window is covered by the Rust tests and manual checks
 * in docs/TESTING.md.
 */
export default defineConfig({
  testDir: './e2e',
  fullyParallel: true,
  // Two workers is enough for a suite this size and keeps the peak memory of
  // the browser plus the dev server inside a small CI container.
  workers: process.env.CI ? 2 : undefined,
  forbidOnly: !!process.env.CI,
  retries: process.env.CI ? 1 : 0,
  reporter: process.env.CI ? [['list'], ['html', { open: 'never' }]] : [['list']],
  use: {
    baseURL: 'http://127.0.0.1:1420',
    trace: 'on-first-retry',
    screenshot: 'only-on-failure',
    launchOptions: {
      // /dev/shm is 64 MB in most containers, which crashes Chromium mid-run.
      args: ['--disable-dev-shm-usage'],
    },
  },
  projects: [{ name: 'chromium', use: { ...devices['Desktop Chrome'] } }],
  webServer: {
    command: 'npm run dev',
    url: 'http://127.0.0.1:1420',
    reuseExistingServer: !process.env.CI,
    timeout: 120_000,
  },
});
