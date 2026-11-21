import { expect, test } from '@playwright/test';

test.describe('Humbled System Dashboard Workflow', () => {
	test('renders dashboard overview and hardware identity details', async ({ page }) => {
		await page.goto('/');

		// Check branding and tagline
		await expect(page.locator('h1')).toContainText('HUMBLED');
		await expect(page.getByText('Your laptop can ask. The chip decides.').first()).toBeVisible();

		// Check System Status card
		await expect(page.getByText('Humbled Hardware-Enforced SSH Signer')).toBeVisible();
		await expect(page.getByText('SHA256 KEY FINGERPRINT')).toBeVisible();
		await expect(page.getByText('OPENSSH PUBLIC KEY (AUTHORIZED_KEYS)')).toBeVisible();

		// Check quick copy button
		const copyAuthBtn = page.getByRole('button', { name: /Copy authorized_keys line/i });
		await expect(copyAuthBtn).toBeVisible();
	});

	test('navigates to sandbox from dashboard CTA button', async ({ page }) => {
		await page.goto('/');

		const sandboxLink = page.getByRole('button', { name: /Launch Simulation Sandbox/i });
		await expect(sandboxLink).toBeVisible();
		await sandboxLink.click();

		await expect(page).toHaveURL(/\/sandbox/);
		await expect(page.getByText('Developer Simulation Sandbox')).toBeVisible();
	});

	test('joins active session via dashboard input form', async ({ page }) => {
		await page.goto('/');

		const sessionInput = page.getByPlaceholder('e.g. sess_abc123');
		await expect(sessionInput).toBeVisible();

		// Fill in session id
		await sessionInput.fill('sess_playwright_test');

		// Click Open Authorization Challenge
		await page.getByRole('button', { name: /Open Authorization Challenge/i }).click();

		// Should navigate to /?session=sess_playwright_test
		await expect(page).toHaveURL(/\?session=sess_playwright_test/);
		await expect(page.getByText('ACTIVE SSH SIGNING CHALLENGE')).toBeVisible();
		await expect(page.getByText('sess_playwright_test', { exact: true })).toBeVisible();
	});
});
