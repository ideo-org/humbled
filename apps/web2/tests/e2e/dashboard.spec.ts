import { expect, test } from '@playwright/test';

test.describe('Humbled Enterprise MPA Overview & Streamlined Onboarding Navigation', () => {
	test('renders clean overview with public key readout, humbled.ideomind.org link, and strictly ?code= PIN entry', async ({
		page
	}) => {
		await page.goto('/');

		await expect(page.locator('h1')).toContainText('HUMBLED');
		await expect(page.getByText('Your laptop can ask. The chip decides.').first()).toBeVisible();

		await expect(page.getByText('Humbled Hardware-Enforced SSH Signer')).toBeVisible();
		await expect(page.getByText('Authorize SSH Request')).toBeVisible();
		await expect(page.getByText('Hardware Enclave Status')).toBeVisible();
		await expect(page.getByRole('link', { name: /humbled\.ideomind\.org/i }).first()).toBeVisible();

		// Legacy sess_ input must NOT appear on Overview
		await expect(page.getByPlaceholder('sess_...')).toHaveCount(0);

		// Enterprise landing and auth pages must not expose glitch/attack controls
		await expect(page.getByText('Simulate Glitch Attack')).toHaveCount(0);
		await expect(page.getByText('Adversarial & Attack Console')).toHaveCount(0);
	});

	test('navigates between Overview, Onboarding, /configuration redirect, Sandbox, and Playground', async ({
		page
	}) => {
		await page.goto('/');

		// Settings / USB / ESP32 routes are intentionally unmounted from primary navbar
		const primaryNav = page.getByLabel('Primary navigation');
		await expect(primaryNav.getByRole('link', { name: 'Settings' })).toHaveCount(0);

		// Onboarding navigation
		await primaryNav.getByRole('link', { name: 'Onboarding' }).click();
		await expect(page).toHaveURL(/\/onboarding/);
		await expect(page.getByRole('heading', { name: 'Initialize Your Dabao Key' })).toBeVisible();

		// Configuration alias redirects cleanly to /onboarding
		await page.goto('/configuration');
		await expect(page).toHaveURL(/\/onboarding/);

		// Sandbox navigation (officially linked from / and navbar)
		await primaryNav.getByRole('link', { name: 'Sandbox' }).click();
		await expect(page).toHaveURL(/\/sandbox/);
		await expect(page.getByRole('heading', { name: 'Developer Simulation Sandbox' })).toBeVisible();
		await expect(
			page.getByRole('heading', { name: 'Dabao Glitch Sensors & Hardware Telemetry' })
		).toBeVisible();

		// Playground alias renders sandbox workbench
		await page.goto('/playground');
		await expect(page.getByRole('heading', { name: 'Developer Simulation Sandbox' })).toBeVisible();
	});

	test('completes interactive one-time /onboarding with parallel random palettes, legend refresh, and seal lock', async ({
		page
	}) => {
		await page.goto('/onboarding');

		// Step 1: Accessible Colors, Parallel Random Shuffles & Colorblind Audit
		await expect(page.getByText(/CVD Audit:/i)).toBeVisible();
		await page.getByRole('button', { name: /Shuffle 4 Random Options/i }).click();
		await page.getByRole('button', { name: /Next Step/i }).click();

		// Step 2: Dynamic Per-Round TRNG Legend + Random Refresh
		await expect(page.getByText(/2\. Dynamic Per-Round TRNG Legend/i)).toBeVisible();
		await page.getByRole('button', { name: /Random Refresh Legend/i }).click();
		await page.getByRole('button', { name: /Next Step/i }).click();

		// Step 3: Cyclic 1P* Secret & Single SSH Key
		await expect(page.getByText(/3\. Set Secret Passphrase/i)).toBeVisible();
		await page.getByLabel('1P* Secret Passphrase (1–64 UTF-8 Chars)').fill('ha');
		await page.getByLabel('Single Immutable SSH Key Label').fill('alice@acme.corp');
		await page.getByRole('button', { name: /Next Step/i }).click();

		// Step 4: Optional Quiz + Mint & Seal Single Key
		await page.getByRole('button', { name: /Mint SSH Key & Seal Device/i }).click();
		await expect(page.getByRole('heading', { name: 'Hardware Enclave Ready for SSH' })).toBeVisible();
		await expect(page.getByText('One-Time Provisioning Sealed')).toBeVisible();

		// Revisiting /onboarding stays sealed
		await page.reload();
		await expect(page.getByRole('heading', { name: 'Hardware Enclave Ready for SSH' })).toBeVisible();
	});

	test('soft-disables SSHKeyManager on unmounted /settings route with rationale', async ({ page }) => {
		await page.goto('/settings');
		await expect(page.getByRole('heading', { name: 'Multi-Key Management Disabled' })).toBeVisible();
		await expect(page.getByRole('heading', { name: /SSH Key Manager/i })).toHaveCount(0);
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
});
