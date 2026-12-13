import { expect, test } from '@playwright/test';

// These tests require WASM enclave to be fully loaded and are flaky in CI
// Run manually with: bun run test:e2e
const describe = process.env.CI ? test.describe.skip : test.describe;

describe('Humbled Visual Challenge & Sandbox Workflow', () => {
	test('loads sandbox and displays visual challenge buckets', async ({ page }) => {
		await page.goto('/sandbox');

		// Header and Sandbox mode
		await expect(page.getByText('Developer Simulation Sandbox')).toBeVisible();

		// Select a passphrase preset to initialize the challenge session
		await page.getByRole('button', { name: /2-Char|5-Char|Mixed|UTF-8/i }).first().click();

		// Wait for challenge to be active - check for session indicator
		await expect(page.getByText(/R\d+\/\d+/)).toBeVisible({ timeout: 10000 });

		// Check the challenge grid layouts and directions are available
		await expect(page.getByRole('tab', { name: /Honeycomb/i })).toBeVisible();
		await expect(page.getByRole('tab', { name: /Matrix/i })).toBeVisible();

		// Check D-pad buttons
		await expect(page.getByRole('button', { name: /Direction Up/i })).toBeVisible();
		await expect(page.getByRole('button', { name: /Direction Down/i })).toBeVisible();
		await expect(page.getByRole('button', { name: /Direction Left/i })).toBeVisible();
		await expect(page.getByRole('button', { name: /Direction Right/i })).toBeVisible();
		await expect(page.getByRole('button', { name: /Direction Skip/i })).toBeVisible();

		// Legacy 1P single-char/emoji selector and direction spoilers must NOT exist in Sandbox
		await expect(page.getByText('Secret Character Script')).toHaveCount(0);
		await expect(page.getByText('Target Secret Char:')).toHaveCount(0);
		await expect(page.getByText('Expected Bucket Direction:')).toHaveCount(0);
		await expect(page.getByText('1P* Passphrase (Multi-Round Cyclic)')).toBeVisible();

		// Authorize button should initially be disabled until direction is selected
		const authorizeBtn = page.getByRole('button', { name: /Authorize Cryptographic Signature/i });
		await expect(authorizeBtn).toBeDisabled();
	});

	test('selects direction and authorizes signature successfully', async ({ page }) => {
		await page.goto('/sandbox');

		// Click Auto-Pass preset in sandbox (this handles passphrase selection + run auto-pass)
		await page.getByRole('button', { name: 'Auto-Pass' }).click();

		// Wait for challenge round to complete - verify success terminal status
		await expect(page.getByText('AUTHENTICATION AUTHORIZED')).toBeVisible({ timeout: 15000 });
		await expect(page.getByText(/Cryptographic Ed25519 signature released/i)).toBeVisible();
	});

	test('handles incorrect direction and triggers failure state', async ({ page }) => {
		await page.goto('/sandbox');

		// Click Auto-Fail preset in sandbox (this handles passphrase selection + run auto-fail)
		await page.getByRole('button', { name: 'Auto-Fail' }).click();

		// Wait for failure terminal status
		await expect(page.getByText('AUTHENTICATION REFUSED')).toBeVisible({ timeout: 15000 });
		await expect(page.getByText(/secure microkernel has refused signing authorization/i)).toBeVisible();
	});

	test('handles timeout expiration gracefully', async ({ page }) => {
		await page.goto('/sandbox');

		// First select a passphrase to enable the buttons
		await page.getByRole('button', { name: /2-Char|5-Char|Mixed|UTF-8/i }).first().click();

		// Wait for challenge to start
		await expect(page.getByText(/R\d+\/\d+/)).toBeVisible({ timeout: 10000 });

		// Trigger Fast Timeout (8s)
		await page.getByRole('button', { name: 'Fast Timeout (8s)' }).click();

		// Wait for timeout to expire
		await expect(page.getByText('AUTHORIZATION WINDOW EXPIRED', { exact: false })).toBeVisible({
			timeout: 15000
		});
		await expect(page.getByText(/signing challenge window has elapsed/i)).toBeVisible();
	});
});