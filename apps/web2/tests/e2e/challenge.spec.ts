import { expect, test } from '@playwright/test';

test.describe('Humbled Visual Challenge & Sandbox Workflow', () => {
	test('loads sandbox and displays visual challenge buckets', async ({ page }) => {
		await page.goto('/sandbox');

		// Header and Sandbox mode
		await expect(page.locator('h1')).toContainText('HUMBLED');
		await expect(page.getByText('Developer Simulation Sandbox')).toBeVisible();

		// Check the 4 visual challenge buckets are rendered
		await expect(page.getByText('Red Bucket')).toBeVisible();
		await expect(page.getByText('Green Bucket')).toBeVisible();
		await expect(page.getByText('Blue Bucket')).toBeVisible();
		await expect(page.getByText('Yellow Bucket')).toBeVisible();

		// Check D-pad buttons
		await expect(page.getByRole('button', { name: /Direction Up/i })).toBeVisible();
		await expect(page.getByRole('button', { name: /Direction Down/i })).toBeVisible();
		await expect(page.getByRole('button', { name: /Direction Left/i })).toBeVisible();
		await expect(page.getByRole('button', { name: /Direction Right/i })).toBeVisible();
		await expect(page.getByRole('button', { name: /Direction Skip/i })).toBeVisible();

		// Authorize button should initially be disabled until direction is selected
		const authorizeBtn = page.getByRole('button', { name: /Authorize Signature/i });
		await expect(authorizeBtn).toBeDisabled();
	});

	test('selects direction and authorizes signature successfully', async ({ page }) => {
		await page.goto('/sandbox');

		// Click Auto-Pass preset in sandbox
		await page.getByRole('button', { name: 'Auto-Pass' }).click();

		// Verify success terminal status
		await expect(page.getByText('AUTHENTICATION AUTHORIZED')).toBeVisible();
		await expect(page.getByText(/Cryptographic signature released to terminal/i)).toBeVisible();
	});

	test('handles incorrect direction and triggers failure state', async ({ page }) => {
		await page.goto('/sandbox');

		// Click Auto-Fail preset in sandbox
		await page.getByRole('button', { name: 'Auto-Fail' }).click();

		// Verify failed terminal status
		await expect(page.getByText('AUTHENTICATION FAILED')).toBeVisible();
		await expect(page.getByText(/Microkernel refused signing authorization/i)).toBeVisible();
	});

	test('handles timeout expiration gracefully', async ({ page }) => {
		await page.goto('/sandbox');

		// Trigger Fast Timeout (8s)
		await page.getByRole('button', { name: 'Fast Timeout (8s)' }).click();

		// Wait for timeout to expire
		await expect(page.getByText('SESSION EXPIRED', { exact: false })).toBeVisible({
			timeout: 12000
		});
		await expect(page.getByText(/challenge window has elapsed/i)).toBeVisible();
	});
});
