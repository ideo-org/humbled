import type { Direction } from '../types/protocol.js';

export type CardinalDirection = 'U' | 'D' | 'L' | 'R';
export const CARDINAL_DIRECTIONS: CardinalDirection[] = ['U', 'D', 'L', 'R'];

export interface ExtendedColorMeta {
	key: string;
	name: string;
	hex: string;
	textHex: string;
	shape: string;
}

/**
 * Color categories for progressive disclosure UX.
 * Users see VIBGYOR rainbow first, then can expand to full 16-hue palette.
 */
export const COLOR_CATEGORIES = {
	rainbow: {
		label: '🌈 Rainbow',
		description: 'Classic VIBGYOR spectrum',
		keys: ['red', 'orange', 'yellow', 'green', 'blue', 'indigo', 'purple']
	},
	dark: {
		label: '⬛ Dark',
		description: 'High contrast dark colors',
		keys: ['black', 'navy']
	},
	extended: {
		label: '🎨 Extended',
		description: 'Additional distinct hues',
		keys: ['teal', 'pink', 'coral', 'lime', 'sky', 'magenta']
	},
	cvdSafe: {
		label: '♿ Color Blind Safe',
		description: 'High-contrast CVD-friendly',
		keys: ['yellow', 'blue', 'teal', 'orange', 'black', 'navy', 'pink', 'coral', 'lime', 'sky']
	}
} as const;

export type ColorCategory = keyof typeof COLOR_CATEGORIES;

/**
 * High-contrast 16-hue 1P* visual color set tuned for crisp differentiation.
 * Each color has minimum 40pt perceptual distance from similar hues.
 * 
 * Design principles:
 * - No two colors should be confused under normal lighting
 * - Dark colors (black, navy) provide high contrast against light canvas
 * - Warm/cool balance for intuitive grouping
 * - Color-blind safe subset available in cvdSafe category
 *
 * Colors organized: rainbow (7) + dark high-contrast (2) + extended (7)
 */
export const ALL_VISUAL_COLORS: Record<string, ExtendedColorMeta> = {
	// VIBGYOR Rainbow (7 colors) - shown by default
	red: { key: 'red', name: 'Crimson', hex: '#DC2626', textHex: '#7F1D1D', shape: '■' },
	orange: { key: 'orange', name: 'Orange', hex: '#EA580C', textHex: '#7C2D12', shape: '⬢' },
	yellow: { key: 'yellow', name: 'Amber', hex: '#D97706', textHex: '#78350F', shape: '◆' },
	green: { key: 'green', name: 'Emerald', hex: '#059669', textHex: '#064E3B', shape: '▲' },
	blue: { key: 'blue', name: 'Cobalt', hex: '#2563EB', textHex: '#1E3A8A', shape: '●' },
	indigo: { key: 'indigo', name: 'Indigo', hex: '#4F46E5', textHex: '#312E81', shape: '✦' },
	purple: { key: 'purple', name: 'Violet', hex: '#9333EA', textHex: '#581C87', shape: '★' },
	// Dark High-Contrast (2 colors) - critical for accessibility
	black: { key: 'black', name: 'Obsidian', hex: '#1E1E1E', textHex: '#1E1E1E', shape: '▣' },
	navy: { key: 'navy', name: 'Navy', hex: '#1E3A5F', textHex: '#0F1E2F', shape: '◀' },
	// Extended hues (7 colors) - distinct from rainbow
	teal: { key: 'teal', name: 'Teal', hex: '#0D9488', textHex: '#134E4A', shape: '◈' },
	pink: { key: 'pink', name: 'Rose', hex: '#DB2777', textHex: '#831843', shape: '▼' },
	coral: { key: 'coral', name: 'Coral', hex: '#F97316', textHex: '#7C2D12', shape: '✖' },  // Shifted to distinct orange-pink
	lime: { key: 'lime', name: 'Lime', hex: '#65A30D', textHex: '#365314', shape: '✚' },
	sky: { key: 'sky', name: 'Sky', hex: '#0EA5E9', textHex: '#0C4A6E', shape: '◎' },  // Lighter blue, distinct from cobalt
	magenta: { key: 'magenta', name: 'Magenta', hex: '#C026D3', textHex: '#701A75', shape: '★' }
};

/** VIBGYOR rainbow keys - shown by default in onboarding */
export const RAINBOW_COLOR_KEYS: string[] = [...COLOR_CATEGORIES.rainbow.keys];

/** Extended color keys - shown when user expands palette */
export const EXTENDED_COLOR_KEYS: string[] = ['black', 'navy', ...COLOR_CATEGORIES.extended.keys];

export const ALL_COLOR_KEYS: string[] = Object.keys(ALL_VISUAL_COLORS);

const LEGACY_PALETTE_STORAGE_KEY = 'humbled_palette_colors_v1';
const LEGACY_ONBOARDING_STORAGE_KEY = 'humbled_onboarding_seal_v1';
// Stores ONLY the non-secret WASM write-once completion flag + public key metadata (zero palette/legend/passphrase).
const WASM_ONBOARDED_STORAGE_KEY = 'humbled_wasm_onboarded_v1';

function clampByte(n: number): number {
	return Math.max(0, Math.min(255, Math.round(n)));
}

export function normalizeHex(raw: string, fallback = '#2563EB'): string {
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

export function darkenHex(hex: string, factor = 0.45): string {
	const [r, g, b] = hexToRgb(hex);
	const dr = clampByte(r * (1 - factor));
	const dg = clampByte(g * (1 - factor));
	const db = clampByte(b * (1 - factor));
	return `#${[dr, dg, db].map((v) => v.toString(16).padStart(2, '0')).join('').toUpperCase()}`;
}

/**
 * Convert RGB values to hex color string.
 */
export function rgbToHex(r: number, g: number, b: number): string {
	return `#${[r, g, b].map((v) => clampByte(v).toString(16).padStart(2, '0')).join('').toUpperCase()}`;
}

/**
 * Get color keys filtered by category.
 */
export function getColorsByCategory(category: ColorCategory): string[] {
	return [...COLOR_CATEGORIES[category].keys];
}

/**
 * Get all color keys (rainbow + extended).
 */
export function getAllColorKeysOrdered(): string[] {
	return [...RAINBOW_COLOR_KEYS, ...EXTENDED_COLOR_KEYS];
}

export function pickRandomFourColors(): string[] {
	const pool = [...ALL_COLOR_KEYS];
	for (let i = pool.length - 1; i > 0; i--) {
		const j = Math.floor(Math.random() * (i + 1));
		[pool[i], pool[j]] = [pool[j], pool[i]];
	}
	return pool.slice(0, 4);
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

/**
 * Ephemeral in-memory-only store used strictly during one-time /onboarding before sealing.
 * NEVER persists the 1P* color choices or direction legend to localStorage or sessionStorage,
 * and wipes secret draft choices from memory immediately upon sealing into Baochip.
 */
class PaletteStore {
	// Dev mode defaults for easier testing; production requires explicit user selection
	private readonly DEV_DEFAULT_COLORS = ['yellow', 'green', 'blue', 'red'];
	private readonly DEV_DEFAULT_MAPPING: Record<CardinalDirection, string> = {
		U: 'yellow',
		D: 'green',
		R: 'blue',
		L: 'red'
	};

	selectedColors = $state<string[]>(import.meta.env.DEV ? ['yellow', 'green', 'blue', 'red'] : []);
	customColors = $state<ExtendedColorMeta[]>([]);
	private nextCustomIdx = 1;
	directionToColor = $state<Record<CardinalDirection, string>>(
		import.meta.env.DEV
			? { U: 'yellow', D: 'green', R: 'blue', L: 'red' }
			: { U: '', D: '', R: '', L: '' }
	);

	// Non-secret completion metadata (persisted in localStorage ONLY for WASM write-once lock; zero colors or legend)
	onboardingSeal = $state<OnboardingSealRecord | null>(null);
	wasmOnboarded = $state<boolean>(false);

	constructor() {
		// Scrub any legacy localStorage palette or onboarding secrets left by older builds
		if (typeof window !== 'undefined') {
			try {
				window.localStorage.removeItem(LEGACY_PALETTE_STORAGE_KEY);
				window.localStorage.removeItem(LEGACY_ONBOARDING_STORAGE_KEY);
				const wasmRaw = window.localStorage.getItem(WASM_ONBOARDED_STORAGE_KEY);
				if (wasmRaw) {
					const parsed = JSON.parse(wasmRaw) as Partial<OnboardingSealRecord>;
					if (parsed && parsed.sealed) {
						this.wasmOnboarded = true;
						this.onboardingSeal = {
							sealed: true,
							sealedAt: parsed.sealedAt || '',
							fingerprint: parsed.fingerprint || '',
							authorizedKeysLine: parsed.authorizedKeysLine || '',
							sshMinRounds: parsed.sshMinRounds ?? 2,
							decoyRoundsEnabled: parsed.decoyRoundsEnabled ?? true,
							roundTimeoutSecs: parsed.roundTimeoutSecs
						};
					}
				}
			} catch {
				// Ignore storage access errors
			}
		}
	}

	getColorMeta(colorKey: string): ExtendedColorMeta | undefined {
		return ALL_VISUAL_COLORS[colorKey] || this.customColors.find((c) => c.key === colorKey);
	}

	get hexMap(): Record<string, string> {
		const map: Record<string, string> = {};
		for (const k of ALL_COLOR_KEYS) {
			map[k] = ALL_VISUAL_COLORS[k].hex;
		}
		for (const c of this.customColors) {
			map[c.key] = c.hex;
		}
		return map;
	}

	getHex(colorKey: string): string {
		return this.getColorMeta(colorKey)?.hex || '#2563EB';
	}

	addCustomColor(name: string, hex: string): string {
		const id = this.nextCustomIdx++;
		const key = `custom_${id}`;
		const cleanHex = normalizeHex(hex, '#64748B');
		const cleanName = name.trim().slice(0, 24) || `Custom ${this.customColors.length + 1}`;
		this.customColors = [
			...this.customColors,
			{
				key,
				name: cleanName,
				hex: cleanHex,
				textHex: '#1E293B',
				shape: '●'
			}
		];
		if (!this.selectedColors.includes(key)) {
			this.toggleColorSelection(key);
		}
		return key;
	}

	get colorToDirection(): Record<string, Direction> {
		const map: Record<string, Direction> = {};
		for (const dir of CARDINAL_DIRECTIONS) {
			const colorKey = this.directionToColor[dir];
			if (colorKey) {
				map[colorKey] = dir;
			}
		}
		return map;
	}

	toggleColorSelection(colorKey: string) {
		if (!this.getColorMeta(colorKey)) return;
		if (this.selectedColors.includes(colorKey)) {
			// Replaceable: only remove if user will pick another; keep at least 1 or allow toggling down to <4 then picking
			this.selectedColors = this.selectedColors.filter((c) => c !== colorKey);
		} else if (this.selectedColors.length < 4) {
			this.selectedColors = [...this.selectedColors, colorKey];
		} else {
			// Rotate oldest selection out when picking a 5th color
			this.selectedColors = [...this.selectedColors.slice(1), colorKey];
		}
		this.reconcileDirectionMapping();
	}

	setSelectedFour(colors: string[]) {
		const unique = Array.from(new Set(colors.filter((c) => Boolean(this.getColorMeta(c))))).slice(
			0,
			4
		);
		this.selectedColors = unique;
		this.reconcileDirectionMapping();
	}

	private reconcileDirectionMapping() {
		const valid = this.selectedColors;
		if (valid.length < 4) return;
		const next: Partial<Record<CardinalDirection, string>> = {};
		const used = new Set<string>();
		for (const dir of CARDINAL_DIRECTIONS) {
			const current = this.directionToColor[dir];
			if (valid.includes(current) && !used.has(current)) {
				next[dir] = current;
				used.add(current);
			}
		}
		const remaining = valid.filter((c) => !used.has(c));
		let idx = 0;
		for (const dir of CARDINAL_DIRECTIONS) {
			if (!next[dir]) {
				next[dir] = remaining[idx++] ?? valid[0];
			}
		}
		this.directionToColor = next as Record<CardinalDirection, string>;
	}

	assignDirectionColor(dir: CardinalDirection, colorKey: string) {
		if (!this.selectedColors.includes(colorKey)) return;
		const previousColor = this.directionToColor[dir];
		const otherDir = CARDINAL_DIRECTIONS.find(
			(d) => d !== dir && this.directionToColor[d] === colorKey
		);
		const next = { ...this.directionToColor, [dir]: colorKey };
		if (otherDir && previousColor) {
			next[otherDir] = previousColor;
		}
		this.directionToColor = next;
	}

	shuffleDirectionMapping() {
		if (this.selectedColors.length !== 4) return;
		const shuffled = [...this.selectedColors];
		for (let i = shuffled.length - 1; i > 0; i--) {
			const j = Math.floor(Math.random() * (i + 1));
			[shuffled[i], shuffled[j]] = [shuffled[j], shuffled[i]];
		}
		this.directionToColor = {
			U: shuffled[0],
			D: shuffled[1],
			L: shuffled[2],
			R: shuffled[3]
		};
	}

	sealOnboarding(record: OnboardingSealRecord, options?: { persistWasm?: boolean }) {
		this.onboardingSeal = record;
		if (options?.persistWasm) {
			this.wasmOnboarded = true;
			if (typeof window !== 'undefined') {
				try {
					window.localStorage.setItem(
						WASM_ONBOARDED_STORAGE_KEY,
						JSON.stringify({
							sealed: true,
							sealedAt: record.sealedAt,
							fingerprint: record.fingerprint,
							authorizedKeysLine: record.authorizedKeysLine,
							sshMinRounds: record.sshMinRounds,
							decoyRoundsEnabled: record.decoyRoundsEnabled,
							roundTimeoutSecs: record.roundTimeoutSecs
						})
					);
				} catch {
					// Ignore storage access errors
				}
			}
		}
		this.wipeSecretDraft();
	}

	wipeSecretDraft() {
		this.selectedColors = import.meta.env.DEV ? this.DEV_DEFAULT_COLORS : [];
		this.customColors = [];
		this.directionToColor = import.meta.env.DEV
			? { ...this.DEV_DEFAULT_MAPPING }
			: { U: '', D: '', R: '', L: '' };
	}
}

export const paletteStore = new PaletteStore();
