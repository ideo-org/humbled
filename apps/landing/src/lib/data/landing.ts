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

export function buildGoogleFormUrl(options?: { embedded?: boolean; tierHint?: string }): string {
	const base = options?.embedded ? FORM_CONFIG.embedUrl : FORM_CONFIG.publicUrl;
	const url = new URL(base);
	if (options?.embedded) {
		url.searchParams.set('embedded', 'true');
	}
	if (FORM_CONFIG.entryIds.source) {
		url.searchParams.set('usp', 'pp_url');
		url.searchParams.set(FORM_CONFIG.entryIds.source, FORM_CONFIG.sourceValue);
	}
	if (options?.tierHint && FORM_CONFIG.entryIds.anythingElse) {
		url.searchParams.set('usp', 'pp_url');
		url.searchParams.set(FORM_CONFIG.entryIds.anythingElse, `Interested tier: ${options.tierHint}`);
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

export type DieBlockId = 'rv32' | 'bio' | 'crypto' | 'otp' | 'trng' | 'tamper';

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
	status: 'Supported' | 'In progress' | 'Planned';
}

export interface PricingTier {
	id: 'developer' | 'team' | 'enterprise';
	tierLabel: string;
	badge: string;
	price: string;
	unit: string;
	description: string;
	features: string[];
	ctaLabel: string;
	featured?: boolean;
	tierHint: string;
}

export interface FaqItem {
	question: string;
	answer: string;
}

export const GITHUB_REPO_URL = 'https://github.com/ideo-org/humbled';
export const APP_URL = 'https://app.humbled.ideomind.org';
export const SECURITY_EMAIL = 'security@ideomind.org';

export const HEADER_NAV_LINKS: NavLink[] = [
	{ id: 'how-it-works', label: 'Architecture', href: '#how-it-works' },
	{ id: 'silicon', label: 'Silicon', href: '#silicon' },
	{ id: 'open-source', label: 'Open Source', href: '#open-source' },
	{ id: 'pricing', label: 'Enterprise', href: '#pricing' }
];

export const NAV_LINKS: NavLink[] = [
	{ id: 'how-it-works', label: 'Architecture', href: '#how-it-works' },
	{ id: 'silicon', label: 'Silicon Spec', href: '#silicon' },
	{ id: 'telemetry', label: 'Telemetry Cockpit', href: '#telemetry' },
	{ id: 'features', label: 'Features', href: '#features' },
	{ id: 'open-source', label: 'Open Silicon', href: '#open-source' },
	{ id: 'pricing', label: 'Enterprise', href: '#pricing' },
	{ id: 'faq', label: 'FAQ', href: '#faq' }
];

export const TRUST_ITEMS: TrustItem[] = [
	{
		title: 'WEB APP & BLE SIGNER',
		subtitle: 'Live at app.humbled.ideomind.org',
		href: APP_URL
	},
	{
		title: 'GPL-3.0 OPEN SOURCE',
		subtitle: 'Fork it, build your firmware, ship it',
		href: GITHUB_REPO_URL
	},
	{
		title: 'BAOCHIP-1X / DABAO + BLE',
		subtitle: 'USB-C & ESP32 BLE GATT Verified',
		href: 'https://www.crowdsupply.com/baochip/dabao'
	},
	{
		title: 'OPENSSH NATIVE AGENT',
		subtitle: 'Zero Custom SSH Wrapper Binaries'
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
		mitigation: 'Humbled: Keys retained inside enclave signer'
	},
	{
		icon: 'memory',
		indexLabel: 'Vulnerability 02',
		title: 'RAM Key Extraction',
		descriptionBeforeCode: 'Memory-scraping malware reads private scalars out of active RAM when ',
		codeToken: 'ssh-agent',
		descriptionAfterCode: ' unlocks them. Volatile host memory is inherently exposed.',
		codeAccentClass: 'text-secondary',
		mitigation: 'Humbled: Private key never exported to host'
	},
	{
		icon: 'visibility_off',
		indexLabel: 'Vulnerability 03',
		title: 'Silent Background Signing',
		descriptionBeforeCode:
			'Background scripts can invoke an unlocked SSH agent without human consent. Developers have zero physical visibility into what remote session is being authenticated.',
		codeToken: '',
		descriptionAfterCode: '',
		codeAccentClass: '',
		mitigation: 'Humbled: Visual Challenge + TOTP Consent'
	}
];

export const PIPELINE_STEPS: PipelineStep[] = [
	{
		step: '01',
		icon: 'terminal',
		title: 'Standard `ssh`',
		description:
			'Initiate any standard OpenSSH session or Git push. Stock OpenSSH resolves the agent over its native OS IPC socket or Named Pipe.',
		command: '$ ssh dev@bastion-01',
		commandTone: 'secondary'
	},
	{
		step: '02',
		icon: 'usb',
		title: 'BLE or USB-C Relay',
		description:
			'humbled-agent relays HMBL v1 frames directly over USB-C CDC-ACM or opens app.humbled.ideomind.org for Chrome Web Bluetooth -> ESP32 BLE.',
		command: 'HMBL v1 // BLE GATT + USB-C',
		commandTone: 'secondary'
	},
	{
		step: '03',
		icon: 'touch_app',
		title: '1P* Visual Challenge',
		description:
			'Payload digests bind to a TRNG-rotated 64-character quadrant challenge + RFC 6238 TOTP factor. Explicit human approval is required per sign.',
		command: '1P* ROTATED LEGEND [OK]',
		commandTone: 'primary'
	},
	{
		step: '04',
		icon: 'lock',
		title: 'Enclave Sign',
		description:
			'The Baochip Dabao enclave computes the single-use Ed25519 signature internally and emits only the public signature blob back to OpenSSH.',
		command: 'SIG_OUT <ssh-ed25519>',
		commandTone: 'primary'
	}
];

export const DIE_BLOCKS: DieBlock[] = [
	{
		id: 'rv32',
		gridTag: '01 // COMPUTE',
		shortName: 'RV32EC Core',
		summary: 'RISC-V target core running Xous OS microkernel',
		name: 'RV32EC Core Complex',
		tag: 'RISC-V TARGET SUBSYSTEM',
		status: 'HOSTED IPC VERIFIED / HW BRING-UP IN PROGRESS',
		title: 'RV32EC Core Complex',
		description:
			'Baochip-1x integrates a compact RISC-V RV32EC core running the capability-based pure-Rust Xous OS microkernel. Humbled currently validates Xous IPC signing via hosted simulation while physical Baochip-1x bring-up is in progress.',
		specs: [
			{ label: 'Target ISA:', value: 'RV32EC (Baochip-1x / Dabao)' },
			{ label: 'Microkernel:', value: 'Xous OS (Pure Rust IPC)', highlight: true },
			{ label: 'Current Validation:', value: 'Vex CPU simulator & BIO-sim traces' }
		]
	},
	{
		id: 'bio',
		gridTag: '02 // PROTOCOL',
		shortName: 'BIO Engine',
		summary: 'Bao-I/O co-processor for deterministic peripheral I/O',
		name: 'BIO Engine (Bao-I/O)',
		tag: 'DETERMINISTIC I/O EMULATOR',
		status: 'SIMULATOR TRACE VERIFIED',
		title: 'BIO Protocol Co-processor',
		description:
			'Designed by bunnie for the Dabao ecosystem, BIO is a dedicated state-machine co-processor for deterministic peripheral protocols. Verified in this repo against upstream bio-sim APB smoke and blink simulation traces.',
		specs: [
			{ label: 'Architecture:', value: 'Microcoded Finite State Machine' },
			{ label: 'Repo Evidence:', value: 'smoke-trace.fst & blink-trace.fst', highlight: true },
			{ label: 'Host Transport:', value: 'HMBL v1 Binary Framing' }
		]
	},
	{
		id: 'crypto',
		gridTag: '03 // SIGNING',
		shortName: 'Ed25519 Signer',
		summary: 'Constant-time Ed25519 & dual-factor verification',
		name: 'Ed25519 Signing Engine',
		tag: 'CRYPTOGRAPHIC SUBSYSTEM',
		status: 'RUST WORKSPACE TESTED (120/120)',
		title: 'Ed25519 & Constant-Time Dual-Factor Engine',
		description:
			'Isolated Ed25519 signing engine paired with constant-time challenge + RFC 6238 TOTP evaluation (`subtle::ConstantTimeEq`) and 2-second brute-force throttling.',
		specs: [
			{ label: 'Algorithm:', value: 'ssh-ed25519 (RFC 8032)', highlight: true },
			{ label: 'Dual-Factor Check:', value: 'Constant-time visual + TOTP' },
			{ label: 'Key Export Policy:', value: 'Blocked (SignerError::NotPermitted)' }
		]
	},
	{
		id: 'otp',
		gridTag: '04 // COUNTER',
		shortName: 'OWC Anti-Rollback',
		summary: 'Monotonic counter model rejecting state rollback',
		name: 'Monotonic OWC Model',
		tag: 'ANTI-ROLLBACK SUBSYSTEM',
		status: 'SIMULATOR MODEL VERIFIED',
		title: 'Monotonic One-Way Counter (DabaoOwc)',
		description:
			'Models strictly non-decreasing monotonic counters and disk-backed replay state (`replay_state.json`), rejecting flash-rollback or stale-token attempts with ROLLBACK_REJECTED.',
		specs: [
			{ label: 'Implementation:', value: 'DabaoOwc + replay_state.json', highlight: true },
			{ label: 'Rollback Guard:', value: 'Strict non-decreasing check' },
			{ label: 'Physical Fuse Target:', value: 'Baochip-1x OTP (In progress)' }
		]
	},
	{
		id: 'trng',
		gridTag: '05 // ENTROPY',
		shortName: 'DabaoTrng',
		summary: 'Ring-oscillator entropy model with SP 800-90B checks',
		name: 'DabaoTrng Health Monitor',
		tag: 'ENTROPY ENGINE',
		status: 'SP 800-90B RCT/APT SIMULATED',
		title: 'TRNG & NIST SP 800-90B Health Checks',
		description:
			'Models dual ring-oscillator entropy generation with continuous Repetition Count Test (RCT) and Adaptive Proportion Test (APT) health monitoring.',
		specs: [
			{ label: 'Health Checks:', value: 'NIST SP 800-90B RCT & APT', highlight: true },
			{ label: 'DPA Masking:', value: '16 chaff + 8 nuisance slots (DabaoRram)' },
			{ label: 'Physical Silicon:', value: 'Target Baochip-1x (In progress)' }
		]
	},
	{
		id: 'tamper',
		gridTag: '06 // DEFENSE',
		shortName: 'DabaoTamper',
		summary: 'Fail-closed key zeroization on tamper detection',
		name: 'Active Tamper Model',
		tag: 'FAIL-CLOSED DEFENSE MODEL',
		status: 'E2E TAMPER TEST VERIFIED',
		title: 'Tamper Zeroization & Fail-Closed Lockout',
		description:
			'Simulated tamper/glitch events immediately zero all active key slots (`0` remaining) and lock SSH signing fail-closed until explicit ResetEnclave reprovisioning.',
		specs: [
			{ label: 'Breach Action:', value: 'Zeroize active key slots (0 left)', highlight: true },
			{ label: 'Recovery Gate:', value: 'Explicit ResetEnclave required' },
			{ label: 'Physical Shield:', value: 'Target Baochip-1x hardware (In progress)' }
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
		event: 'HMBL_REQ_SIGN -> OK',
		meta: 'SIM',
		tone: 'primary'
	},
	{
		id: 't-2',
		timestamp: '14:21:48.82',
		event: 'CHAL_TOTP_PASS',
		meta: '#7492-AX',
		tone: 'surface'
	},
	{
		id: 't-3',
		timestamp: '14:19:02.14',
		event: 'DIR_SUBMIT_VALID',
		meta: 'SLOT_01',
		tone: 'secondary'
	},
	{
		id: 't-4',
		timestamp: '14:15:30.00',
		event: 'IPC_PIPE_READY',
		meta: 'HMBL_V1',
		tone: 'outline'
	}
];

export const FEATURES: FeatureCard[] = [
	{
		icon: 'key',
		title: 'Enclave-Held Keys',
		description:
			'Private keys stay isolated inside the signer enclave (`SignerError::NotPermitted` blocks export). Physical Baochip-1x OTP fuse storage is in progress.',
		footer: 'SSH-ED25519 // NON-EXPORTABLE'
	},
	{
		icon: 'layers',
		title: 'OpenSSH Drop-in (No Wrapper)',
		description:
			'Stock OpenSSH compatibility via native Named Pipes (Windows) and Unix domain sockets (Linux/macOS) without custom SSH shims.',
		footer: 'NATIVE IDENTITYAGENT IPC'
	},
	{
		icon: 'pin',
		title: 'Visual Challenge + Auto-TOTP',
		description:
			'Scrambled 64-character quadrant grid binds payload digests to human directional input plus automatic RFC 6238 coordinator TOTP.',
		footer: 'ZERO-KNOWLEDGE 1P / MULTI-P'
	},
	{
		icon: 'update',
		title: 'Anti-Rollback Counter',
		description:
			'Monotonic counter model (`DabaoOwc`) and disk-backed replay state reject stale tokens and rollback attempts fail-closed.',
		footer: 'MONOTONIC OWC MODEL'
	},
	{
		icon: 'shield',
		title: 'Fail-Closed Tamper Lock',
		description:
			'Simulated tamper events immediately zero active key slots and halt all signing until explicit enclave reprovisioning (`ResetEnclave`).',
		footer: 'ZEROIZATION MODEL VERIFIED'
	},
	{
		icon: 'query_stats',
		title: 'Browser BLE + WASM App',
		description:
			'Static app at app.humbled.ideomind.org pairs via Chrome Web Bluetooth to ESP32 BLE or runs the Rust enclave directly in WebAssembly.',
		footer: 'APP.HUMBLED.IDEOMIND.ORG'
	}
];

export const COMPATIBILITY_ROWS: CompatibilityRow[] = [
	{
		icon: 'terminal',
		iconTone: 'primary',
		platform: 'Linux',
		sublabel: 'Unix domain socket (/tmp/humbled-ssh-agent.sock)',
		mechanism: 'humbled-agent native OpenSSH agent + Ubuntu CI E2E',
		status: 'Supported'
	},
	{
		icon: 'window',
		iconTone: 'primary',
		platform: 'Windows',
		sublabel: 'Windows Named Pipe (\\\\.\\pipe\\humbled-ssh-agent)',
		mechanism: 'Native Named Pipe + icacls owner-only ACL + Windows CI E2E',
		status: 'Supported'
	},
	{
		icon: 'laptop_mac',
		iconTone: 'primary',
		platform: 'macOS',
		sublabel: 'POSIX Unix domain socket',
		mechanism: 'Rust build & test matrix verified in macOS CI (Homebrew Planned)',
		status: 'Supported'
	},
	{
		icon: 'code',
		iconTone: 'primary',
		platform: 'Rust Workspace (`humbled`)',
		sublabel: 'crates/protocol, services/signer, apps/agent, integration/xous',
		mechanism: '120 Rust workspace tests + clippy + cargo audit passing',
		status: 'Supported'
	},
	{
		icon: 'developer_board',
		iconTone: 'outline',
		platform: 'Physical Baochip-1x / Dabao',
		sublabel: 'On-silicon Xous signer + ESP32-WROOM-32 bridge',
		mechanism: 'Simulator & hosted IPC complete; physical board validation ongoing',
		status: 'In progress'
	},
	{
		icon: 'extension',
		iconTone: 'outline',
		platform: 'PKCS#11 & Go Module',
		sublabel: 'Enterprise HSM shim for Vault & Cosign',
		mechanism: 'Dynamic PKCS#11 provider library (.so / .dylib)',
		status: 'Planned'
	}
];

export const PRICING_TIERS: PricingTier[] = [
	{
		id: 'developer',
		tierLabel: 'OPEN SOURCE / DIY',
		badge: 'GPLv3',
		price: 'Free',
		unit: 'source & simulator',
		description:
			'For individual engineers and security researchers running the simulator or flashing their own Dabao boards.',
		features: [
			'Full GPLv3 Rust Workspace & Enclave Source',
			'Open-Source Native OpenSSH Agent Daemon',
			'Hosted Enclave & BIO/Vex Simulator Suites',
			'Open Schematics, Hardware Docs & Reprogrammable Slot 3'
		],
		ctaLabel: 'Request pilot hardware',
		tierHint: 'Developer / DIY'
	},
	{
		id: 'team',
		tierLabel: 'ENGINEERING TEAM',
		badge: 'PILOT BATCH',
		price: 'Contact Sales',
		unit: 'pilot allocation',
		description:
			'For infrastructure teams and platform groups evaluating hardware-enforced SSH workflows across teams.',
		features: [
			'Pilot Batch Baochip-1x / Dabao Evaluation Units',
			'Multi-Key & TOTP Enrollment Tooling',
			'Backup Key Policy Guidance',
			'Direct Engineering Feedback Channel'
		],
		ctaLabel: 'Contact sales',
		featured: true,
		tierHint: 'Engineering Team Pilot'
	},
	{
		id: 'enterprise',
		tierLabel: 'ENTERPRISE / CUSTOM',
		badge: 'CONTACT SALES',
		price: 'Contact Sales',
		unit: 'custom deployment',
		description:
			'For organizations buying chips in volume, building custom GPLv3 firmware forks, or integrating with bastion infrastructure.',
		features: [
			'Volume Hardware & Pilot Batch Allocation',
			'Custom Firmware / Fork Build Support (GPLv3)',
			'Custom OpenSSH / Bastion Integration Review',
			'Threat Model & Architecture Walkthrough',
			'Direct Contact with Project Maintainers'
		],
		ctaLabel: 'Contact sales',
		tierHint: 'Enterprise / Contact Sales'
	}
];

export const FAQ_ITEMS: FaqItem[] = [
	{
		question: 'What is Humbled’s current hardware and wireless status?',
		answer:
			'Humbled v1.1 supports stock OpenSSH IPC (Windows Named Pipe and POSIX Unix socket), 1P* rotating visual challenges + RFC 6238 TOTP, physical Baochip-1x / Dabao USB CDC-ACM signing, and Chrome Web Bluetooth BLE signing via the ESP32 GATT bridge at app.humbled.ideomind.org. The browser app also includes a Rust WebAssembly enclave sandbox for zero-install testing.'
	},
	{
		question: 'How does Humbled compare to FIDO2 tokens or software ssh-agent?',
		answer:
			'Stock software ssh-agent holds unlocked keys in host RAM and can sign silently. Humbled intercepts stock OpenSSH agent calls over native OS IPC and requires explicit Visual Challenge + RFC 6238 TOTP consent before the isolated enclave releases a single-use Ed25519 signature.'
	},
	{
		question: 'What happens if I lose a physical Humbled device?',
		answer:
			'Because private keys are never exported from the enclave, raw keys cannot be copied from a lost device. We recommend enrolling at least two separate keys in your authorized_keys or bastion configuration so one remains an offline emergency backup.'
	},
	{
		question: 'Does it require custom SSH binaries or proprietary drivers?',
		answer:
			'No custom SSH fork is required. Unmodified ssh, ssh.exe, ssh-add, and git connect directly via IdentityAgent (Unix domain socket on Linux/macOS or Named Pipe on Windows).'
	},
	{
		question: 'Is Humbled open source?',
		answer:
			'Yes. The entire Humbled stack is published under the GNU General Public License v3.0 (GPLv3). This means enterprises who buy our chips can fork the repository, build custom firmware, adapt the 1P* protocol to their compliance needs, and flash their own Baochip-1x / Dabao boards — with the guarantee that improvements flow back to the community. Dev chips remain reprogrammable via Slot 3 by design, so purchased silicon is never wasted.'
	},
	{
		question: 'When will pilot evaluation units ship?',
		answer:
			'Hardware pilot batches depend on physical Baochip-1x / Dabao silicon bring-up and validation. Submitting the early-access form registers your team for updates and pilot batch allocation.'
	}
];
