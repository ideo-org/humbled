import { defineConfig } from '@playwright/test';

declare const process: { env: Record<string, string | undefined> };

export default defineConfig({
	webServer: {
		command: 'bun run preview --port 4173',
		port: 4173,
		reuseExistingServer: !process.env.CI
	},
	testMatch: ['**/*.e2e.{ts,js}', 'tests/e2e/**/*.{spec,test}.{ts,js}']
});
