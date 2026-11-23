import { expect, test } from '@playwright/test';

test.describe('Humbled System Dashboard Workflow', () => {
	test('renders dashboard overview and hardware identity details', async ({ page }) => {
		await page.goto('/');

		// Check branding and tagline
		await expect(page.locator('h1')).toContainText('HUMBLED');
		await expect(page.getByText('Your laptop can ask. The chip decides.').first()).toBeVisible();

		// Check System Status card
		await expect(page.getByText('Humbled Hardware-Enforced SSH Signer')).toBeVisible();
		await expect(page.getByText('Hardware Enclave Status')).toBeVisible();
		await expect(page.getByText('Inspect Live Session')).toBeVisible();
		await expect(page.getByText('Developer Simulation')).toBeVisible();
	});

	test('navigates to sandbox from dashboard CTA button', async ({ page }) => {
		await page.goto('/');

		const sandboxLink = page.getByRole('button', { name: /Launch Developer Sandbox/i });
		await expect(sandboxLink).toBeVisible();
		await sandboxLink.click();

		await expect(page).toHaveURL(/\/sandbox/);
		await expect(page.getByText('Developer Simulation Sandbox')).toBeVisible();
	});

	test('joins active session via dashboard input form', async ({ page }) => {
		await page.goto('/');

		const sessionInput = page.getByPlaceholder('sess_...');
		await expect(sessionInput).toBeVisible();

		// Fill in session id
		await sessionInput.fill('sess_playwright_test');

		// Click Open button
		await page.getByRole('button', { name: 'Open →' }).click();

		// Should navigate to /?session=sess_playwright_test
		await expect(page).toHaveURL(/\?session=sess_playwright_test/);
		await expect(page.getByText('ACTIVE SSH SIGNING CHALLENGE')).toBeVisible();
		await expect(page.getByText('sess_playwright_test', { exact: true })).toBeVisible();
	});
});
