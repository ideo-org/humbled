<script lang="ts">
	import type { ColorBuckets, Direction } from '../types/protocol.js';
	import {
		ALL_VISUAL_COLORS,
		SLOT_ORDER,
		hexToRgba,
		mixWithWhite,
		paletteStore,
		type SlotKey
	} from '../stores/palette.svelte.js';
	import HumbledMark from './HumbledMark.svelte';

	interface Props {
		buckets: ColorBuckets;
		colorBuckets?: Record<string, string[]> | null;
		grid?: string | null;
		colors?: Record<string, string> | null;
		legend?: Record<string, Direction> | null;
		secretChar?: string | null;
	}

	let {
		buckets,
		colorBuckets = null,
		grid = null,
		colors = null,
		legend = null,
		secretChar = null
	}: Props = $props();

	type ViewMode = 'honeycomb' | 'radar' | 'orbital' | 'spiral' | 'matrix';

	let activeView = $state<ViewMode>('honeycomb');
	let searchInput = $state<string>('');
	let hoveredChar = $state<string | null>(null);
	let colorBlindModeRequested = $state<boolean>(false);

	const dirLabels: Record<Direction, { label: string; short: string; full: string }> = {
		U: { label: 'Up', short: 'UP (U)', full: 'Up (U / W / ↑)' },
		D: { label: 'Down', short: 'DOWN (D)', full: 'Down (D / S / ↓)' },
		R: { label: 'Right', short: 'RIGHT (R)', full: 'Right (R / D / →)' },
		L: { label: 'Left', short: 'LEFT (L)', full: 'Left (L / A / ←)' },
		S: { label: 'Skip', short: 'SKIP (S)', full: 'Skip (S / X)' }
	};

	const fallbackLegend: Record<string, Direction> = {
		yellow: 'U',
		green: 'D',
		blue: 'R',
		red: 'L'
	};

	// Active color -> direction mappings present in this round's rotated legend
	const activeLegend = $derived<Record<string, Direction>>(legend ? { ...legend } : fallbackLegend);

	const legendEntries = $derived.by(() => {
		const entries: Array<{ colorKey: string; dir: Direction }> = [];
		for (const [k, dir] of Object.entries(activeLegend)) {
			if (k === 'skip' || dir === 'S') continue;
			entries.push({ colorKey: k, dir });
		}
		return entries;
	});

	const unmappedColorCount = $derived(
		Math.max(0, Object.keys(ALL_VISUAL_COLORS).length - legendEntries.length)
	);

	const effectiveBuckets = $derived.by<Record<string, string[]>>(() => {
		if (colorBuckets && Object.keys(colorBuckets).length > 0) {
			return colorBuckets;
		}
		return {
			yellow: buckets.yellow || [],
			green: buckets.green || [],
			blue: buckets.blue || [],
			red: buckets.red || []
		};
	});

	const colorThemes = $derived.by(() => {
		const themes: Record<
			string,
			{ label: string; shape: string; accent: string; stroke: string; fill: string; fillHover: string; text: string }
		> = {};

		const allKeys = new Set<string>([
			...Object.keys(ALL_VISUAL_COLORS),
			...Object.keys(effectiveBuckets),
			...Object.keys(colors || {})
		]);

		for (const key of allKeys) {
			const isCoreSlot = (SLOT_ORDER as string[]).includes(key);
			const meta = ALL_VISUAL_COLORS[key];
			const slot = isCoreSlot ? paletteStore.slots[key as SlotKey] : null;
			const hex = (isCoreSlot && slot?.hex) || colors?.[key] || meta?.hex || '#94A3B8';
			const label = slot?.name || meta?.name || key.charAt(0).toUpperCase() + key.slice(1);
			const shape = meta?.shape || '●';

			themes[key] = {
				label,
				shape,
				accent: hex,
				stroke: hex,
				fill: hexToRgba(hex, 0.13),
				fillHover: hexToRgba(hex, 0.30),
				text: mixWithWhite(hex, 0.48)
			};
		}

		return themes;
	});

	const allItems = $derived.by(() => {
		const bucketsMap = effectiveBuckets;
		const charToColor = new Map<string, string>();

		for (const [colorKey, list] of Object.entries(bucketsMap)) {
			for (const ch of list || []) {
				charToColor.set(ch, colorKey);
			}
		}

		const orderedChars: string[] = [];
		const seen = new Set<string>();
		if (grid) {
			for (const ch of Array.from(grid)) {
				if (charToColor.has(ch) && !seen.has(ch)) {
					orderedChars.push(ch);
					seen.add(ch);
				}
			}
		}

		// Deterministic interleave fallback so no color bands cluster together when `grid` is omitted
		const lists = Object.values(bucketsMap);
		const maxLen = lists.reduce((m, l) => Math.max(m, l?.length || 0), 0);
		for (let i = 0; i < maxLen; i++) {
			for (const list of lists) {
				const ch = list?.[i];
				if (ch && !seen.has(ch)) {
					orderedChars.push(ch);
					seen.add(ch);
				}
			}
		}

		return orderedChars.map((char) => {
			const colorKey = charToColor.get(char) || 'yellow';
			const mappedDir = activeLegend[colorKey];
			const dir: Direction = mappedDir && mappedDir !== 'S' ? mappedDir : 'S';
			const label = dirLabels[dir]?.label ?? 'Skip';
			return {
				char,
				color: colorKey,
				direction: dir,
				label,
				inLegend: Boolean(mappedDir && mappedDir !== 'S')
			};
		});
	});

	const honeycombRows = $derived(
		Array.from({ length: Math.ceil(allItems.length / 8) }, (_, rowIdx) =>
			allItems.slice(rowIdx * 8, rowIdx * 8 + 8)
		)
	);

	const highlightedChar = $derived(
		(searchInput.trim() ? Array.from(searchInput.trim()).pop() : null) || secretChar || null
	);

	const highlightedInfo = $derived.by(() => {
		if (!highlightedChar) return null;
		const exact = allItems.find((item) => item.char === highlightedChar);
		if (exact) return exact;
		return (
			allItems.find(
				(item) =>
					item.char.toLowerCase() === highlightedChar.toLowerCase() ||
					item.char.toUpperCase() === highlightedChar.toUpperCase()
			) || null
		);
	});

	const hoveredInfo = $derived.by(() => {
		if (!hoveredChar) return null;
		return allItems.find((item) => item.char === hoveredChar) || null;
	});

	const SVG_FONT_STACK =
		"'JetBrains Mono', ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, 'Segoe UI Emoji', 'Noto Color Emoji', 'Apple Color Emoji', 'Segoe UI Symbol', 'Noto Sans CJK SC', 'PingFang SC', 'Microsoft YaHei', sans-serif";

	function isMatch(char: string) {
		if (!highlightedChar || !highlightedInfo) return false;
		return char === highlightedInfo.char;
	}
</script>

<div class="space-y-4">
	<div class="flex flex-col lg:flex-row lg:items-center justify-between gap-2.5 bg-surface-container-low border border-outline-variant/60 rounded-xl p-2.5 sm:px-3.5 shadow-xl">
		<div class="flex flex-wrap items-center gap-1" role="tablist" aria-label="Visual Display Layouts">
			{#each [
				{ id: 'honeycomb', glyph: '⬡', label: 'Honeycomb' },
				{ id: 'radar', glyph: '◴', label: 'Radar Dial' },
				{ id: 'orbital', glyph: '◉', label: 'Orbital' },
				{ id: 'spiral', glyph: '◎', label: 'Spiral' },
				{ id: 'matrix', glyph: '⊞', label: 'Matrix' }
			] as tab (tab.id)}
				<button
					type="button"
					class="px-2.5 py-1.5 rounded-lg text-[11px] sm:text-xs font-mono font-medium tracking-wide flex items-center gap-1.5 transition-all cursor-pointer select-none whitespace-nowrap
					{activeView === tab.id
						? 'bg-primary/15 text-primary border border-primary/40'
						: 'text-on-surface-variant hover:text-on-surface hover:bg-surface-container border border-transparent'}"
					onclick={() => (activeView = tab.id as ViewMode)}
					role="tab"
					aria-selected={activeView === tab.id}
				>
					<span class="text-sm">{tab.glyph}</span>
					<span>{tab.label}</span>
				</button>
			{/each}
		</div>

		<div class="relative flex items-center w-full lg:w-52 shrink-0">
			<svg class="absolute left-3 w-3.5 h-3.5 text-outline pointer-events-none" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
				<circle cx="11" cy="11" r="8"></circle>
				<line x1="21" y1="21" x2="16.65" y2="16.65"></line>
			</svg>
			<input
				type="text"
				placeholder="Pinpoint character..."
				bind:value={searchInput}
				maxlength={16}
				class="w-full pl-8 pr-7 py-1.5 bg-surface-container-lowest border border-outline-variant/60 focus:border-primary/50 rounded-lg text-xs font-mono text-on-surface placeholder:text-outline focus:outline-none transition-colors"
			/>
			{#if searchInput}
				<button
					type="button"
					onclick={() => (searchInput = '')}
					class="absolute right-2.5 text-outline hover:text-on-surface text-xs cursor-pointer"
					title="Clear filter"
				>
					×
				</button>
			{/if}
		</div>
	</div>

	<!-- 1P* Multi-Hue Ephemeral Legend Strip -->
	<div class="flex flex-wrap items-center justify-between gap-2 px-3.5 py-2.5 rounded-xl border border-outline-variant/60 bg-surface-container-low text-xs font-mono">
		<div class="flex items-center gap-2 text-[10px] uppercase tracking-wider text-on-surface-variant">
			<span class="h-1.5 w-1.5 rounded-full bg-primary"></span>
			<span>1P* Round Legend ({legendEntries.length} Active / 12 Grid Hues)</span>
		</div>
		<div class="flex flex-wrap items-center gap-2">
			{#each legendEntries as entry (entry.colorKey)}
				{@const theme = colorThemes[entry.colorKey] || colorThemes.yellow}
				<span
					class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-md border transition-colors text-on-surface"
					style="background-color: {theme.fill}; border-color: {hexToRgba(theme.stroke, 0.5)};"
				>
					<span class="text-xs leading-none" style="color: {theme.accent};">{theme.shape}</span>
					<span>{theme.label}</span>
					<span>→</span>
					<strong>{dirLabels[entry.dir].label} ({entry.dir})</strong>
				</span>
			{/each}
			<span class="inline-flex items-center gap-1 px-2.5 py-1 rounded-md border border-outline-variant/50 bg-surface-container text-on-surface-variant">
				Other {unmappedColorCount > 0 ? `${unmappedColorCount} hues` : 'colors'} or Absent → <strong class="text-on-surface">Skip (S)</strong>
			</span>
		</div>
	</div>

	<div class="flex flex-wrap items-center justify-between gap-2 px-3.5 py-2 rounded-xl border border-outline-variant/50 bg-surface-container-lowest text-xs font-mono">
		<label class="inline-flex items-center gap-2 cursor-pointer select-none text-on-surface-variant hover:text-on-surface">
			<input
				type="checkbox"
				bind:checked={colorBlindModeRequested}
				class="h-3.5 w-3.5 rounded border-outline-variant accent-primary cursor-pointer"
			/>
			<span>I am color blind</span>
		</label>
		{#if colorBlindModeRequested}
			<span class="px-2.5 py-0.5 rounded-full border border-primary/40 bg-primary/10 text-primary text-[11px] font-semibold">
				Coming soon — full 12-hue pattern &amp; shape accessibility override is in development.
			</span>
		{/if}
	</div>

	{#if highlightedInfo}
		{@const hTheme = colorThemes[highlightedInfo.color] || colorThemes.yellow}
		<div class="flex items-center justify-between px-4 py-2.5 rounded-lg border border-outline-variant/60 bg-surface-container-low">
			<div class="flex items-center gap-3">
				<div
					class="h-7 w-7 rounded flex items-center justify-center font-mono font-bold text-sm border"
					style="background-color: {hTheme.fillHover}; border-color: {hTheme.stroke}; color: {hTheme.accent};"
				>
					{highlightedInfo.char}
				</div>
				<div class="text-xs">
					<span class="text-on-surface-variant">Color:</span>
					<span class="font-bold uppercase ml-1" style="color: {hTheme.accent};">
						{hTheme.label}
					</span>
					{#if !highlightedInfo.inLegend}
						<span class="ml-1.5 text-[11px] font-mono text-on-surface-variant">(unmapped hue)</span>
					{/if}
				</div>
			</div>
			<div class="flex items-center gap-2 font-mono text-xs">
				<span class="text-outline">Direction:</span>
				<span class="px-2 py-0.5 rounded font-bold text-primary bg-primary/10 border border-primary/30">
					{highlightedInfo.label} ({highlightedInfo.direction})
				</span>
			</div>
		</div>
	{:else if highlightedChar}
		<div class="flex items-center justify-between px-4 py-2.5 rounded-lg border border-outline-variant/60 bg-surface-container-low">
			<div class="text-xs font-mono text-on-surface-variant">
				Located in <strong class="text-on-surface">Absent Decoy</strong> (character <strong class="text-on-surface">{highlightedChar}</strong> not present)
			</div>
			<div class="flex items-center gap-2 font-mono text-xs">
				<span class="text-outline">Direction:</span>
				<span class="px-2 py-0.5 rounded font-bold text-primary bg-primary/10 border border-primary/30">
					Skip (S)
				</span>
			</div>
		</div>
	{/if}

	<div class="relative overflow-hidden rounded-xl border border-outline-variant/60 bg-[#090b0a] text-[#e2e3e0] die-pattern p-3 sm:p-6 shadow-2xl min-h-[380px] sm:min-h-[450px] flex items-center justify-center">
		{#if activeView === 'honeycomb'}
			<div class="w-full flex flex-col items-center justify-center space-y-2 select-none py-1">
				<div class="text-[10px] uppercase font-mono tracking-[0.2em] text-outline mb-2 text-center">
					Multi-Hue Hex Lattice • 12 Visual Colors Interleaved
				</div>

				<div class="flex flex-col items-center mx-auto px-0.5 sm:px-4">
					{#each honeycombRows as row, rowIdx}
						<div
							class="flex items-center justify-center gap-[1.5px] sm:gap-[2px] {rowIdx > 0 ? '-mt-[7px] sm:-mt-[13px]' : ''} {rowIdx % 2 === 1 ? 'translate-x-[7.5px] sm:translate-x-[13.5px]' : '-translate-x-[7.5px] sm:-translate-x-[13.5px]'}"
						>
							{#each row as item}
								{@const matched = isMatch(item.char)}
								{@const theme = colorThemes[item.color] || colorThemes.yellow}

								<div
									class="relative group cursor-pointer transition-transform duration-200 shrink-0 w-[30px] h-[34px] sm:w-[54px] sm:h-[60px]"
									onmouseenter={() => (hoveredChar = item.char)}
									onmouseleave={() => (hoveredChar = null)}
									role="button"
									tabindex="0"
								>
									<svg viewBox="0 0 100 115" class="w-full h-full overflow-visible transition-all duration-200 {matched ? 'scale-125 z-30 filter drop-shadow-[0_0_12px_rgba(115,255,173,0.45)]' : 'hover:scale-115 hover:z-20'}">
										<polygon
											points="50,5 95,30 95,85 50,110 5,85 5,30"
											fill={matched ? theme.fillHover : theme.fill}
											stroke={matched ? '#73ffad' : theme.stroke}
											stroke-width={matched ? '4' : '1.8'}
											stroke-opacity={matched ? '1' : '0.68'}
											class="transition-colors duration-200"
										/>
										<text
											x="50"
											y="68"
											text-anchor="middle"
											font-size={item.char.length > 1 || (item.char.codePointAt(0) ?? 0) > 255 ? '32' : '40'}
											font-family={SVG_FONT_STACK}
											font-weight="bold"
											fill={matched ? '#ffffff' : theme.text}
											class="select-none pointer-events-none tracking-normal"
										>
											{item.char}
										</text>
									</svg>
								</div>
							{/each}
						</div>
					{/each}
				</div>
			</div>
		{:else if activeView === 'radar'}
			<div class="w-full flex flex-col items-center justify-center select-none py-2">
				<div class="text-[10px] uppercase font-mono tracking-[0.22em] text-outline mb-4">
					Radial Ring Lattice • Spatial-Decoupled 12-Hue Dispersion
				</div>

				<div class="relative w-[440px] h-[440px] max-w-full aspect-square rounded-full border border-outline-variant/60 bg-surface-container-lowest shadow-2xl flex items-center justify-center">
					<div class="absolute inset-4 rounded-full border border-outline-variant/30"></div>
					<div class="absolute inset-16 rounded-full border border-outline-variant/30"></div>
					<div class="absolute inset-28 rounded-full border border-outline-variant/40"></div>
					<div class="absolute inset-x-0 top-1/2 h-px bg-outline-variant/40"></div>
					<div class="absolute inset-y-0 left-1/2 w-px bg-outline-variant/40"></div>

					<div class="relative z-20 h-16 w-16 rounded-full border border-primary/35 bg-surface-container p-3 flex items-center justify-center shadow-2xl overflow-hidden text-primary">
						<HumbledMark variant="mark" class="h-full w-full" />
					</div>

					<svg viewBox="0 0 440 440" class="absolute inset-0 w-full h-full pointer-events-auto">
						{#each allItems as item, idx}
							{@const matched = isMatch(item.char)}
							{@const theme = colorThemes[item.color] || colorThemes.yellow}
							{@const ringBand = idx % 4}
							{@const ringRadius = 62 + ringBand * 42}
							{@const slotInRing = Math.floor(idx / 4)}
							{@const ringCapacity = Math.max(8, Math.ceil(allItems.length / 4))}
							{@const angle = (slotInRing / ringCapacity) * 2 * Math.PI + ringBand * 0.25}
							{@const cx = 220 + ringRadius * Math.cos(angle)}
							{@const cy = 220 + ringRadius * Math.sin(angle)}

							<g
								role="group"
								aria-label={item.char}
								tabindex="-1"
								class="cursor-pointer transition-all duration-150"
								onmouseenter={() => (hoveredChar = item.char)}
								onmouseleave={() => (hoveredChar = null)}
							>
								<circle
									cx={cx}
									cy={cy}
									r={matched ? '16' : '12'}
									fill={matched ? theme.fillHover : theme.fill}
									stroke={matched ? '#73ffad' : theme.stroke}
									stroke-width={matched ? '2.5' : '1.3'}
									stroke-opacity={matched ? '1' : '0.78'}
									class="transition-all duration-200"
								/>
								<text
									x={cx}
									y={cy + 4.5}
									text-anchor="middle"
									font-size={matched ? '14' : '11'}
									font-family={SVG_FONT_STACK}
									font-weight="bold"
									fill={matched ? '#ffffff' : theme.text}
									class="select-none pointer-events-none"
								>
									{item.char}
								</text>
							</g>
						{/each}
					</svg>
				</div>
			</div>
		{:else if activeView === 'orbital'}
			<div class="w-full flex flex-col items-center justify-center select-none py-2">
				<div class="text-[10px] uppercase font-mono tracking-[0.22em] text-outline mb-4">
					Concentric Orbital Rings
				</div>

				<div class="relative w-[440px] h-[440px] max-w-full aspect-square flex items-center justify-center">
					<div class="absolute w-[120px] h-[120px] rounded-full border border-outline-variant/25"></div>
					<div class="absolute w-[210px] h-[210px] rounded-full border border-outline-variant/25"></div>
					<div class="absolute w-[300px] h-[300px] rounded-full border border-outline-variant/25"></div>
					<div class="absolute w-[390px] h-[390px] rounded-full border border-outline-variant/25"></div>

					<div class="h-12 w-12 rounded-full bg-surface-container border border-primary/35 p-2.5 flex items-center justify-center shadow-lg overflow-hidden text-primary">
						<HumbledMark variant="mark" class="h-full w-full" />
					</div>

					<svg viewBox="0 0 440 440" class="absolute inset-0 w-full h-full pointer-events-auto">
						{#each allItems as item, idx}
							{@const matched = isMatch(item.char)}
							{@const theme = colorThemes[item.color] || colorThemes.yellow}
							{@const ringRadii = [60, 105, 150, 195]}
							{@const ringIdx = idx % 4}
							{@const radius = ringRadii[ringIdx]}
							{@const bucketIndex = Math.floor(idx / 4)}
							{@const ringCount = Math.max(8, Math.ceil(allItems.length / 4))}
							{@const angle = (bucketIndex / ringCount) * 2 * Math.PI - Math.PI / 2}
							{@const cx = 220 + radius * Math.cos(angle)}
							{@const cy = 220 + radius * Math.sin(angle)}

							<g
								role="group"
								aria-label={item.char}
								tabindex="-1"
								class="cursor-pointer"
								onmouseenter={() => (hoveredChar = item.char)}
								onmouseleave={() => (hoveredChar = null)}
							>
								<circle
									cx={cx}
									cy={cy}
									r={matched ? '14' : '10'}
									fill={matched ? theme.fillHover : theme.fill}
									stroke={matched ? '#73ffad' : theme.stroke}
									stroke-width={matched ? '2.5' : '1.3'}
									class="transition-all duration-200"
								/>
								<text
									x={cx}
									y={cy + 4}
									text-anchor="middle"
									font-size={matched ? '13' : '10'}
									font-family={SVG_FONT_STACK}
									font-weight="bold"
									fill={matched ? '#ffffff' : theme.text}
									class="select-none pointer-events-none"
								>
									{item.char}
								</text>
							</g>
						{/each}
					</svg>
				</div>
			</div>
		{:else if activeView === 'spiral'}
			<div class="w-full flex flex-col items-center justify-center select-none py-2">
				<div class="text-[10px] uppercase font-mono tracking-[0.22em] text-outline mb-4">
					Archimedean Trajectory Layout
				</div>

				<div class="relative w-[440px] h-[440px] max-w-full aspect-square flex items-center justify-center">
					<svg viewBox="0 0 440 440" class="w-full h-full pointer-events-auto">
						{#each allItems as item, idx}
							{@const matched = isMatch(item.char)}
							{@const theme = colorThemes[item.color] || colorThemes.yellow}
							{@const angle = idx * 0.44}
							{@const radius = 24 + 23 * Math.sqrt(idx)}
							{@const cx = 220 + radius * Math.cos(angle)}
							{@const cy = 220 + radius * Math.sin(angle)}

							<g
								role="group"
								aria-label={item.char}
								tabindex="-1"
								class="cursor-pointer"
								onmouseenter={() => (hoveredChar = item.char)}
								onmouseleave={() => (hoveredChar = null)}
							>
								<circle
									cx={cx}
									cy={cy}
									r={matched ? '15' : '11'}
									fill={matched ? theme.fillHover : theme.fill}
									stroke={matched ? '#73ffad' : theme.stroke}
									stroke-width={matched ? '2.5' : '1.3'}
									class="transition-all duration-200"
								/>
								<text
									x={cx}
									y={cy + 4.5}
									text-anchor="middle"
									font-size={matched ? '14' : '11'}
									font-family={SVG_FONT_STACK}
									font-weight="bold"
									fill={matched ? '#ffffff' : theme.text}
									class="select-none pointer-events-none"
								>
									{item.char}
								</text>
							</g>
						{/each}
					</svg>
				</div>
			</div>
		{:else if activeView === 'matrix'}
			<div class="w-full space-y-4 select-none">
				<div class="text-[10px] uppercase font-mono tracking-[0.22em] text-outline text-center">
					Unified 8×8 Mosaic Matrix • Zero Quadrant Clustering
				</div>

				<div class="max-w-lg mx-auto grid grid-cols-8 gap-2">
					{#each allItems as item}
						{@const matched = isMatch(item.char)}
						{@const theme = colorThemes[item.color] || colorThemes.yellow}
						<button
							type="button"
							class="h-10 sm:h-11 rounded-lg font-mono font-bold text-sm flex items-center justify-center transition-all duration-150 cursor-pointer select-none border
							{matched ? 'ring-2 ring-primary scale-110 shadow-lg z-10' : 'hover:scale-105'}"
							style="background-color: {matched ? theme.fillHover : theme.fill}; border-color: {matched ? '#73ffad' : theme.stroke}; color: {matched ? '#ffffff' : theme.text};"
							onmouseenter={() => (hoveredChar = item.char)}
							onmouseleave={() => (hoveredChar = null)}
						>
							{item.char}
						</button>
					{/each}
				</div>
			</div>
		{/if}
	</div>

	{#if hoveredInfo}
		{@const hTheme = colorThemes[hoveredInfo.color] || colorThemes.yellow}
		<div class="flex items-center justify-between px-4 py-2 rounded-lg bg-surface-container-low border border-outline-variant/60 text-xs font-mono">
			<div class="flex items-center gap-2.5">
				<span class="text-outline">Character:</span>
				<span class="text-on-surface font-bold text-sm px-2 py-0.5 rounded bg-surface-container border border-outline-variant/60">{hoveredInfo.char}</span>
				<span class="text-outline">Unicode: <span class="text-on-surface-variant">U+{hoveredInfo.char.charCodeAt(0).toString(16).toUpperCase().padStart(4, '0')}</span></span>
			</div>
			<div class="flex items-center gap-2">
				<span class="text-outline">Route:</span>
				<span class="font-bold uppercase" style="color: {hTheme.accent};">
					{hTheme.label} → {hoveredInfo.label} ({hoveredInfo.direction})
				</span>
			</div>
		</div>
	{/if}
</div>
