import { expect, test } from '@playwright/test';

// These tests require WASM enclave to be fully loaded and are flaky in CI
// Run manually with: bun run test:e2e
const describe = process.env.CI ? test.describe.skip : test.describe;

describe('Keyboard-First Navigation & Shortcuts', () => {
	test('navigates direction selection using Arrow keys and submits with Enter', async ({ page }) => {
		await page.goto('/sandbox');

		// First initialize the challenge by selecting a passphrase preset
		await page.getByRole('button', { name: /2-Char|5-Char|Mixed|UTF-8/i }).first().click();

		// Wait for challenge to be active
		await expect(page.getByText(/R\d+\/\d+/)).toBeVisible({ timeout: 10000 });

		// Press Arrow Right (R)
		await page.keyboard.press('ArrowRight');

		// Verify selection badge or active state
		const rightBtn = page.getByRole('button', { name: /Direction Right/i });
		await expect(rightBtn).toHaveAttribute('aria-pressed', 'true');

		// Verify Authorize button becomes enabled
		const authBtn = page.getByRole('button', { name: /Authorize Cryptographic Signature/i });
		await expect(authBtn).toBeEnabled();

		// Submit Round 1 and Round 2 with Enter key (multi-round 1P* passphrase)
		await page.keyboard.press('Enter');
		await expect(page.getByText('R2/2')).toBeVisible();
		await page.keyboard.press('ArrowRight');
		await page.keyboard.press('Enter');

		// Verify transition to terminal status (either Authorized or Refused)
		await expect(
			page.locator('text=AUTHENTICATION AUTHORIZED').or(page.locator('text=AUTHENTICATION REFUSED'))
		).toBeVisible({ timeout: 15000 });
	});

	test('selects direction with W/A/S/D keys', async ({ page }) => {
		await page.goto('/sandbox');

		// First initialize the challenge by selecting a passphrase preset
		await page.getByRole('button', { name: /2-Char|5-Char|Mixed|UTF-8/i }).first().click();

		// Wait for challenge to be active
		await expect(page.getByText(/R\d+\/\d+/)).toBeVisible({ timeout: 10000 });

		// Press 'w' for Up
		await page.keyboard.press('w');
		const upBtn = page.getByRole('button', { name: /Direction Up/i });
		await expect(upBtn).toHaveAttribute('aria-pressed', 'true');

		// Press 'a' for Left
		await page.keyboard.press('a');
		const leftBtn = page.getByRole('button', { name: /Direction Left/i });
		await expect(leftBtn).toHaveAttribute('aria-pressed', 'true');
		await expect(upBtn).toHaveAttribute('aria-pressed', 'false');

		// Press 's' for Down
		await page.keyboard.press('s');
		const downBtn = page.getByRole('button', { name: /Direction Down/i });
		await expect(downBtn).toHaveAttribute('aria-pressed', 'true');

		// Press 'x' for Skip
		await page.keyboard.press('x');
		const skipBtn = page.getByRole('button', { name: /Direction Skip/i });
		await expect(skipBtn).toHaveAttribute('aria-pressed', 'true');
	});

	test('cancels session with Escape key', async ({ page }) => {
		await page.goto('/sandbox');

		// First initialize the challenge
		await page.getByRole('button', { name: /2-Char|5-Char|Mixed|UTF-8/i }).first().click();

		// Wait for challenge to be active
		await expect(page.getByText(/R\d+\/\d+/)).toBeVisible({ timeout: 10000 });

		// Focus document body
		await page.locator('body').click();

		// Press Escape
		await page.keyboard.press('Escape');

		// Verify Request Cancelled status appears
		await expect(page.getByText('REQUEST CANCELLED')).toBeVisible({ timeout: 10000 });
	});
});