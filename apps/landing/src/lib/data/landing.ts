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
	href?: string;
}

export type GalleryCategory = 'all' | 'hardware-photo' | 'hardware-video' | 'ssh-e2e' | 'auth-ui';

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
	title: string;
	description: string;
	command: string;
	commandTone: 'secondary' | 'primary';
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
export const SECURITY_EMAIL = 'security@ideomind.org';

export const HEADER_NAV_LINKS: NavLink[] = [
	{ id: 'gallery', label: 'Gallery', href: '#gallery' },
	{ id: 'how-it-works', label: 'Architecture', href: '#how-it-works' },
	{ id: 'silicon', label: 'Silicon', href: '#silicon' },
	{ id: 'open-source', label: 'Open Source', href: '#open-source' },
	{ id: 'request-access', label: 'Early Access', href: '#request-access' }
];

export const NAV_LINKS: NavLink[] = [
	{ id: 'gallery', label: 'Gallery', href: '#gallery' },
	{ id: 'how-it-works', label: 'Architecture', href: '#how-it-works' },
	{ id: 'silicon', label: 'Silicon Spec', href: '#silicon' },
	{ id: 'telemetry', label: 'Enclave Monitor', href: '#telemetry' },
	{ id: 'features', label: 'Capabilities', href: '#features' },
	{ id: 'open-source', label: 'Open Silicon', href: '#open-source' },
	{ id: 'request-access', label: 'Request Early Access', href: '#request-access' },
	{ id: 'faq', label: 'FAQ', href: '#faq' }
];

export const TRUST_ITEMS: TrustItem[] = [
	{
		title: 'BAOCHIP-1X / DABAO SUPPORTED',
		subtitle: 'Xous humbled-enclave · HMBL-HID + HB03',
		href: 'https://www.crowdsupply.com/baochip/dabao'
	},
	{
		title: 'WEB APP & BLE SIGNER',
		subtitle: 'WebHID & Web Bluetooth at app.humbled.ideomind.org',
		href: APP_URL
	},
	{
		title: 'OPENSSH NATIVE AGENT',
		subtitle: 'Stock ssh & git via OS IPC Sockets / Pipes'
	},
	{
		title: 'GPL-3.0 OPEN SOURCE',
		subtitle: '161 Rust Tests & Public Security Audits',
		href: GITHUB_REPO_URL
	}
];

export const GALLERY_ITEMS: GalleryItem[] = [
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
		id: 'assembly-video',
		category: 'hardware-video',
		kind: 'video',
		src: '/videos/humbled-hardware-assembly.mp4',
		poster: '/hardware/humbled-unit-powered.jpg',
		title: 'Physical Hardware Assembly & Enclosure Build',
		shortTitle: 'Hardware Assembly',
		caption:
			'Unedited assembly and packaging footage of the Baochip-1x (Dabao) hardware enclave paired with its companion ESP32 wireless bridge.',
		tag: 'Hardware Video',
		duration: '44s',
		contextMode: 'hardware'
	},
	{
		id: 'e2e-usb-hid',
		category: 'ssh-e2e',
		kind: 'video',
		src: '/videos/humbled-ssh-e2e-usb-hid.mp4',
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
		id: 'dabao-back',
		category: 'hardware-photo',
		kind: 'image',
		src: '/hardware/dabao-devcon-back.jpg',
		title: 'Baochip Dabao (Crossbar / Devcon Silkscreen)',
		shortTitle: 'Dabao Rear Silkscreen',
		caption:
			'Rear view of the Crossbar Baochip-1x Dabao RISC-V board showing interconnects to the companion ESP32-WROOM-32 wireless module.',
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
			'Running standalone off wall USB power with HB03 hardware-KEK auto-unseal — zero laptop USB tether or passphrase re-entry after power cycle.',
		tag: 'Hardware Photo',
		contextMode: 'hardware'
	},
	{
		id: 'onboarding-auth',
		category: 'auth-ui',
		kind: 'video',
		src: '/videos/humbled-onboarding-auth-demo.mp4',
		vtt: '/videos/humbled-onboarding-auth-demo.vtt',
		title: '1P* Onboarding, HB03 RRAM Sealing & Live SSH Auth',
		shortTitle: '1P* Onboarding + Auth',
		caption:
			'Choose 4 colors, manually map your private U/D/L/R legend once, mint & seal your hardware Ed25519 key under Slot 199 KEK, and sign ssh sessions without retyping passphrases.',
		tag: '1P* UI · Subtitled',
		duration: '42s',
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
		id: 'stack-profile',
		category: 'hardware-photo',
		kind: 'image',
		src: '/hardware/humbled-stack-profile.jpg',
		title: 'Side Profile — 3.3V UART2 Stacked Pinout',
		shortTitle: 'UART2 Stack Profile',
		caption:
			'Compact dual-board profile wired over 3.3V UART2 (PB13/PB14 at 1,000,000 baud) with common ground between Baochip and ESP32.',
		tag: 'Hardware Photo',
		contextMode: 'hardware'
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
	},
	{
		id: 'perfboard',
		category: 'hardware-photo',
		kind: 'image',
		src: '/hardware/humbled-perfboard-proto.jpg',
		title: 'Bench Perfboard Prototype with Tactile Buttons',
		shortTitle: 'Perfboard Prototype',
		caption:
			'Early bench prototype wiring tactile confirmation switches, status indicators, and Baochip GPIO breakouts prior to stacked assembly.',
		tag: 'Hardware Photo',
		contextMode: 'hardware'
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
		title: 'Standard `ssh`',
		description:
			'Run unmodified ssh, ssh-add, or git push. Stock OpenSSH resolves humbled-agent automatically via its native Unix socket or Windows Named Pipe.',
		command: '$ ssh humbled',
		commandTone: 'secondary'
	},
	{
		step: '02',
		icon: 'usb',
		title: 'USB-HID or BLE Bridge',
		description:
			'humbled-agent sends 64-byte HMBL-HID frames directly to Baochip-1x over USB-C (0x1D50:0x6197), or hands off to Chrome WebHID / ESP32 BLE.',
		command: 'HMBL-HID // 0x1D50:0x6197 + BLE',
		commandTone: 'secondary'
	},
	{
		step: '03',
		icon: 'touch_app',
		title: '1P* Visual Challenge',
		description:
			'Payload digests bind to a 16-hue grid (with CVD-safe mode and zero on-screen legend after onboarding). Wrong guesses trigger 2^f - 1 round explosion.',
		command: '1P* ZERO-LEGEND GRID + ESCALATION',
		commandTone: 'primary'
	},
	{
		step: '04',
		icon: 'lock',
		title: 'HB03 Auto-Unseal & Sign',
		description:
			'humbled-enclave auto-unseals its RRAM vault under Slot 199 Hardware KEK with zero passphrase re-entry and returns only the single-use Ed25519 signature.',
		command: 'SIG_OUT <ssh-ed25519>',
		commandTone: 'primary'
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
		icon: 'usb',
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
		platform: 'PKCS#11 & Go Module',
		sublabel: 'Dynamic provider library (.so / .dylib) for Vault & Cosign',
		mechanism: 'Hardware-backed PKCS#11 bridge targeting humbled-enclave',
		status: 'Planned'
	}
];

export const FAQ_ITEMS: FaqItem[] = [
	{
		question: 'Does Humbled run on real Baochip-1x / Dabao hardware today?',
		answer:
			'Yes. Physical Baochip-1x / Dabao silicon is supported via standalone Xous apps-dabao/humbled-enclave (~1.2 MB apps.uf2), binary USB HID (HMBL-HID v1, VID 0x1D50 / PID 0x6197), Chrome WebHID, HB03 Hardware-KEK RRAM auto-unseal across reboots, and the companion ESP32 BLE GATT bridge over 3.3V UART2. You can also test without hardware via dabao-emu, humbled simulator, or the Rust WASM enclave in apps/web2.'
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
			'Yes. The full hardware firmware, Xous enclave, ESP32 bridge, Rust host stack, and web console are GPL-3.0 open source. We publish all internal security audits and advisories openly in docs/audit/ and docs/security/ (including the Slot 3 dev.key vs. production OTP hardware boundary and Roadmap items in ROADMAP.md).'
	},
	{
		question: 'How do I get hardware or request early access?',
		answer:
			'If you already own a Crossbar Baochip-1x / Dabao board, you can build and flash Humbled today using the instructions in the repository. To register for pre-flashed pilot units, companion ESP32 BLE stacks, or early-access batches, fill out the Request Early Access form on this page.'
	}
];
