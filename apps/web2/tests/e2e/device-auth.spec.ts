import { expect, test } from '@playwright/test';

test.describe('Enterprise OAuth Device PIN Authorization (/oauth/device)', () => {
	test('renders clean 6-digit PIN entry and redirects /auth/device', async ({ page }) => {
		await page.goto('/oauth/device');

		await expect(page.getByText('Authorize terminal session')).toBeVisible();
		await expect(page.getByLabel('Device code digit 1')).toBeVisible();
		await expect(page.getByLabel('Device code digit 6')).toBeVisible();
		await expect(page.getByRole('button', { name: /Connect & Authorize/i })).toBeDisabled();

		// No glitch or attack telemetry on device auth route
		await expect(page.getByText('Simulate Glitch Attack')).toHaveCount(0);
		await expect(page.getByText('Adversarial & Attack Console')).toHaveCount(0);

		// /auth/device redirects to /oauth/device preserving query parameters
		await page.goto('/auth/device?code=135790');
		await expect(page).toHaveURL(/\/oauth\/device\?code=135790/);
		// Code is prefilled and NOT yet claimed until user clicks Connect & Authorize
		await expect(page.getByLabel('Device code digit 1')).toHaveValue('1');
		await expect(page.getByLabel('Device code digit 6')).toHaveValue('0');
		await expect(page.getByRole('button', { name: /Connect & Authorize/i })).toBeEnabled();
	});

	test('prefills ?code= without burning until Connect & Authorize is clicked, then enforces single-use', async ({
		page
	}) => {
		const activeCodes = new Set(['654321']);
		let claimCallCount = 0;

		await page.route('**/api/info', async (route) => {
			await route.fulfill({
				status: 200,
				contentType: 'application/json',
				body: JSON.stringify({
					ok: true,
					version: { protocol: 1, implementation: 'humbled-signer 0.2.0' },
					public_key: {
						algorithm: 'ssh-ed25519',
						authorized_keys_line: 'ssh-ed25519 AAAA... test@humbled',
						fingerprint: 'SHA256:testfingerprint'
					}
				})
			});
		});

		await page.route('**/api/device/claim', async (route) => {
			claimCallCount += 1;
			const body = route.request().postDataJSON() as { code?: string };
			const code = (body?.code || '').trim();
			if (activeCodes.has(code)) {
				activeCodes.delete(code);
				await route.fulfill({
					status: 200,
					contentType: 'application/json',
					body: JSON.stringify({
						ok: true,
						data: {
							session_id: 'sess_single_use_01',
							round: 1,
							total_rounds: 1,
							buckets: {
								red: ['a', 'b', 'c', 'd'],
								green: ['e', 'f', 'g', 'h'],
								blue: ['i', 'j', 'k', 'l'],
								yellow: ['1', 'm', 'n', 'o']
							},
							expires_in_secs: 60,
							timeout_remaining_secs: 60,
							payload_digest: '0123456789abcdef'.repeat(4),
							key_fingerprint: 'SHA256:testfingerprint'
						}
					})
				});
			} else {
				await route.fulfill({
					status: 400,
					contentType: 'application/json',
					body: JSON.stringify({
						ok: false,
						error: 'This one-time device code has already been used or invalidated.'
					})
				});
			}
		});

		await page.route('**/api/response', async (route) => {
			await route.fulfill({
				status: 200,
				contentType: 'application/json',
				body: JSON.stringify({ ok: true, data: { status: 'authorized' } })
			});
		});

		// Opening the link must prefill the PIN WITHOUT burning the code yet
		await page.goto('/oauth/device?code=654321');
		await expect(page.getByText('Confirm terminal connection')).toBeVisible();
		await expect(page.getByText('654-321')).toBeVisible();
		expect(claimCallCount).toBe(0);

		// Explicitly clicking Connect & Authorize burns the PIN and opens visual matrix
		await page.getByRole('button', { name: /Connect & Authorize/i }).click();
		await expect(page.getByText('Hardware Verification Required')).toBeVisible();
		expect(claimCallCount).toBe(1);

		// Authorize the session cleanly
		await page.getByRole('button', { name: /Direction Up/i }).click();
		await page.getByRole('button', { name: /Authorize Cryptographic Signature/i }).click();
		await expect(page.getByText('AUTHENTICATION AUTHORIZED')).toBeVisible();

		// Authorized screen must not show Try Again / Reset / Start New Round
		await expect(page.getByRole('button', { name: /Try Again/i })).toHaveCount(0);
		await expect(page.getByRole('button', { name: /Reset/i })).toHaveCount(0);

		// Reopening the same URL and clicking Connect & Authorize MUST fail closed
		await page.goto('/oauth/device?code=654321');
		await page.getByRole('button', { name: /Connect & Authorize/i }).click();
		await expect(page.getByText('ONE-TIME CODE ALREADY USED')).toBeVisible();
		await expect(page.getByText('Code is no longer valid')).toBeVisible();
		await expect(page.getByRole('button', { name: /Try Again/i })).toHaveCount(0);
		await expect(page.getByRole('button', { name: /Reset/i })).toHaveCount(0);
	});

	test('supports standalone single-use evaluation preview when offline', async ({ page }) => {
		await page.goto('/oauth/device');

		const evalBtn = page.getByRole('button', { name: 'Issue Single-Use Preview Code' });
		await expect(evalBtn).toBeVisible();
		await evalBtn.click();

		const continueBtn = page.getByRole('button', { name: /Connect & Authorize/i });
		await expect(continueBtn).toBeEnabled();
		const codeText = await page.getByText(/Preview PIN:/).innerText();
		const pinDigits = codeText.replace(/\D/g, '').slice(0, 6);

		await continueBtn.click();
		await expect(page.getByText('Hardware Verification Required')).toBeVisible();

		// Navigating back and clicking Connect & Authorize with the same PIN must reject as consumed
		await page.goto(`/oauth/device?code=${pinDigits}`);
		await page.getByRole('button', { name: /Connect & Authorize/i }).click();
		await expect(page.getByText('ONE-TIME CODE ALREADY USED')).toBeVisible();
	});
});
