import type { ColorBuckets } from '../types/protocol.js';

export type SlotKey = keyof ColorBuckets; // 'red' | 'green' | 'blue' | 'yellow'

export interface SlotColor {
	slot: SlotKey;
	name: string;
	hex: string;
	shape: string;
}

export interface PalettePreset {
	id: string;
	label: string;
	tag: string;
	colors: Record<SlotKey, { name: string; hex: string }>;
}

export interface ColorBlindnessAudit {
	normalMinDeltaE: number;
	protanopiaMinDeltaE: number;
	deuteranopiaMinDeltaE: number;
	tritanopiaMinDeltaE: number;
	minBgContrast: number;
	passesNormal: boolean;
	passesProtanopia: boolean;
	passesDeuteranopia: boolean;
	passesTritanopia: boolean;
	passesAll: boolean;
	scoreLabel: 'Accessible (All)' | 'Moderate Caution' | 'Low Distinction';
	warnings: string[];
}

export const SLOT_ORDER: SlotKey[] = ['yellow', 'green', 'blue', 'red'];

export const SLOT_SHAPES: Record<SlotKey, string> = {
	yellow: '◆',
	green: '▲',
	blue: '●',
	red: '■'
};

export interface ExtendedColorMeta {
	key: string;
	name: string;
	hex: string;
	shape: string;
}

export const ALL_VISUAL_COLORS: Record<string, ExtendedColorMeta> = {
	yellow: { key: 'yellow', name: 'Amber', hex: '#F59E0B', shape: '◆' },
	green: { key: 'green', name: 'Emerald', hex: '#10B981', shape: '▲' },
	blue: { key: 'blue', name: 'Cobalt', hex: '#3B82F6', shape: '●' },
	red: { key: 'red', name: 'Crimson', hex: '#EF4444', shape: '■' },
	purple: { key: 'purple', name: 'Violet', hex: '#A855F7', shape: '★' },
	orange: { key: 'orange', name: 'Orange', hex: '#F97316', shape: '⬢' },
	cyan: { key: 'cyan', name: 'Cyan', hex: '#06B6D4', shape: '◉' },
	pink: { key: 'pink', name: 'Rose', hex: '#EC4899', shape: '▼' },
	lime: { key: 'lime', name: 'Lime', hex: '#84CC16', shape: '✚' },
	indigo: { key: 'indigo', name: 'Indigo', hex: '#818CF8', shape: '✦' },
	teal: { key: 'teal', name: 'Teal', hex: '#14B8A6', shape: '◈' },
	coral: { key: 'coral', name: 'Coral', hex: '#FB7185', shape: '✖' }
};

export const PALETTE_PRESETS: PalettePreset[] = [
	{
		id: 'okabe-ito',
		label: 'Okabe-Ito Universal',
		tag: 'Colorblind Safe',
		colors: {
			yellow: { name: 'Saffron', hex: '#F0E442' },
			green: { name: 'Teal', hex: '#009E73' },
			blue: { name: 'Sky', hex: '#56B4E9' },
			red: { name: 'Vermilion', hex: '#D55E00' }
		}
	},
	{
		id: 'ibm-safe',
		label: 'IBM Accessible',
		tag: 'CVD Audited',
		colors: {
			yellow: { name: 'Marigold', hex: '#FFB000' },
			green: { name: 'Cerulean', hex: '#648FFF' },
			blue: { name: 'Magenta', hex: '#DC267F' },
			red: { name: 'Tangerine', hex: '#FE6100' }
		}
	},
	{
		id: 'tol-vibrant',
		label: 'Paul Tol Vibrant',
		tag: 'High Distinction',
		colors: {
			yellow: { name: 'Sand', hex: '#EE7733' },
			green: { name: 'Cyan-Teal', hex: '#009988' },
			blue: { name: 'Azure', hex: '#33BBEE' },
			red: { name: 'Berry', hex: '#EE3377' }
		}
	},
	{
		id: 'signal-classic',
		label: 'Classic Signal (RGBY)',
		tag: 'Default 1P*',
		colors: {
			yellow: { name: 'Amber', hex: '#F59E0B' },
			green: { name: 'Emerald', hex: '#10B981' },
			blue: { name: 'Cobalt', hex: '#3B82F6' },
			red: { name: 'Crimson', hex: '#EF4444' }
		}
	}
];

const PALETTE_STORAGE_KEY = 'humbled_palette_colors_v1';
const ONBOARDING_STORAGE_KEY = 'humbled_onboarding_seal_v1';

function clampByte(n: number): number {
	return Math.max(0, Math.min(255, Math.round(n)));
}

export function normalizeHex(raw: string, fallback = '#3B82F6'): string {
	const cleaned = raw.trim().toUpperCase();
	if (/^#[0-9A-F]{6}$/.test(cleaned)) return cleaned;
	if (/^[0-9A-F]{6}$/.test(cleaned)) return `#${cleaned}`;
	return fallback;
}

export function hexToRgb(hex: string): [number, number, number] {
	const norm = normalizeHex(hex);
	return [
		parseInt(norm.slice(1, 3), 16),
		parseInt(norm.slice(3, 5), 16),
		parseInt(norm.slice(5, 7), 16)
	];
}

export function hexToRgba(hex: string, alpha: number): string {
	const [r, g, b] = hexToRgb(hex);
	return `rgba(${r}, ${g}, ${b}, ${alpha})`;
}

export function mixWithWhite(hex: string, ratio = 0.42): string {
	const [r, g, b] = hexToRgb(hex);
	const mr = clampByte(r + (255 - r) * ratio);
	const mg = clampByte(g + (255 - g) * ratio);
	const mb = clampByte(b + (255 - b) * ratio);
	return `#${[mr, mg, mb].map((v) => v.toString(16).padStart(2, '0')).join('').toUpperCase()}`;
}

function srgbToLinear(c: number): number {
	const v = c / 255;
	return v <= 0.04045 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4);
}

function relativeLuminance(rgb: [number, number, number]): number {
	const [r, g, b] = rgb.map(srgbToLinear);
	return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

export function contrastRatioAgainstObsidian(hex: string): number {
	const lumColor = relativeLuminance(hexToRgb(hex));
	const lumBg = relativeLuminance([13, 15, 14]); // #0d0f0e
	const lighter = Math.max(lumColor, lumBg);
	const darker = Math.min(lumColor, lumBg);
	return (lighter + 0.05) / (darker + 0.05);
}

// Machado et al. (2009) severity 1.0 linear-RGB CVD simulation matrices
type CvdMode = 'normal' | 'protanopia' | 'deuteranopia' | 'tritanopia';

const CVD_MATRICES: Record<CvdMode, number[]> = {
	normal: [1, 0, 0, 0, 1, 0, 0, 0, 1],
	protanopia: [0.152286, 1.052583, -0.204868, 0.114503, 0.786281, 0.099216, -0.003882, -0.048116, 1.051998],
	deuteranopia: [0.367322, 0.860646, -0.227968, 0.280085, 0.672501, 0.047413, -0.01182, 0.04294, 0.968881],
	tritanopia: [1.255528, -0.076749, -0.178779, -0.078411, 0.930809, 0.147602, 0.004733, 0.691367, 0.3039]
};

export function simulateCvdHex(hex: string, mode: CvdMode): string {
	if (mode === 'normal') return normalizeHex(hex);
	const [r, g, b] = hexToRgb(hex).map(srgbToLinear);
	const m = CVD_MATRICES[mode];
	const linOut = [
		Math.max(0, Math.min(1, m[0] * r + m[1] * g + m[2] * b)),
		Math.max(0, Math.min(1, m[3] * r + m[4] * g + m[5] * b)),
		Math.max(0, Math.min(1, m[6] * r + m[7] * g + m[8] * b))
	];
	const srgb = linOut.map((c) => {
		const encoded = c <= 0.0031308 ? 12.92 * c : 1.055 * Math.pow(c, 1 / 2.4) - 0.055;
		return clampByte(encoded * 255);
	});
	return `#${srgb.map((v) => v.toString(16).padStart(2, '0')).join('').toUpperCase()}`;
}

function rgbToLab(rgb: [number, number, number]): [number, number, number] {
	const [r, g, b] = rgb.map(srgbToLinear);
	const x = (r * 0.4124 + g * 0.3576 + b * 0.1805) / 0.95047;
	const y = (r * 0.2126 + g * 0.7152 + b * 0.0722) / 1.0;
	const z = (r * 0.0193 + g * 0.1192 + b * 0.9505) / 1.08883;
	const f = (t: number) => (t > 0.008856 ? Math.cbrt(t) : 7.787 * t + 16 / 116);
	const fx = f(x);
	const fy = f(y);
	const fz = f(z);
	return [116 * fy - 16, 500 * (fx - fy), 200 * (fy - fz)];
}

function deltaE(hexA: string, hexB: string): number {
	const [l1, a1, b1] = rgbToLab(hexToRgb(hexA));
	const [l2, a2, b2] = rgbToLab(hexToRgb(hexB));
	return Math.sqrt((l1 - l2) ** 2 + (a1 - a2) ** 2 + (b1 - b2) ** 2);
}

function minPairwiseDeltaE(hexList: string[], mode: CvdMode): number {
	const sim = hexList.map((h) => simulateCvdHex(h, mode));
	let minDist = Infinity;
	for (let i = 0; i < sim.length; i++) {
		for (let j = i + 1; j < sim.length; j++) {
			minDist = Math.min(minDist, deltaE(sim[i], sim[j]));
		}
	}
	return Math.round(minDist);
}

export function auditColorBlindness(hexMap: Record<SlotKey, string>): ColorBlindnessAudit {
	const list = SLOT_ORDER.map((s) => hexMap[s]);
	const normalMinDeltaE = minPairwiseDeltaE(list, 'normal');
	const protanopiaMinDeltaE = minPairwiseDeltaE(list, 'protanopia');
	const deuteranopiaMinDeltaE = minPairwiseDeltaE(list, 'deuteranopia');
	const tritanopiaMinDeltaE = minPairwiseDeltaE(list, 'tritanopia');
	const minBgContrast = Math.min(...list.map(contrastRatioAgainstObsidian));

	const THRESHOLD_CVD = 18;
	const THRESHOLD_NORMAL = 28;
	const passesNormal = normalMinDeltaE >= THRESHOLD_NORMAL;
	const passesProtanopia = protanopiaMinDeltaE >= THRESHOLD_CVD;
	const passesDeuteranopia = deuteranopiaMinDeltaE >= THRESHOLD_CVD;
	const passesTritanopia = tritanopiaMinDeltaE >= THRESHOLD_CVD;

	const warnings: string[] = [];
	if (!passesNormal) warnings.push('Two swatches are visually similar in normal vision.');
	if (!passesProtanopia) warnings.push('Protanopia collision risk: two swatches converge.');
	if (!passesDeuteranopia) warnings.push('Deuteranopia collision risk: adjust green/red contrast.');
	if (!passesTritanopia) warnings.push('Tritanopia collision risk: adjust blue/yellow separation.');
	if (minBgContrast < 3.0) warnings.push('Low contrast against dark enclave canvas (#0d0f0e).');

	const passesAll =
		passesNormal && passesProtanopia && passesDeuteranopia && passesTritanopia && minBgContrast >= 3.0;
	const scoreLabel = passesAll
		? 'Accessible (All)'
		: passesNormal && minBgContrast >= 2.5
			? 'Moderate Caution'
			: 'Low Distinction';

	return {
		normalMinDeltaE,
		protanopiaMinDeltaE,
		deuteranopiaMinDeltaE,
		tritanopiaMinDeltaE,
		minBgContrast: Number(minBgContrast.toFixed(1)),
		passesNormal,
		passesProtanopia,
		passesDeuteranopia,
		passesTritanopia,
		passesAll,
		scoreLabel,
		warnings
	};
}

function hslToHex(h: number, s: number, l: number): string {
	const sat = s / 100;
	const lig = l / 100;
	const a = sat * Math.min(lig, 1 - lig);
	const f = (n: number) => {
		const k = (n + h / 30) % 12;
		const c = lig - a * Math.max(Math.min(k - 3, 9 - k, 1), -1);
		return Math.round(255 * c)
			.toString(16)
			.padStart(2, '0');
	};
	return `#${f(0)}${f(8)}${f(4)}`.toUpperCase();
}

function describeHue(hue: number): string {
	const h = ((hue % 360) + 360) % 360;
	if (h < 18 || h >= 342) return 'Ruby';
	if (h < 42) return 'Tangerine';
	if (h < 68) return 'Saffron';
	if (h < 145) return 'Emerald';
	if (h < 188) return 'Teal';
	if (h < 235) return 'Cobalt';
	if (h < 280) return 'Indigo';
	return 'Magenta';
}

export function generateParallelRandomPalettes(
	count = 4,
	requireColorblindSafe = true
): PalettePreset[] {
	const candidates: PalettePreset[] = [];
	let attempts = 0;

	while (candidates.length < count && attempts < 140) {
		attempts++;
		const baseHue = Math.floor(Math.random() * 360);
		// Spread 4 hues around color wheel with randomized lightness steps to stay distinguishable even for dichromats
		const offsets = [0, 72 + Math.floor(Math.random() * 28), 168 + Math.floor(Math.random() * 28), 255 + Math.floor(Math.random() * 28)];
		const lightnessBands = [74, 58, 66, 50];
		// Shuffle lightness assignments so parallel options explore varied dark/bright profiles
		for (let i = lightnessBands.length - 1; i > 0; i--) {
			const j = Math.floor(Math.random() * (i + 1));
			[lightnessBands[i], lightnessBands[j]] = [lightnessBands[j], lightnessBands[i]];
		}

		const hexMap = {} as Record<SlotKey, string>;
		const namedMap = {} as Record<SlotKey, { name: string; hex: string }>;
		SLOT_ORDER.forEach((slot, idx) => {
			const h = (baseHue + offsets[idx]) % 360;
			const s = 74 + Math.floor(Math.random() * 20);
			const l = lightnessBands[idx];
			const hex = hslToHex(h, s, l);
			hexMap[slot] = hex;
			namedMap[slot] = { name: describeHue(h), hex };
		});

		const audit = auditColorBlindness(hexMap);
		if (!requireColorblindSafe || audit.passesAll) {
			candidates.push({
				id: `rand-${attempts}-${candidates.length}`,
				label: `Option #${candidates.length + 1}`,
				tag: audit.passesAll ? 'CVD Verified' : `Contrast ${audit.minBgContrast}:1`,
				colors: namedMap
			});
		}
	}

	// Fallback if strict filter hit cap: fill remaining slots from curated safe presets
	let fallbackIdx = 0;
	while (candidates.length < count && fallbackIdx < PALETTE_PRESETS.length) {
		const p = PALETTE_PRESETS[fallbackIdx++];
		candidates.push({
			...p,
			id: `rand-safe-${fallbackIdx}`,
			label: `Safe Mix #${candidates.length + 1}`
		});
	}

	return candidates;
}

export interface OnboardingSealRecord {
	sealed: boolean;
	sealedAt: string;
	fingerprint: string;
	authorizedKeysLine: string;
	sshMinRounds: number;
	decoyRoundsEnabled: boolean;
	roundTimeoutSecs?: number;
}

class PaletteStore {
	slots = $state<Record<SlotKey, { name: string; hex: string }>>({
		yellow: { ...PALETTE_PRESETS[3].colors.yellow },
		green: { ...PALETTE_PRESETS[3].colors.green },
		blue: { ...PALETTE_PRESETS[3].colors.blue },
		red: { ...PALETTE_PRESETS[3].colors.red }
	});

	onboardingSeal = $state<OnboardingSealRecord | null>(null);

	constructor() {
		if (typeof window !== 'undefined') {
			try {
				const saved = window.localStorage.getItem(PALETTE_STORAGE_KEY);
				if (saved) {
					const parsed = JSON.parse(saved) as Partial<
						Record<SlotKey, { name?: string; hex?: string } | string>
					>;
					for (const slot of SLOT_ORDER) {
						const val = parsed[slot];
						if (typeof val === 'string') {
							this.slots[slot] = {
								name: this.slots[slot].name,
								hex: normalizeHex(val, this.slots[slot].hex)
							};
						} else if (val && typeof val === 'object' && val.hex) {
							this.slots[slot] = {
								name: val.name || this.slots[slot].name,
								hex: normalizeHex(val.hex, this.slots[slot].hex)
							};
						}
					}
				}
				const sealRaw = window.localStorage.getItem(ONBOARDING_STORAGE_KEY);
				if (sealRaw) {
					const parsedSeal = JSON.parse(sealRaw) as OnboardingSealRecord;
					if (parsedSeal && parsedSeal.sealed) {
						this.onboardingSeal = parsedSeal;
					}
				}
			} catch {
				// Ignore storage access errors
			}
		}
	}

	private persist() {
		if (typeof window !== 'undefined') {
			try {
				window.localStorage.setItem(PALETTE_STORAGE_KEY, JSON.stringify(this.slots));
			} catch {
				// Ignore storage access errors
			}
		}
	}

	get hexMap(): Record<SlotKey, string> {
		return {
			yellow: this.slots.yellow.hex,
			green: this.slots.green.hex,
			blue: this.slots.blue.hex,
			red: this.slots.red.hex
		};
	}

	get audit(): ColorBlindnessAudit {
		return auditColorBlindness(this.hexMap);
	}

	applyPreset(preset: PalettePreset) {
		this.slots = {
			yellow: { ...preset.colors.yellow },
			green: { ...preset.colors.green },
			blue: { ...preset.colors.blue },
			red: { ...preset.colors.red }
		};
		this.persist();
	}

	applyServerHexMap(serverColors?: Record<string, string> | null) {
		if (!serverColors) return;
		let changed = false;
		const next = { ...this.slots };
		for (const slot of SLOT_ORDER) {
			const raw = serverColors[slot];
			if (raw && /^#[0-9A-Fa-f]{6}$/.test(raw.trim())) {
				const hex = normalizeHex(raw);
				if (next[slot].hex !== hex) {
					next[slot] = { ...next[slot], hex };
					changed = true;
				}
			}
		}
		if (changed) {
			this.slots = next;
			this.persist();
		}
	}

	setSlotColor(slot: SlotKey, hex: string, name?: string) {
		const norm = normalizeHex(hex, this.slots[slot].hex);
		this.slots = {
			...this.slots,
			[slot]: {
				name: name || norm,
				hex: norm
			}
		};
		this.persist();
	}

	swapSlots(slotA: SlotKey, slotB: SlotKey) {
		if (slotA === slotB) return;
		this.slots = {
			...this.slots,
			[slotA]: { ...this.slots[slotB] },
			[slotB]: { ...this.slots[slotA] }
		};
		this.persist();
	}

	sealOnboarding(record: OnboardingSealRecord) {
		this.onboardingSeal = record;
		if (typeof window !== 'undefined') {
			try {
				window.localStorage.setItem(ONBOARDING_STORAGE_KEY, JSON.stringify(record));
			} catch {
				// Ignore storage access errors
			}
		}
	}

	clearOnboardingSeal() {
		this.onboardingSeal = null;
		if (typeof window !== 'undefined') {
			try {
				window.localStorage.removeItem(ONBOARDING_STORAGE_KEY);
			} catch {
				// Ignore storage access errors
			}
		}
	}
}

export const paletteStore = new PaletteStore();
