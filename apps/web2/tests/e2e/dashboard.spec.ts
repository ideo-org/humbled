import { expect, test } from '@playwright/test';

test.describe('Humbled Enterprise MPA Overview & Streamlined Onboarding Navigation', () => {
	test('renders Ubuntu-Live desktop on / with Home.app, Mission.app, GitHub.app, and strictly ?code= PIN entry', async ({
		page
	}) => {
		await page.goto('/');

		await expect(page.locator('h1')).toContainText('HUMBLED');
		await expect(page.getByText('Your laptop can ask. The chip decides.').first()).toBeVisible();

		await expect(page.getByRole('heading', { name: 'Try Humbled OS Applications' })).toBeVisible();
		await expect(page.getByText('Authorize SSH Request')).toBeVisible();
		await expect(page.getByLabel('Dabao Silicon Desktop Widget')).toBeVisible();

		const desktopGrid = page.getByLabel('Live Desktop Applications');
		await expect(desktopGrid.getByRole('link', { name: /Home\.app/i })).toBeVisible();
		await expect(desktopGrid.getByRole('link', { name: /Mission\.app/i })).toBeVisible();
		await expect(desktopGrid.getByRole('link', { name: /GitHub\.app/i })).toBeVisible();
		await expect(desktopGrid.getByRole('link', { name: /Sandbox\.app/i })).toBeVisible();
		await expect(desktopGrid.getByRole('link', { name: /Sandbox-Bao\.app/i })).toBeVisible();

		// Legacy sess_ input must NOT appear on Desktop
		await expect(page.getByPlaceholder('sess_...')).toHaveCount(0);

		// Desktop and auth pages must not expose glitch/attack controls
		await expect(page.getByText('Simulate Glitch Attack')).toHaveCount(0);
		await expect(page.getByText('Adversarial & Attack Console')).toHaveCount(0);

		// Home.app opens humbled.ideomind.org browser frame with Open in New Tab
		await desktopGrid.getByRole('link', { name: /Home\.app/i }).click();
		await expect(page).toHaveURL(/\/home$/);
		await expect(page.getByRole('link', { name: /Open in New Tab/i })).toHaveAttribute(
			'href',
			'https://humbled.ideomind.org'
		);

		// GitHub.app opens github.com/ideo-org/humbled browser frame
		await page.getByLabel('macOS Dock').getByRole('link', { name: 'GitHub.app', exact: true }).click();
		await expect(page).toHaveURL(/\/github$/);
		await expect(page.getByRole('link', { name: /Open on GitHub/i })).toHaveAttribute(
			'href',
			'https://github.com/ideo-org/humbled'
		);

		// Mission.app opens Episode I* manifesto
		await page.getByLabel('macOS Dock').getByRole('link', { name: 'Mission.app', exact: true }).click();
		await expect(page).toHaveURL(/\/mission$/);
		await expect(page.getByRole('button', { name: /Launch Star-Crawl Intro/i })).toBeVisible();
	});

	test('navigates apps via macOS Dock and Desktop switcher without a traditional navbar', async ({
		page
	}) => {
		await page.goto('/');

		// Traditional top navbar is replaced by macOS Dock & Desktop app icons
		await expect(page.getByLabel('Primary navigation')).toHaveCount(0);

		const dock = page.getByLabel('macOS Dock');

		// Onboarding app navigation via Dock
		await dock.getByRole('link', { name: 'Onboarding' }).click();
		await expect(page).toHaveURL(/\/onboarding/);
		await expect(page.getByRole('heading', { name: 'Initialize Your Dabao Key' })).toBeVisible();

		// Configuration alias redirects cleanly to /onboarding
		await page.goto('/configuration');
		await expect(page).toHaveURL(/\/onboarding/);

		// Sandbox app navigation via Dock
		await dock.getByRole('link', { name: 'Sandbox.app', exact: true }).click();
		await expect(page).toHaveURL(/\/sandbox$/);
		await expect(page.getByRole('heading', { name: 'Developer Simulation Sandbox' })).toBeVisible();
		await expect(
			page.getByRole('heading', { name: 'Dabao Glitch Sensors & Hardware Telemetry' })
		).toBeVisible();

		// Sandbox-Bao.app in Dock navigates to /sandbox-bao cleanly
		const baoDockLink = dock.getByRole('link', { name: /Sandbox-Bao\.app/i });
		await baoDockLink.click();
		await expect(page).toHaveURL(/\/sandbox-bao/);
		const isProhibited = await page.getByTestId('sandbox-bao-prohibited').isVisible().catch(() => false);
		if (isProhibited) {
			await expect(page.getByTestId('macos-forbidden-badge').first()).toBeVisible();
		} else {
			await expect(page.getByTestId('bao-sandbox-section')).toBeVisible();
		}

		// Minimizing opens the Desktop App Switcher with app icons
		await page.getByRole('button', { name: 'Minimize to Desktop' }).click();
		await expect(page.getByRole('heading', { name: 'Choose an Application' })).toBeVisible();
		await expect(page.getByLabel('Desktop Shortcuts')).toBeVisible();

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

		// Step 3: Cyclic 1P* Secret, Rounds (1-30), Timeout Warning & Single SSH Key
		await expect(page.getByText(/3\. Set Secret Passphrase/i)).toBeVisible();
		await page.getByLabel('1P* Secret Passphrase (1–64 UTF-8 Chars)').fill('ha');
		await page.getByLabel('Single Immutable SSH Key Label').fill('alice@acme.corp');

		// Test configurable 1-30 rounds + 10-60s time period warnings & future trust roadmap
		await page.getByLabel('Custom Min Rounds (1–30, Default 3)').fill('1');
		await expect(page.getByText(/Security Warning \(1 round\)/i)).toBeVisible();
		await expect(page.getByText(/Trusted Devices & WebAuthn Passkeys/i)).toBeVisible();
		await page.getByLabel('Challenge Time Period Per Round (10s – 60s)').fill('15');
		await expect(page.getByText(/Time-Period Warning \(15s\/round\)/i)).toBeVisible();
		await page.getByLabel('Custom Min Rounds (1–30, Default 3)').fill('3');
		await page.getByLabel('Challenge Time Period Per Round (10s – 60s)').fill('30');
		await page.getByRole('button', { name: /Next Step/i }).click();

		// Step 4: Crack 2 Rounds with Whole Passphrase ('h', 'a') + Mint & Seal Single Key
		await page.getByRole('button', { name: /Start 2-Round Challenge/i }).click();
		for (const ch of ['h', 'a']) {
			const pinpoint = page.locator('input[placeholder="Pinpoint character..."]');
			await pinpoint.fill(ch);
			const dirText = await page.locator('div:has-text("Direction:")').last().innerText();
			const dirName = ['Up', 'Down', 'Left', 'Right', 'Skip'].find((d) => dirText.includes(d)) || 'Up';
			await page.locator(`button[aria-label*="Direction ${dirName}"]`).click();
			await page.getByRole('button', { name: /Authorize Cryptographic Signature/i }).click();
		}
		await expect(page.getByText(/Cracked all 2\/2 rounds across your full passphrase/i)).toBeVisible();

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

	test('supports cycling appearance modes (Obsidian Dark, Light Bar header, and Daylight)', async ({
		page
	}) => {
		await page.goto('/');
		const header = page.locator('header');
		await expect(header).toHaveAttribute('data-chrome', 'dark');

		// Switch to Light Header Bar over dark body
		await page.getByRole('button', { name: /Theme mode: Obsidian/i }).click();
		await expect(header).toHaveAttribute('data-chrome', 'light');
		await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark');

		// Switch to full Daylight mode
		await page.getByRole('button', { name: /Theme mode: Light Bar/i }).click();
		await expect(header).toHaveAttribute('data-chrome', 'light');
		await expect(page.locator('html')).toHaveAttribute('data-theme', 'light');
	});
});
