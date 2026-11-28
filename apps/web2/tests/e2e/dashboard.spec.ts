import { expect, test } from '@playwright/test';

test.describe('Humbled Enterprise MPA Overview & Navigation', () => {
	test('renders clean enterprise overview without glitch sensors or attack consoles', async ({
		page
	}) => {
		await page.goto('/');

		await expect(page.locator('h1')).toContainText('HUMBLED');
		await expect(page.getByText('Your laptop can ask. The chip decides.').first()).toBeVisible();

		await expect(page.getByText('Humbled Hardware-Enforced SSH Signer')).toBeVisible();
		await expect(page.getByText('Authorize SSH Request')).toBeVisible();
		await expect(page.getByText('Hardware Enclave Status')).toBeVisible();

		// Enterprise landing and auth pages must not expose glitch/attack controls
		await expect(page.getByText('Simulate Glitch Attack')).toHaveCount(0);
		await expect(page.getByText('Adversarial & Attack Console')).toHaveCount(0);
	});

	test('navigates between Overview, Settings, Configuration redirect, and Sandbox', async ({
		page
	}) => {
		await page.goto('/');

		// Settings navigation
		await page.getByRole('link', { name: 'Settings' }).first().click();
		await expect(page).toHaveURL(/\/settings/);
		await expect(page.getByRole('heading', { name: 'Hardware Coordinator Endpoint' })).toBeVisible();
		await expect(page.getByRole('heading', { name: /SSH Key Manager/i })).toBeVisible();
		await expect(page.getByRole('heading', { name: 'Workstation Setup & Health Audit' })).toBeVisible();

		// Configuration alias redirects cleanly to /settings
		await page.goto('/configuration');
		await expect(page).toHaveURL(/\/settings/);

		// Sandbox navigation (contains glitch telemetry and attack console)
		await page.getByRole('link', { name: 'Sandbox' }).first().click();
		await expect(page).toHaveURL(/\/sandbox/);
		await expect(page.getByRole('heading', { name: 'Developer Simulation Sandbox' })).toBeVisible();
		await expect(
			page.getByRole('heading', { name: 'Dabao Glitch Sensors & Hardware Telemetry' })
		).toBeVisible();

		// Playground alias renders sandbox workbench
		await page.goto('/playground');
		await expect(page.getByRole('heading', { name: 'Developer Simulation Sandbox' })).toBeVisible();
	});

	test('supports /usb direct host mode and /esp32 lockout when USB-only policy is enabled', async ({
		page
	}) => {
		await page.goto('/usb');
		await expect(page.getByRole('heading', { name: 'Direct USB Serial Mode' })).toBeVisible();
		await expect(page.getByText('/dev/cu.usbmodem*')).toBeVisible();

		// Switching to USB Direct Only locks out /esp32 bridge
		await page.getByRole('button', { name: /USB Direct Only/i }).click();
		await page.goto('/esp32');
		await expect(
			page.getByRole('heading', { name: 'ESP32 Bridge Disabled Under USB-Only Security Policy' })
		).toBeVisible();

		// Re-enabling Hybrid restores /esp32 access
		await page.getByRole('button', { name: /Re-enable Hybrid/i }).click();
		await expect(
			page.getByRole('heading', { name: 'Connect to ESP32 Bridge or Simulator' })
		).toBeVisible();
	});

	test('launches /oauth/device from 6-digit PIN form on overview', async ({ page }) => {
		await page.goto('/');

		const pinInput = page.getByLabel('Enter 6-digit device authorization code');
		await expect(pinInput).toBeVisible();
		await pinInput.fill('482910');

		await page.getByRole('button', { name: /Authorize PIN/i }).click();
		await expect(page).toHaveURL(/\/oauth\/device\?code=482910/);
	});

	test('opens legacy session id on /oauth/device', async ({ page }) => {
		await page.goto('/');

		const sessionInput = page.getByPlaceholder('sess_...');
		await expect(sessionInput).toBeVisible();
		await sessionInput.fill('sess_playwright_test');
		await page.getByRole('button', { name: 'Open →' }).click();

		await expect(page).toHaveURL(/\/oauth\/device\?session=sess_playwright_test/);
	});
});
