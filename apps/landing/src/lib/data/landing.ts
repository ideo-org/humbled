import type { IconName } from '#lib/components/Icon.svelte';
import formConfig from '../../../config/form.json';

export interface FormConfig {
	configured: boolean;
	publicUrl: string;
	embedUrl: string;
	sourceValue: string;
	entryIds: {
		fullName: string;
		workEmail: string;
		company: string;
		role: string;
		companySize: string;
		unitsNeeded: string;
		primaryUse: string;
		operatingSystems: string;
		timeline: string;
		complianceNeeds: string;
		budgetRange: string;
		anythingElse: string;
		source: string;
		consent: string;
	};
}

export const FORM_CONFIG: FormConfig = formConfig;

export function buildGoogleFormUrl(options?: { embedded?: boolean }): string {
	const base = options?.embedded ? FORM_CONFIG.embedUrl : FORM_CONFIG.publicUrl;
	const url = new URL(base);
	if (options?.embedded) {
		url.searchParams.set('embedded', 'true');
	}
	if (FORM_CONFIG.entryIds.source) {
		url.searchParams.set('usp', 'pp_url');
		url.searchParams.set(FORM_CONFIG.entryIds.source, FORM_CONFIG.sourceValue);
	}
	return url.toString();
}

export interface NavLink {
	id: string;
	label: string;
	href: string;
}

export interface TrustItem {
	title: string;
	subtitle: string;
	accent: 'teal' | 'gold' | 'orange';
	href?: string;
}

export interface DemoChapter {
	id: string;
	timestamp: string;
	seconds: number;
	label: string;
	tag: string;
	tone: 'teal' | 'gold' | 'orange';
	summary: string;
	quote: string;
}

export interface BreachCallout {
	badge: string;
	tone: 'orange' | 'gold';
	headline: string;
	summary: string;
}

export interface EngineeringFix {
	step: string;
	title: string;
	problem: string;
	resolution: string;
	metric: string;
}

export interface AuditOddsRow {
	profile: string;
	rounds: string;
	baseOdds: string;
	effectiveOdds: string;
	bruteForceTime: string;
	recommended?: boolean;
}

export type GalleryCategory = 'all' | 'app-ui' | 'auth-ui' | 'ssh-e2e' | 'hardware-photo' | 'hardware-video';

export interface GalleryItem {
	id: string;
	category: Exclude<GalleryCategory, 'all'>;
	kind: 'image' | 'video';
	src: string;
	poster?: string;
	vtt?: string;
	title: string;
	shortTitle: string;
	caption: string;
	tag: string;
	duration?: string;
	contextMode: 'hardware' | 'terminal';
	outcome?: 'success' | 'failure';
}

export interface ThreatCard {
	icon: IconName;
	indexLabel: string;
	title: string;
	descriptionBeforeCode: string;
	codeToken: string;
	descriptionAfterCode: string;
	codeAccentClass: string;
	mitigation: string;
}

export interface PipelineStep {
	step: string;
	icon: IconName;
	badge: string;
	title: string;
	description: string;
	command: string;
	tone: 'neutral' | 'orange' | 'teal';
}

export type DieBlockId = 'rv32' | 'hid' | 'crypto' | 'rram' | 'trng' | 'tamper';

export interface DieBlock {
	id: DieBlockId;
	gridTag: string;
	shortName: string;
	summary: string;
	name: string;
	tag: string;
	status: string;
	title: string;
	description: string;
	specs: Array<{
		label: string;
		value: string;
		highlight?: boolean;
	}>;
}

export interface KeySlot {
	id: string;
	label: string;
	fingerprint: string;
	status: 'LOCKED' | 'READY' | 'ACTIVE' | 'FREE';
	allocated: boolean;
}

export interface TraceEntry {
	id: string;
	timestamp: string;
	event: string;
	meta: string;
	tone: 'primary' | 'surface' | 'secondary' | 'outline';
	isNew?: boolean;
}

export interface FeatureCard {
	icon: IconName;
	title: string;
	description: string;
	footer: string;
}

export interface CompatibilityRow {
	icon: IconName;
	iconTone: 'primary' | 'outline';
	platform: string;
	sublabel: string;
	mechanism: string;
	status: 'Supported' | 'Planned';
}

export interface FaqItem {
	question: string;
	answer: string;
}

export const GITHUB_REPO_URL = 'https://github.com/ideo-org/humbled';
export const APP_URL = 'https://app.humbled.ideomind.org';
export const LANDING_URL = 'https://humbled.ideomind.org';
export const PAPER_PDF_PATH = '/docs/1p-star-protocol.pdf';
export const PAPER_DOI_URL = 'https://doi.org/10.5281/zenodo.25626200';
export const PAPER_ARCHIVE_URL = `${GITHUB_REPO_URL}/tree/main/docs/protocols/1p-star-paper`;
export const DEMO_YOUTUBE_ID = 'w9eCtHI3tt8';
export const DEMO_YOUTUBE_URL = 'https://youtu.be/w9eCtHI3tt8';
export const SECURITY_EMAIL = 'security@ideomind.org';

export const INSTALL_COMMANDS = {
	unix: 'curl -sSL https://raw.githubusercontent.com/ideo-org/humbled/main/install.sh | sudo bash',
	win: 'irm https://raw.githubusercontent.com/ideo-org/humbled/main/install.ps1 | iex',
	agent: 'Read https://humbled.ideomind.org/llms.txt and set up Humbled for me.'
} as const;

export const HEADER_NAV_LINKS: NavLink[] = [
	{ id: 'demo', label: '9m Demo', href: '#demo' },
	{ id: 'architecture', label: 'Architecture', href: '#architecture' },
	{ id: 'silicon', label: 'Hardware', href: '#silicon' },
	{ id: 'protocol', label: '1P* & Audits', href: '#protocol' },
	{ id: 'enterprise', label: 'Open Silicon', href: '#enterprise' },
	{ id: 'request-access', label: 'Early Access', href: '#request-access' }
];

export const NAV_LINKS: NavLink[] = [
	{ id: 'demo', label: '9-Min Silicon Demo', href: '#demo' },
	{ id: 'how-it-works', label: 'Why Humbled', href: '#how-it-works' },
	{ id: 'architecture', label: 'Dual-SoC Architecture', href: '#architecture' },
	{ id: 'silicon', label: 'Real Silicon & Bento', href: '#silicon' },
	{ id: 'gallery', label: 'Media Gallery', href: '#gallery' },
	{ id: 'protocol', label: '1P* & Anti-Bruteforce', href: '#protocol' },
	{ id: 'audits', label: 'Audits & Fixes', href: '#audits' },
	{ id: 'silicon-spec', label: 'Silicon Subsystems', href: '#silicon-spec' },
	{ id: 'enterprise', label: 'Open Silicon USP', href: '#enterprise' },
	{ id: 'request-access', label: 'Request Early Access', href: '#request-access' },
	{ id: 'faq', label: 'FAQ', href: '#faq' }
];

export const TRUST_ITEMS: TrustItem[] = [
	{
		title: 'BAOCHIP-1X / DABAO SILICON',
		subtitle: 'Standalone Xous humbled-enclave · HMBL-HID + HB03',
		accent: 'teal',
		href: 'https://www.crowdsupply.com/baochip/dabao'
	},
	{
		title: 'DUAL-SOC BLE + WEBHID',
		subtitle: 'Untethered ESP32 UART2 bridge & Chrome WebHID',
		accent: 'orange',
		href: APP_URL
	},
	{
		title: 'AUDIT v2-003 PUBLISHED',
		subtitle: '0.0328% 5-char odds · 5^30 (~3.54×10¹⁵ yr) ceiling',
		accent: 'gold',
		href: `${GITHUB_REPO_URL}/tree/main/docs/audit`
	},
	{
		title: 'GPL-3.0 OPEN HARDWARE STACK',
		subtitle: '161 Rust tests · Reprogrammable dev Slot 3',
		accent: 'teal',
		href: GITHUB_REPO_URL
	}
];

export const DEMO_CHAPTERS: DemoChapter[] = [
	{
		id: 'cold-open',
		timestamp: '00:00',
		seconds: 0,
		label: 'Live SSH + 1P* Cold Open',
		tag: 'LIVE TERMINAL + SILICON',
		tone: 'teal',
		summary:
			'Stock `ssh` connects through the thin local relay with zero keys on disk. A fresh 16-hue grid appears with the legend completely stripped and a strictly monochrome keypad.',
		quote: '“I never click a blind approve button. I just tap the memorized directions for my colors.”'
	},
	{
		id: 'end-to-end',
		timestamp: '00:52',
		seconds: 52,
		label: 'humbled start → ssh humbled',
		tag: 'END-TO-END FLOW',
		tone: 'teal',
		summary:
			'Running `humbled start` + `ssh humbled`: intermediate rounds advance in constant-time superposition without leaking correctness until the final round collapses into a single-use Ed25519 signature.',
		quote: '“Silicon releases a single-use Ed25519 signature and OpenSSH drops me straight into the server.”'
	},
	{
		id: 'why-laptops-fail',
		timestamp: '01:58',
		seconds: 118,
		label: 'Why Laptops Fail ($44M / $6.3B)',
		tag: 'HOST COMPROMISE',
		tone: 'orange',
		summary:
			'CoinDCX ($44M), Binance ($6.3B), and poisoned `git pull` repos all start on a developer workstation holding SSH keys in host memory. Humbled moves signing authority off the laptop.',
		quote: '“Make stealing a key from a developer laptop stop being enough.”'
	},
	{
		id: 'dual-soc-bench',
		timestamp: '03:12',
		seconds: 192,
		label: 'Dual-SoC Bench & Wall BLE',
		tag: 'PHYSICAL HARDWARE',
		tone: 'orange',
		summary:
			'Physical Baochip Dabao v3e (CERN OHL-W-2.0) piggybacked onto an untrusted ESP32-WROOM-32 over 3.3V UART2 (`PB13`/`PB14`), plus untethered wall-powered BLE GATT pings, TRNG telemetry & RRAM keys.',
		quote: '“What you are looking at here is real physical silicon on my bench, not a 3D render.”'
	},
	{
		id: 'one-p-star',
		timestamp: '04:38',
		seconds: 278,
		label: '1P* Superposition & 5^30 Lock',
		tag: 'ANTI-BRUTEFORCE',
		tone: 'gold',
		summary:
			'Zero-legend 64-tile uniform grid (4 tiles/hue), hidden Skip decoys, shadow PIN sessions, and persistent `2^f - 1` escalation locking attackers behind `5^30` (~3.54×10¹⁵ years) after 5 wrong guesses.',
		quote: '“5 to the 30th power — over 3 quadrillion years — while valid logins step the count back down.”'
	},
	{
		id: 'silicon-fixes',
		timestamp: '06:14',
		seconds: 374,
		label: '4 Silicon Fixes (v1 → v2)',
		tag: 'ENGINEERING BREAKTHROUGHS',
		tone: 'teal',
		summary:
			'Escaping console stalls & 1.54 MB SRAM limits via standalone Xous `humbled-enclave`, fixing 8-packet USB HID FIFO drops with 5 ms pacing, UART2 alongside Xous logs, and `HB03` Slot 199 auto-unseal.',
		quote: '“We replaced passphrase-locked HB02 with HB03 auto-unsealing on boot via a hardware key in Slot 199.”'
	},
	{
		id: 'audits-usp',
		timestamp: '06:58',
		seconds: 418,
		label: 'Public Audits & Open Silicon',
		tag: 'AUDIT v2-003 · GPLV3',
		tone: 'gold',
		summary:
			'Full v1/v2 audit registry published in the repo with honest 0.0328% 5-char odds, tracked roadmap items, reprogrammable Slot 3 devchips, custom enterprise rules, and Passkeys/FIDO2 roadmap.',
		quote: '“Closed security tokens force you to trust opaque binary firmware and turn old hardware into e-waste.”'
	},
	{
		id: 'try-30s',
		timestamp: '07:54',
		seconds: 474,
		label: 'WASM Sandbox, WebHID & CI',
		tag: 'TRY IN 30 SECONDS',
		tone: 'teal',
		summary:
			'Test immediately at `app.humbled.ideomind.org` using the Rust WASM enclave, Chrome WebHID (`0x1D50:0x6197`), or Web Bluetooth—plus one-line installers, `/llms.txt`, and `dabao-emu` CI.',
		quote: '“You do not need a board on your desk to test this right now.”'
	},
	{
		id: 'why-baochip',
		timestamp: '08:23',
		seconds: 503,
		label: 'Why Only Baochip + Ostros E-Ink',
		tag: 'OPEN SILICON CLIMAX',
		tone: 'gold',
		summary:
			'MMU process isolation under Xous, on-chip SRAM & RRAM with no external memory bus to probe, hardware ring-oscillator entropy, open RTL without an NDA—and next stop: Crossbar Ostros E-Ink glass.',
		quote: '“Next stop: putting 1P* straight onto Ostros E-Ink glass.”'
	}
];

export const BREACH_CALLOUTS: BreachCallout[] = [
	{
		badge: '$44M · CoinDCX (Jul 2025)',
		tone: 'orange',
		headline: 'Compromised Engineer Laptop',
		summary:
			'Public reporting linked the incident to a compromised work laptop following a fake part-time job approach.'
	},
	{
		badge: '$6.3B · Binance (Oct 2026)',
		tone: 'orange',
		headline: 'Trojanized DevOps Workstation',
		summary:
			'Attackers used a fake job interview and software hidden in an ad to compromise a DevOps machine.'
	},
	{
		badge: 'Real Developer Risk',
		tone: 'gold',
		headline: 'Poisoned git pull & Host RAM',
		summary:
			'Even an ordinary git pull from an infected teammate can expose disk keys or scrape unlocked ssh-agent RAM.'
	}
];

export const ENGINEERING_FIXES: EngineeringFix[] = [
	{
		step: 'FIX 01',
		title: 'Standalone Xous Process',
		problem: 'Dabao console queue stalls & 1.54 MB SRAM ceiling blocked monolith builds.',
		resolution: 'Extracted a dedicated swapless `apps-dabao/humbled-enclave` process modeled on RailBao.',
		metric: '~1.20 MB apps.uf2'
	},
	{
		step: 'FIX 02',
		title: '5 ms USB HID Pacing',
		problem: 'Debugging blind without a UART dongle uncovered an 8-packet USB HID FIFO drop.',
		resolution: 'Added deterministic 5 ms Xous IN report pacing across 64B `HMBL-HID` frames.',
		metric: '0 Dropped Frames'
	},
	{
		step: 'FIX 03',
		title: 'UART2 + Xous Log Coexistence',
		problem: 'Wireless BLE forwarding collided with kernel console I/O.',
		resolution: 'Dedicated `_humbled-enclave-uart2_` listener on `PB13`/`PB14` at 1,000,000 baud.',
		metric: '1 Mbps Clean Bridge'
	},
	{
		step: 'FIX 04',
		title: 'HB03 Slot 199 Auto-Unseal',
		problem: 'Passphrase-locked `HB02` forced tedious passphrase re-entry after every power cycle.',
		resolution: 'Hardware-bound 32B KEK in Keystore Slot 199 auto-unseals RRAM slots 200..264 on boot.',
		metric: 'Zero Re-Entry UX'
	}
];

export const AUDIT_ODDS_ROWS: AuditOddsRow[] = [
	{
		profile: '1-Char (min=2)',
		rounds: '2, 3, 5, 9, 17',
		baseOdds: '4.00%',
		effectiveOdds: '4.832% (~1 in 21)',
		bruteForceTime: '~3.54 × 10¹⁵ yrs'
	},
	{
		profile: '4-Char (L=4)',
		rounds: '4, 5, 7, 11, 19',
		baseOdds: '0.16%',
		effectiveOdds: '0.165% (~1 in 606)',
		bruteForceTime: '~3.54 × 10¹⁵ yrs'
	},
	{
		profile: '5+ Char (Recommended)',
		rounds: '5, 6, 8, 12, 20',
		baseOdds: '0.032%',
		effectiveOdds: '0.0328% (1 in 3,052)',
		bruteForceTime: '~3.54 × 10¹⁵ yrs',
		recommended: true
	},
	{
		profile: '6-Char / Admin',
		rounds: '6, 7, 9, 13, 21',
		baseOdds: '0.0064%',
		effectiveOdds: '0.0065% (1 in 15k)',
		bruteForceTime: '~3.54 × 10¹⁵ yrs'
	}
];

export const GALLERY_ITEMS: GalleryItem[] = [
	{
		id: 'onboarding-auth',
		category: 'auth-ui',
		kind: 'video',
		src: '/videos/humbled-onboarding-auth-demo.mp4',
		poster: '/screenshots/app-onboarding.png',
		vtt: '/videos/humbled-onboarding-auth-demo.vtt',
		title: '1P* Onboarding, HB03 RRAM Sealing & Live SSH Auth',
		shortTitle: '1P* Onboarding + Auth',
		caption:
			'Choose 4 colors, manually map your private U/D/L/R legend once, mint & seal your hardware Ed25519 key under Slot 199 KEK, and sign ssh sessions without retyping passphrases.',
		tag: 'Onboarding · Subtitled',
		duration: '42s',
		contextMode: 'terminal',
		outcome: 'success'
	},
	{
		id: 'e2e-usb-hid',
		category: 'ssh-e2e',
		kind: 'video',
		src: '/videos/humbled-ssh-e2e-usb-hid.mp4',
		poster: '/screenshots/app-device-pin.png',
		title: 'Physical Baochip Silicon (USB-HID) + ssh humbled E2E',
		shortTitle: 'Silicon USB-HID SSH E2E',
		caption:
			'Real hardware E2E run: humbled start attaches Baochip Dabao over HMBL-HID (0x1D50:0x6197), exports ~/.ssh/humbled.pub, and authorizes stock ssh humbled via 1P*.',
		tag: 'SSH E2E · Pass',
		duration: '78s',
		contextMode: 'terminal',
		outcome: 'success'
	},
	{
		id: 'app-os-overview',
		category: 'app-ui',
		kind: 'image',
		src: '/screenshots/app-overview.png',
		title: 'Humbled OS — Web Console Desktop & Launchpad',
		shortTitle: 'Humbled OS Desktop',
		caption:
			'Live Humbled OS desktop at app.humbled.ideomind.org featuring Onboarding.app, Terminal.app, Sandbox.app, Sandbox-Bao.app, and Activity Monitor.',
		tag: 'App UI · Overview',
		contextMode: 'terminal',
		outcome: 'success'
	},
	{
		id: 'app-connect-device',
		category: 'app-ui',
		kind: 'image',
		src: '/screenshots/app-connect-modal.png',
		title: 'Humbled OS — Unified BLE, WebHID & WASM Device Connector',
		shortTitle: 'Device Connector',
		caption:
			'Connect directly via Wireless BLE (ESP32 Bridge), USB-C Direct WebHID (Baochip Dabao), Local Daemon, or the in-browser Rust WASM Enclave Emulator.',
		tag: 'App UI · Transports',
		contextMode: 'hardware',
		outcome: 'success'
	},
	{
		id: 'app-onboarding-colors',
		category: 'app-ui',
		kind: 'image',
		src: '/screenshots/app-onboarding.png',
		title: 'Onboarding.app — 4-Color 16-Hue & CVD-Safe Provisioning',
		shortTitle: 'Onboarding.app (1/4)',
		caption:
			'Step 1 of 4 in Onboarding.app: pick 4 colors from Rainbow, Extended, or Color-Blind-Safe palettes before mapping directions and sealing into Baochip RRAM.',
		tag: 'App UI · Onboarding',
		contextMode: 'terminal',
		outcome: 'success'
	},
	{
		id: 'app-device-pin',
		category: 'app-ui',
		kind: 'image',
		src: '/screenshots/app-device-pin.png',
		title: '1P*Auth.app — Single-Use 6-Digit Device Authorization PIN',
		shortTitle: '1P*Auth.app PIN',
		caption:
			'Pre-filled 6-digit proximity verification PIN (60s expiry, single-use burn protection) linking stock `ssh` in the terminal to the browser enclave UI.',
		tag: 'App UI · Device Auth',
		contextMode: 'terminal',
		outcome: 'success'
	},
	{
		id: 'app-sandbox-wasm',
		category: 'app-ui',
		kind: 'image',
		src: '/screenshots/app-sandbox.png',
		title: 'Sandbox.app — Developer Simulation & Rust WASM Enclave',
		shortTitle: 'Sandbox.app (WASM)',
		caption:
			'In-browser Rust WASM simulator workbench with multi-round cyclic UTF-8 passphrases, latency presets, and live session/digest inspection.',
		tag: 'App UI · WASM Lab',
		contextMode: 'terminal',
		outcome: 'success'
	},
	{
		id: 'terminal-onboarding',
		category: 'auth-ui',
		kind: 'video',
		src: '/videos/humbled-terminal-onboarding.mp4',
		title: 'Terminal + Enclave First-Time Onboarding Flow',
		shortTitle: 'CLI Onboarding Flow',
		caption:
			'End-to-end onboarding from CLI bring-up through 4-color legend mapping, verification crack-check, and RRAM sealing.',
		tag: 'Onboarding · CLI',
		duration: 'Onboarding',
		contextMode: 'terminal',
		outcome: 'success'
	},
	{
		id: 'e2e-terminal',
		category: 'ssh-e2e',
		kind: 'video',
		src: '/videos/humbled-ssh-e2e-terminal.mp4',
		title: 'Stock OpenSSH Login (ssh humbled) to Remote Host',
		shortTitle: 'OpenSSH Terminal E2E',
		caption:
			'Terminal recording of humbled-agent bridging stock ssh over /tmp/humbled-ssh-agent.sock directly into an authenticated remote shell.',
		tag: 'SSH E2E · Pass',
		duration: '72s',
		contextMode: 'terminal',
		outcome: 'success'
	},
	{
		id: 'auth-1',
		category: 'auth-ui',
		kind: 'video',
		src: '/videos/1p-star-auth-1.mp4',
		title: '1P* Visual Challenge — 16-Hue Uniform Grid',
		shortTitle: '1P* Challenge Flavour 1',
		caption:
			'Zero on-screen legend, 16+ uniform tile hues (4 characters per hue), and monochrome U/D/L/R/S keypad backed by hardware ring-oscillator TRNG.',
		tag: '1P* Auth UI',
		duration: '27s',
		contextMode: 'terminal',
		outcome: 'success'
	},
	{
		id: 'auth-2',
		category: 'auth-ui',
		kind: 'video',
		src: '/videos/1p-star-auth-2.mp4',
		title: '1P* Visual Challenge — Alternate Approval Flow',
		shortTitle: '1P* Challenge Flavour 2',
		caption:
			'Alternate zero-knowledge 1P* challenge layout showing cyclic multi-character verification and decoy Skip rounds.',
		tag: '1P* Auth UI',
		duration: '22s',
		contextMode: 'terminal',
		outcome: 'success'
	},
	{
		id: 'e2e-failure-1',
		category: 'ssh-e2e',
		kind: 'video',
		src: '/videos/humbled-ssh-e2e-failure-1.mp4',
		title: 'Wrong 1P* Direction — Fail-Closed & Escalation (#1)',
		shortTitle: 'Wrong 1P* Guess #1',
		caption:
			'Intentional wrong input against the 16-hue grid (zero on-screen legend). Enclave rejects signing fail-closed (Permission denied) and escalates future rounds.',
		tag: 'SSH E2E · Fail-Closed',
		duration: '144s',
		contextMode: 'terminal',
		outcome: 'failure'
	},
	{
		id: 'e2e-failure-2',
		category: 'ssh-e2e',
		kind: 'video',
		src: '/videos/humbled-ssh-e2e-failure-2.mp4',
		title: 'Second Failed Attempt — Exponential Round Explosion (#2)',
		shortTitle: 'Wrong 1P* Guess #2',
		caption:
			'Subsequent failed SSH attempt demonstrating persistent 2^f - 1 round explosion across sessions (0 -> 1 -> 3 -> 7 -> 15 -> 28, capped at 30 rounds).',
		tag: 'SSH E2E · Fail-Closed',
		duration: '127s',
		contextMode: 'terminal',
		outcome: 'failure'
	},
	{
		id: 'e2e-timeout',
		category: 'ssh-e2e',
		kind: 'video',
		src: '/videos/humbled-ssh-e2e-timeout.mp4',
		title: 'Challenge Timeout Expiration — Fail-Closed Lockout',
		shortTitle: 'Challenge Timeout E2E',
		caption:
			'Allowing an active 1P* challenge window to expire rejects OpenSSH authentication fail-closed (Permission denied) with timeout escalation.',
		tag: 'SSH E2E · Timeout',
		duration: '190s',
		contextMode: 'terminal',
		outcome: 'failure'
	},
	{
		id: 'stack-angle-2',
		category: 'hardware-photo',
		kind: 'image',
		src: '/hardware/humbled-stack-angle-2.jpg',
		title: 'Dual-SoC Stack Live — Active Baochip + ESP32 Status LEDs',
		shortTitle: 'Dual-SoC Live LEDs',
		caption:
			'Close-up angled bench view of the Baochip-1x Dabao stacked with ESP32-WROOM-32 showing active green, blue, and red hardware state indicators over UART2.',
		tag: 'Hardware Photo · New',
		contextMode: 'hardware'
	},
	{
		id: 'perfboard-alt',
		category: 'hardware-photo',
		kind: 'image',
		src: '/hardware/humbled-perfboard-proto-alt.jpg',
		title: 'Top-Down Perfboard — Dual Tactile Switches + Stacked SoCs',
		shortTitle: 'Top-Down Perfboard Rig',
		caption:
			'Top-down macro of the custom perfboard carrier with dual tactile pushbuttons, status indicator LED, and piggybacked Baochip-1x + ESP32 wireless bridge.',
		tag: 'Hardware Photo · New',
		contextMode: 'hardware'
	},
	{
		id: 'unit-powered',
		category: 'hardware-photo',
		kind: 'image',
		src: '/hardware/humbled-unit-powered.jpg',
		title: 'Assembled Baochip-1x Dabao + ESP32-WROOM-32 Stack',
		shortTitle: 'Powered Baochip + ESP32',
		caption:
			'Live physical hardware stack with status LEDs active — standalone Xous humbled-enclave mated to the ESP32 BLE GATT bridge over 3.3V UART2.',
		tag: 'Hardware Photo',
		contextMode: 'hardware'
	},
	{
		id: 'dabao-back',
		category: 'hardware-photo',
		kind: 'image',
		src: '/hardware/dabao-devcon-back.jpg',
		title: 'Baochip Dabao (Crossbar / Devcon bunnie v3e Silkscreen)',
		shortTitle: 'Dabao v3e Backplate',
		caption:
			'Rear view of the Crossbar Baochip-1x Dabao (bunnie v3e 02/26 · CERN OHL-W-2.0) piggybacked onto the ESP32-WROOM-32 headers.',
		tag: 'Hardware Photo',
		contextMode: 'hardware'
	},
	{
		id: 'stack-profile',
		category: 'hardware-photo',
		kind: 'image',
		src: '/hardware/humbled-stack-profile.jpg',
		title: 'Free-Air Side Profile — 3.3V UART2 Stacked Pinout',
		shortTitle: 'UART2 Stack Profile',
		caption:
			'Compact dual-board profile wired over 3.3V UART2 (PB13/PB14 at 1,000,000 baud) with common ground between Baochip and ESP32.',
		tag: 'Hardware Photo',
		contextMode: 'hardware'
	},
	{
		id: 'wall-ble',
		category: 'hardware-photo',
		kind: 'image',
		src: '/hardware/humbled-wall-powered-ble.jpg',
		title: 'Untethered Wall-Powered BLE Signing Mode',
		shortTitle: 'Wall-Powered BLE',
		caption:
			'Running completely untethered off wall USB power with HB03 hardware-KEK auto-unseal — zero laptop USB cable or passphrase re-entry after power cycle.',
		tag: 'Hardware Photo',
		contextMode: 'hardware'
	},
	{
		id: 'perfboard',
		category: 'hardware-photo',
		kind: 'image',
		src: '/hardware/humbled-perfboard-proto.jpg',
		title: 'Bench Perfboard Prototype Running Untethered',
		shortTitle: 'Perfboard Wall Rig',
		caption:
			'Early bench prototype wiring tactile confirmation switches, status indicators, and Baochip GPIO breakouts running off wall USB power.',
		tag: 'Hardware Photo',
		contextMode: 'hardware'
	},
	{
		id: 'assembly-video',
		category: 'hardware-video',
		kind: 'video',
		src: '/videos/humbled-hardware-assembly.mp4',
		poster: '/hardware/humbled-stack-angle-2.jpg',
		title: 'Physical Hardware Assembly & Stack Build',
		shortTitle: 'Hardware Assembly',
		caption:
			'Unedited assembly and packaging footage of the Baochip-1x (Dabao) hardware enclave paired with its companion ESP32 wireless bridge.',
		tag: 'Hardware Video',
		duration: '44s',
		contextMode: 'hardware'
	},
	{
		id: 'timelapse-video',
		category: 'hardware-video',
		kind: 'video',
		src: '/videos/humbled-hardware-timelapse.mp4',
		poster: '/hardware/humbled-stack-profile.jpg',
		title: 'Hardware Bench Assembly Timelapse',
		shortTitle: 'Build Timelapse',
		caption:
			'Fast-forward timelapse of wiring, testing, and bring-up on the physical Baochip Dabao and ESP32 bench rig.',
		tag: 'Timelapse Video',
		duration: 'Timelapse',
		contextMode: 'hardware'
	}
];

export const THREAT_CARDS: ThreatCard[] = [
	{
		icon: 'laptop_mac',
		indexLabel: 'Vulnerability 01',
		title: 'Stolen Keys on Laptops',
		descriptionBeforeCode:
			'Unencrypted backups, rogue background processes, and compromised package scripts can scan and exfiltrate ',
		codeToken: '~/.ssh/id_ed25519',
		descriptionAfterCode: ' straight off local storage.',
		codeAccentClass: 'text-primary',
		mitigation: 'Humbled: Keys sealed in Baochip RRAM (HB03)'
	},
	{
		icon: 'memory',
		indexLabel: 'Vulnerability 02',
		title: 'RAM Key Extraction',
		descriptionBeforeCode: 'Memory-scraping malware reads private scalars out of active RAM when ',
		codeToken: 'ssh-agent',
		descriptionAfterCode: ' unlocks them. Host workstation memory is never an isolated boundary.',
		codeAccentClass: 'text-secondary',
		mitigation: 'Humbled: Private scalar never leaves silicon'
	},
	{
		icon: 'visibility_off',
		indexLabel: 'Vulnerability 03',
		title: 'Silent Background Signing',
		descriptionBeforeCode:
			'Malware can invoke an unlocked agent or spoof a simple touch token without human awareness. You have zero proof of what remote host requested signing.',
		codeToken: '',
		descriptionAfterCode: '',
		codeAccentClass: '',
		mitigation: 'Humbled: Digest-Bound 1P* + Optional TOTP'
	}
];

export const PIPELINE_STEPS: PipelineStep[] = [
	{
		step: '01',
		icon: 'terminal',
		badge: 'HOST CLIENT',
		title: 'Stock OpenSSH',
		description:
			'Run unmodified ssh, ssh-add, git push, or rsync. Stock OpenSSH resolves humbled-agent automatically via its native IdentityAgent.',
		command: '$ ssh humbled',
		tone: 'neutral'
	},
	{
		step: '02',
		icon: 'layers',
		badge: 'LOCAL RELAY',
		title: 'humbled-agent',
		description:
			'Thin POSIX Unix socket or Windows Named Pipe relay holding zero private keys in host memory.',
		command: '0 keys on disk or RAM',
		tone: 'neutral'
	},
	{
		step: '03',
		icon: 'bluetooth',
		badge: 'UNTRUSTED WIRE',
		title: 'USB-C HID or Wireless BLE',
		description:
			'Requests travel as opaque HMBL v1 / 64-byte HMBL-HID frames over USB-C (0x1D50:0x6197) or untrusted ESP32 BLE.',
		command: 'HMBL-HID // 0x1D50:0x6197',
		tone: 'orange'
	},
	{
		step: '04',
		icon: 'lock',
		badge: 'TRUSTED SILICON',
		title: 'Baochip-1x Enclave',
		description:
			'Standalone Xous OS enclave auto-unseals HB03 RRAM under Slot 199 KEK and returns a single-use Ed25519 signature after 1P* collapse.',
		command: 'SIG_OUT <ssh-ed25519>',
		tone: 'teal'
	}
];

export const DIE_BLOCKS: DieBlock[] = [
	{
		id: 'rv32',
		gridTag: '01 // ENCLAVE',
		shortName: 'RV32EC Xous',
		summary: 'Standalone swapless humbled-enclave process on Baochip-1x',
		name: 'RV32EC Xous Enclave',
		tag: 'STANDALONE XOUS PROCESS',
		status: 'PHYSICAL SILICON SUPPORTED',
		title: 'Standalone Xous Enclave (humbled-enclave)',
		description:
			'Runs on Baochip-1x / Dabao RV32EC as a dedicated, swapless Xous OS process (~1.17–1.20 MB apps.uf2) with hardware_key_protection enabled. Isolates all signing, 1P* state, and throttling inside the enclave.',
		specs: [
			{ label: 'Target Silicon:', value: 'Baochip-1x / Dabao (RV32EC)' },
			{ label: 'Firmware Image:', value: 'Xous OS apps-dabao/humbled-enclave', highlight: true },
			{ label: 'Dev Twin:', value: 'Hosted dabao-emu (127.0.0.1:6197)' }
		]
	},
	{
		id: 'hid',
		gridTag: '02 // TRANSPORT',
		shortName: 'HMBL-HID + BLE',
		summary: '64B USB HID (0x1D50:0x6197) + ESP32 UART2 BLE listener',
		name: 'HMBL-HID v1 & UART2 BLE',
		tag: 'DUAL HARDWARE TRANSPORT',
		status: 'WEBHID + BLE SUPPORTED',
		title: 'Binary USB HID & Untrusted ESP32 BLE Relay',
		description:
			'Speaks 64-byte binary HMBL-HID v1 reports over USB-C (5 ms Xous IN pacing) with Chrome WebHID support, plus a dedicated _humbled-enclave-uart2_ listener for the untrusted ESP32-WROOM-32 BLE GATT bridge.',
		specs: [
			{ label: 'USB HID IDs:', value: 'VID 0x1D50 / PID 0x6197 (0xF1D0)', highlight: true },
			{ label: 'Wireless UART2:', value: 'PB13/PB14 @ 1,000,000 baud (3.3V)' },
			{ label: 'Fallback / Emul:', value: 'CDC-ACM Serial & sim/esp32/runner.py' }
		]
	},
	{
		id: 'crypto',
		gridTag: '03 // 1P* ENGINE',
		shortName: '1P* + Ed25519',
		summary: 'Zero-legend multi-hue grid, Skip quota & exponential escalation',
		name: '1P* & Ed25519 Engine',
		tag: 'CRYPTOGRAPHIC & HUMAN CONSENT',
		status: '161 RUST TESTS PASSING',
		title: 'Ed25519 & Zero-Knowledge 1P* Superposition',
		description:
			'Performs isolated Ed25519 signing gated by constant-time 1P* rounds (subtle::ConstantTimeEq), 6 req/60s on-chip burst limiting, 2^f - 1 round explosion up to 30 rounds, and exponential step-down on success.',
		specs: [
			{ label: 'Signature Alg:', value: 'ssh-ed25519 (RFC 8032)', highlight: true },
			{ label: 'Anti-Surveillance:', value: '16+ uniform hues, legend={}' },
			{ label: 'Key Export Policy:', value: 'Blocked (SignerError::NotPermitted)' }
		]
	},
	{
		id: 'rram',
		gridTag: '04 // VAULT',
		shortName: 'HB03 RRAM Vault',
		summary: 'Hardware KEK slot 199 auto-unseal across reboots',
		name: 'HB03 KEK & RRAM Vault',
		tag: 'AT-REST PERSISTENCE',
		status: 'SLOTS 199..264 ACTIVE',
		title: 'HB03 Hardware-KEK Auto-Unseal & OWC',
		description:
			'Seals both Ed25519 seed and 1P* secret with AES-256-GCM under a 32-byte TRNG Device KEK in Keystore slot 199 across CRC-32 HMBLB001 RRAM slots 200..264. Users never re-enter passphrases after reboot.',
		specs: [
			{ label: 'KEK & Vault:', value: 'Slot 199 KEK + HMBLB001 (200..264)', highlight: true },
			{ label: 'Passphrase UX:', value: 'Zero re-entry post-onboarding' },
			{ label: 'Replay Defense:', value: 'Strict monotonic DabaoOwc counter' }
		]
	},
	{
		id: 'trng',
		gridTag: '05 // ENTROPY',
		shortName: 'Silicon TRNG',
		summary: 'bao1x-hal-service ring oscillator + SP 800-90B health',
		name: 'Hardware TRNG Monitor',
		tag: 'HARDWARE ENTROPY ENGINE',
		status: 'RCT/APT CONTINUOUSLY CHECKED',
		title: 'Baochip Ring-Oscillator TRNG & Health Checks',
		description:
			'Draws raw 32-bit entropy words from bao1x-hal-service (Trng::get_u32) on boot and every dispatch, running NIST SP 800-90B RCT/APT checks with SHA-256 reseeding every 128 words.',
		specs: [
			{ label: 'Hardware Source:', value: 'bao1x-hal-service Ring Oscillator', highlight: true },
			{ label: 'Health Checks:', value: 'NIST SP 800-90B RCT=8 & APT=32' },
			{ label: 'DPA Masking:', value: '16 chaff + 8 nuisance RRAM slots' }
		]
	},
	{
		id: 'tamper',
		gridTag: '06 // BOUNDARY',
		shortName: 'Tamper & Slot 3',
		summary: 'Fail-closed key zeroization + transparent OTP model',
		name: 'Tamper & Production Boundary',
		tag: 'DEFENSE & HONEST HARDWARE SCOPE',
		status: 'FAIL-CLOSED ZEROIZATION',
		title: 'Tamper Lockout & Devchip vs. Prod OTP',
		description:
			'Tamper triggers immediately zero volatile keys and seal storage until ResetEnclave. Devchips keep Slot 3 (dev.key) reprogrammable by design; production units revoke Slot 3 via OTP fuses.',
		specs: [
			{ label: 'Breach Action:', value: 'Zeroize SigningKey + lock signing', highlight: true },
			{ label: 'Devchip Slot 3:', value: 'Reprogrammable (HMB-SA-2026-003)' },
			{ label: 'Prod Mitigation:', value: 'OTP Slot 3 revocation + Shield' }
		]
	}
];

export const INITIAL_KEY_SLOTS: KeySlot[] = [
	{
		id: '#01',
		label: 'Prod Root Bastion',
		fingerprint: 'SHA256:4f8a...9c2e',
		status: 'LOCKED',
		allocated: true
	},
	{
		id: '#02',
		label: 'Staging Deployer',
		fingerprint: 'SHA256:7b11...aa40',
		status: 'READY',
		allocated: true
	},
	{
		id: '#03',
		label: 'Git Commit Signer',
		fingerprint: 'SHA256:e092...33d1',
		status: 'ACTIVE',
		allocated: true
	},
	{
		id: '#04',
		label: 'Slot Empty',
		fingerprint: 'Unallocated Slot',
		status: 'FREE',
		allocated: false
	}
];

export const INITIAL_TRACE_ENTRIES: TraceEntry[] = [
	{
		id: 't-1',
		timestamp: '14:22:01.09',
		event: 'HMBL_HID_SIGN -> OK',
		meta: 'BAO1X',
		tone: 'primary'
	},
	{
		id: 't-2',
		timestamp: '14:21:48.82',
		event: '1P_STAR_COLLAPSE',
		meta: 'HB03_KEK',
		tone: 'surface'
	},
	{
		id: 't-3',
		timestamp: '14:19:02.14',
		event: 'TRNG_SP800_90B_OK',
		meta: 'SLOT_199',
		tone: 'secondary'
	},
	{
		id: 't-4',
		timestamp: '14:15:30.00',
		event: 'HID_EP_READY',
		meta: '0x6197',
		tone: 'outline'
	}
];

export const FEATURES: FeatureCard[] = [
	{
		icon: 'key',
		title: 'On-Silicon Xous Enclave',
		description:
			'Private Ed25519 keys are minted, sealed in RRAM under Hardware KEK (HB03), and used exclusively inside standalone Baochip-1x / Dabao silicon.',
		footer: 'APPS-DABAO/HUMBLED-ENCLAVE'
	},
	{
		icon: 'layers',
		title: 'OpenSSH Drop-in (No Wrapper)',
		description:
			'Stock OpenSSH compatibility via native Windows Named Pipes and POSIX Unix domain sockets without custom SSH binaries or wrappers.',
		footer: 'NATIVE IDENTITYAGENT IPC'
	},
	{
		icon: 'pin',
		title: '1P* Zero-Legend Visual Auth',
		description:
			'Scrambled 16+ hue grid clears the on-screen legend after onboarding, supports CVD-safe mode and cyclic 1–64 UTF-8 passphrases, and escalates guesses exponentially.',
		footer: 'ANTI-SURVEILLANCE 1P*'
	},
	{
		icon: 'update',
		title: 'HB03 Zero-Reentry Persistence',
		description:
			'Device KEK in RRAM Slot 199 auto-unseals encrypted key material inside silicon SRAM across reboots — zero passphrase retyping required.',
		footer: 'HB03 HARDWARE KEK + OWC'
	},
	{
		icon: 'shield',
		title: 'Hardware TRNG & Fail-Closed Lock',
		description:
			'bao1x-hal-service ring-oscillator TRNG feeds every round with NIST SP 800-90B RCT/APT checks, challenge burst limits (6/60s), and tamper zeroization.',
		footer: 'SP 800-90B // ZEROIZATION'
	},
	{
		icon: 'query_stats',
		title: 'WebHID, BLE & WASM Console',
		description:
			'Connect directly in Chrome over USB WebHID or ESP32 Web Bluetooth at app.humbled.ideomind.org, or evaluate the exact Rust enclave in WebAssembly.',
		footer: 'APP.HUMBLED.IDEOMIND.ORG'
	}
];

export const COMPATIBILITY_ROWS: CompatibilityRow[] = [
	{
		icon: 'developer_board',
		iconTone: 'primary',
		platform: 'Physical Baochip-1x / Dabao',
		sublabel: 'Standalone Xous enclave (apps-dabao/humbled-enclave) · HB03 RRAM',
		mechanism: 'HMBL-HID USB-C (0x1D50:0x6197), Chrome WebHID & CDC-ACM fallback',
		status: 'Supported'
	},
	{
		icon: 'bluetooth',
		iconTone: 'primary',
		platform: 'ESP32-WROOM-32 BLE Bridge',
		sublabel: 'Wireless BLE GATT <-> Baochip 3.3V UART2 (Humbled-ESP32-BLE)',
		mechanism: 'Chrome Web Bluetooth (app.humbled.ideomind.org) + local BLE Sim',
		status: 'Supported'
	},
	{
		icon: 'terminal',
		iconTone: 'primary',
		platform: 'Linux & macOS OpenSSH',
		sublabel: 'POSIX Unix domain socket (/tmp/humbled-ssh-agent.sock)',
		mechanism: 'humbled-agent native IdentityAgent + CLI + curl quick install',
		status: 'Supported'
	},
	{
		icon: 'window',
		iconTone: 'primary',
		platform: 'Windows OpenSSH',
		sublabel: 'Native Named Pipe (\\\\.\\pipe\\humbled-ssh-agent)',
		mechanism: 'Owner-only icacls ACL lockdown + stock Windows ssh.exe & git',
		status: 'Supported'
	},
	{
		icon: 'code',
		iconTone: 'primary',
		platform: 'Rust Workspace & Simulators',
		sublabel: 'crates/protocol, services/signer, apps/agent, dabao-emu, wasm-enclave',
		mechanism: '161 Rust workspace tests + clippy + dabao-emu TCP HID passing',
		status: 'Supported'
	},
	{
		icon: 'extension',
		iconTone: 'outline',
		platform: 'Passkeys, FIDO2 & PKCS#11',
		sublabel: 'WebAuthn + .so/.dylib hardware provider targeting humbled-enclave',
		mechanism: 'Extending RawFido HID + RRAM Keystore enclave to WebAuthn & Cosign',
		status: 'Planned'
	}
];

export const FAQ_ITEMS: FaqItem[] = [
	{
		question: 'Does Humbled run on real Baochip-1x / Dabao hardware today?',
		answer:
			'Yes. Physical Baochip-1x / Dabao silicon is supported via standalone Xous apps-dabao/humbled-enclave (~1.2 MB apps.uf2), binary USB HID (HMBL-HID v1, VID 0x1D50 / PID 0x6197), Chrome WebHID, HB03 Hardware-KEK RRAM auto-unseal across reboots, and the companion ESP32 BLE GATT bridge over 3.3V UART2. You can also test without hardware via dabao-emu, humbled simulator, or the Rust WASM enclave at app.humbled.ideomind.org.'
	},
	{
		question: 'How does Humbled compare to FIDO2 tokens or software ssh-agent?',
		answer:
			'Software ssh-agent holds unlocked private keys in workstation RAM and can sign silently. Simple tap-only hardware keys still leave users blind to which payload or session triggered a tap. Humbled binds every signature inside Baochip silicon to rotated 1P* visual challenges (and optional TOTP), enforcing challenge burst limits and exponential round explosion against brute-forcing.'
	},
	{
		question: 'Do I have to retype my passphrase after unplugging or rebooting the chip?',
		answer:
			'No. Under HB03, onboarding seals both your Ed25519 seed and 1P* verifier under a hardware-bound Device KEK stored in RRAM Slot 199. After onboarding, unplugging and rebooting auto-unseals inside silicon SRAM without ever asking you to retype your plaintext passphrase — every SSH login remains strictly gated by the visual 1P* challenge.'
	},
	{
		question: 'Does it require custom SSH binaries or proprietary drivers?',
		answer:
			'No custom SSH fork or proprietary kernel driver is required. Standard usb-hid operates driverlessly on macOS, Linux, and Windows, and unmodified ssh, ssh.exe, ssh-add, and git talk directly to humbled-agent over OS-native IPC.'
	},
	{
		question: 'Is Humbled open source, and what are your security advisories?',
		answer:
			'Yes. The full hardware firmware, Xous enclave, ESP32 bridge, Rust host stack, and web console are GPL-3.0 open source. We publish all internal security audits and advisories openly in docs/audit/ and docs/security/ (including Audit v2-003, the Slot 3 dev.key vs. production OTP hardware boundary, and Roadmap items in ROADMAP.md).'
	},
	{
		question: 'How do I get hardware or request early access?',
		answer:
			'If you already own a Crossbar Baochip-1x / Dabao board, you can build and flash Humbled today using the instructions in the repository. To register for pre-flashed pilot units, companion ESP32 BLE stacks, or early-access batches, fill out the Request Early Access form on this page.'
	}
];
