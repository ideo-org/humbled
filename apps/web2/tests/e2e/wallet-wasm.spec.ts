import { expect, test } from '@playwright/test';

test.describe('dApp Device Wallet Modal & Live Rust WASM Enclave E2E', () => {
	test('connects Rust WASM enclave via global Connect Device pill, runs live WASM challenge & tamper telemetry, and disconnects cleanly', async ({
		page
	}) => {
		await page.goto('/');

		const walletPill = page.getByTestId('connect-wallet-pill');
		await expect(walletPill).toBeVisible();

		// 1. Open dApp Connect Device modal (works whether a local agent is running or not)
		await walletPill.click();
		const dialog = page.getByRole('dialog', { name: /Humbled Device Connection/i });
		await expect(dialog).toBeVisible();

		const switchBtn = dialog.getByRole('button', { name: /^Switch$/i });
		if (await switchBtn.isVisible().catch(() => false)) {
			await switchBtn.click();
		}

		// Connect in-browser Rust WASM enclave
		const wasmOption = dialog.getByRole('button', { name: /Browser Enclave Emulator \(WASM\)/i });
		await expect(wasmOption).toBeVisible();
		await wasmOption.click();
		await expect(dialog).toBeHidden({ timeout: 10000 });

		// Header pill reflects how we are connected + short fingerprint
		await expect(walletPill).toContainText(/WASM SIM/i);

		// 2. Navigate to /sandbox and start an authentic Rust WASM session
		await page.goto('/sandbox');
		const wasmBtn = page.getByTestId('run-wasm-session-btn');
		await expect(wasmBtn).toBeVisible();
		await wasmBtn.click();

		await expect(page.getByText(/SIMULATED \/ SANDBOX ONLY · RUST WASM/i)).toBeVisible({
			timeout: 10000
		});
		await expect(page.getByText(/1P\* Round Legend/i)).toBeVisible();

		// BaoSandbox hardware lab must stay hidden in WASM-only mode & Sandbox-Bao.app reports unsupported device
		await expect(page.getByTestId('bao-sandbox-section')).toHaveCount(0);
		await expect(page.getByTestId('bao-sandbox-locked')).toBeVisible();
		await expect(page.getByTestId('bao-sandbox-locked')).toContainText(/Unsupported device connected/i);

		// Verify Dabao Silicon Telemetry tab receives real Rust WASM telemetry
		await expect(page.getByText(/SECURE \(VOLTAGE: NOMINAL/i)).toBeVisible({
			timeout: 5000
		});

		// Verify Attack Console executes live against Rust WASM (replay + tamper + reprovision)
		await page.getByRole('tab', { name: /Attack Console/i }).click();
		await page.getByRole('button', { name: /Launch Replay Test/i }).click();
		await expect(page.getByText(/DEFENSE SUCCESS/i).first()).toBeVisible();
		await page.getByRole('button', { name: /Trigger Silicon Tamper/i }).click();
		await expect(page.getByText(/Active shield tripped/i)).toBeVisible();
		await page.getByRole('button', { name: /Reprovision Enclave to Factory State/i }).click();
		await expect(page.getByText(/RECOVERY SUCCESS/i)).toBeVisible();

		// Sandbox-Bao.app explicitly shows macOS prohibited dialog for unsupported WASM simulator
		await page.goto('/sandbox-bao');
		await expect(page.getByTestId('sandbox-bao-prohibited')).toContainText(/Unsupported Device Connected/i);
		await expect(page.getByTestId('sandbox-bao-prohibited').getByTestId('macos-forbidden-badge')).toBeVisible();

		// 3. Navigate to /oauth/device and claim a real single-use WASM PIN
		await page.goto('/oauth/device');
		await page.getByRole('button', { name: /Issue Rust WASM Demo Code/i }).click();
		await expect(page.getByText(/WASM PIN:/i)).toBeVisible();
		await page.getByRole('button', { name: /Connect & Authorize/i }).click();
		await expect(page.getByText(/Hardware Verification Required/i)).toBeVisible({ timeout: 5000 });

		// 4. Inspect Connected Device modal and Disconnect
		await walletPill.click();
		const connectedDialog = page.getByRole('dialog', { name: /Humbled Device Connection/i });
		await expect(connectedDialog).toContainText(/Connected Humbled Device/i);
		await expect(connectedDialog).toContainText(/OWC Counter/i);

		await connectedDialog.getByRole('button', { name: /^Disconnect$/i }).click();
		await expect(connectedDialog).toBeHidden();
		await expect(walletPill).toContainText(/Connect Device/i);

		// When disconnected, Sandbox-Bao.app shows macOS forbidden sign & Connect Hardware prompt
		await page.goto('/sandbox-bao');
		await expect(page.getByTestId('sandbox-bao-prohibited')).toContainText(/Connect Hardware Device/i);
		await expect(
			page.getByTestId('sandbox-bao-prohibited').getByTestId('macos-forbidden-badge')
		).toBeVisible();

		// Bluetooth Setup Assistant opens from Connect Device modal and persists dismissal in localStorage
		await page.getByTestId('connect-wallet-pill').click();
		await page.getByRole('button', { name: /Open Bluetooth Setup Assistant/i }).click();
		const assistant = page.getByTestId('bluetooth-assistant');
		await expect(assistant).toBeVisible();
		await assistant.getByRole('button', { name: /Dismiss & Remember/i }).click();
		await expect(assistant).toBeHidden();
		const persistedDismiss = await page.evaluate(() =>
			window.localStorage.getItem('humbled_bt_assistant_dismissed')
		);
		expect(persistedDismiss).toBe('1');
	});

	test('/sign defaults to physical ESP32 BLE mode in production and honors ?sim= only when explicit', async ({
		page
	}) => {
		await page.goto('/sign#req=req-prod-check&tok=tok-prod-123&port=9999');
		await expect(page.getByTestId('mode-badge')).toHaveText(/physical/i);
		await expect(page.getByTestId('connect-device-btn')).toContainText(/Connect Humbled BLE Bridge/i);

		// Hash must always be wiped immediately
		const hash = await page.evaluate(() => window.location.hash);
		expect(hash).toBe('');

		// Focused distraction-free prompt shell must omit primary navbar & footer on /sign and /oauth/device
		await expect(page.locator('header')).toHaveAttribute('data-layout-mode', 'prompt');
		await expect(page.getByLabel('Primary navigation')).toHaveCount(0);

		await page.goto('/oauth/device?code=123456');
		await expect(page.locator('header')).toHaveAttribute('data-layout-mode', 'prompt');
		await expect(page.getByLabel('Primary navigation')).toHaveCount(0);
	});

	test('BaoSandbox appears on /sandbox only when a physical/local device is connected', async ({
		page
	}) => {
		await page.route('**/api/info', (route) =>
			route.fulfill({
				status: 200,
				contentType: 'application/json',
				body: JSON.stringify({
					ok: true,
					version: { name: 'humbled-signer', version: '1.1.0', implementation: 'usb-dabao' },
					public_key: {
						algorithm: 'ssh-ed25519',
						fingerprint: 'SHA256:MockBaochipUsbKey123456',
						authorized_keys_line: 'ssh-ed25519 AAAAC3Nza mock@dabao'
					},
					transport: { hardware_serial_attached: true }
				})
			})
		);
		await page.route('**/api/telemetry', (route) =>
			route.fulfill({
				status: 200,
				contentType: 'application/json',
				body: JSON.stringify({
					ok: true,
					data: {
						trng_health_status: 'HEALTHY (RCT: PASS, APT: PASS)',
						trng_reseed_count: 2,
						trng_total_bytes_drawn: 1024,
						chaff_key_slots: 16,
						nuisance_key_slots: 8,
						dpa_masking_operations: 4,
						owc_monotonic_counter: 1042,
						tamper_mesh_status: 'SECURE (VOLTAGE: NOMINAL, CLK: NOMINAL, MESH: INTACT)',
						tamper_events: 0,
						tampered: false,
						key_slots_remaining: 1
					}
				})
			})
		);

		await page.goto('/sandbox');
		const baoSection = page.getByTestId('bao-sandbox-section');
		await expect(baoSection).toBeVisible({ timeout: 5000 });
		await expect(baoSection).toContainText(/BaoSandbox · Connected Hardware Lab/i);
		await expect(baoSection).toContainText(/OWC #1042/);

		// Disconnecting hides BaoSandbox immediately
		await page.getByTestId('connect-wallet-pill').click();
		const dialog = page.getByRole('dialog', { name: /Humbled Device Connection/i });
		await dialog.getByRole('button', { name: /^Disconnect$/i }).click();
		await expect(baoSection).toHaveCount(0);
		await expect(page.getByTestId('bao-sandbox-locked')).toBeVisible();
	});
});
