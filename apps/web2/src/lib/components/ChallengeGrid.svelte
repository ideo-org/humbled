<script lang="ts">
	import type { ColorBuckets, Direction } from '../types/protocol.js';
	import {
		SLOT_ORDER,
		SLOT_SHAPES,
		hexToRgba,
		mixWithWhite,
		paletteStore
	} from '../stores/palette.svelte.js';
	import logo from '#lib/assets/logo.png';

	interface Props {
		buckets: ColorBuckets;
		legend?: Record<string, Direction> | null;
		secretChar?: string | null;
	}

	let { buckets, legend = null, secretChar = null }: Props = $props();

	type ViewMode = 'honeycomb' | 'radar' | 'orbital' | 'spiral' | 'matrix';

	let activeView = $state<ViewMode>('honeycomb');
	let searchInput = $state<string>('');
	let hoveredChar = $state<string | null>(null);

	const dirLabels: Record<Direction, { label: string; short: string; full: string }> = {
		U: { label: 'Up', short: 'UP (U)', full: 'Up (U / W / ↑)' },
		D: { label: 'Down', short: 'DOWN (D)', full: 'Down (D / S / ↓)' },
		R: { label: 'Right', short: 'RIGHT (R)', full: 'Right (R / D / →)' },
		L: { label: 'Left', short: 'LEFT (L)', full: 'Left (L / A / ←)' },
		S: { label: 'Skip', short: 'SKIP (S)', full: 'Skip (S / X)' }
	};

	// 1P* Dynamic Per-Round Legend: never hardcode color -> direction bijections
	const activeLegend = $derived<Record<keyof ColorBuckets, Direction>>({
		yellow: legend?.yellow ?? 'U',
		green: legend?.green ?? 'D',
		blue: legend?.blue ?? 'R',
		red: legend?.red ?? 'L'
	});

	const allItems = $derived.by(() => {
		const items: { char: string; color: keyof ColorBuckets; direction: Direction; label: string }[] = [];
		const colorKeys: (keyof ColorBuckets)[] = ['yellow', 'green', 'blue', 'red'];

		for (const key of colorKeys) {
			const dir = activeLegend[key];
			const label = dirLabels[dir]?.label ?? 'Skip';
			const list = buckets[key] || [];
			for (const c of list) {
				items.push({ char: c, color: key, direction: dir, label });
			}
		}
		return items;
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

	const colorThemes = $derived.by(() => {
		const buildSlot = (slotKey: keyof ColorBuckets) => {
			const slot = paletteStore.slots[slotKey];
			const hex = slot.hex;
			return {
				label: slot.name,
				shape: SLOT_SHAPES[slotKey],
				accent: hex,
				stroke: hex,
				fill: hexToRgba(hex, 0.11),
				fillHover: hexToRgba(hex, 0.28),
				text: mixWithWhite(hex, 0.45)
			};
		};
		return {
			red: buildSlot('red'),
			green: buildSlot('green'),
			blue: buildSlot('blue'),
			yellow: buildSlot('yellow')
		};
	});

	const SVG_FONT_STACK =
		"'JetBrains Mono', ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, 'Segoe UI Emoji', 'Noto Color Emoji', 'Apple Color Emoji', 'Segoe UI Symbol', 'Noto Sans CJK SC', 'PingFang SC', 'Microsoft YaHei', sans-serif";

	function isMatch(char: string) {
		if (!highlightedChar || !highlightedInfo) return false;
		return char === highlightedInfo.char;
	}
</script>

<div class="space-y-4">
	<div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3 bg-surface-container-low border border-outline-variant/60 rounded-xl p-2.5 sm:px-4 shadow-xl">
		<div class="flex items-center gap-1 overflow-x-auto pb-1 sm:pb-0" role="tablist" aria-label="Visual Display Layouts">
			{#each [
				{ id: 'honeycomb', glyph: '⬡', label: 'Honeycomb' },
				{ id: 'radar', glyph: '◴', label: 'Radar Dial' },
				{ id: 'orbital', glyph: '◉', label: 'Orbital' },
				{ id: 'spiral', glyph: '◎', label: 'Spiral' },
				{ id: 'matrix', glyph: '⊞', label: 'Matrix' }
			] as tab (tab.id)}
				<button
					type="button"
					class="px-3 py-1.5 rounded-lg text-xs font-mono font-medium tracking-wide flex items-center gap-1.5 transition-all cursor-pointer select-none whitespace-nowrap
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

		<div class="relative flex items-center min-w-[200px]">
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

	<!-- 1P* Per-Round Ephemeral Legend Strip -->
	<div class="flex flex-wrap items-center justify-between gap-2 px-3.5 py-2.5 rounded-xl border border-outline-variant/60 bg-surface-container-low text-xs font-mono">
		<div class="flex items-center gap-2 text-[10px] uppercase tracking-wider text-on-surface-variant">
			<span class="h-1.5 w-1.5 rounded-full bg-primary"></span>
			<span>1P* Round Legend (Rotated)</span>
		</div>
		<div class="flex flex-wrap items-center gap-2">
			{#each SLOT_ORDER as colorKey}
				{@const theme = colorThemes[colorKey]}
				{@const dir = activeLegend[colorKey]}
				<span
					class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-md border transition-colors"
					style="background-color: {theme.fill}; border-color: {hexToRgba(theme.stroke, 0.4)}; color: {theme.text};"
				>
					<span class="text-[10px]" style="color: {theme.accent};">{theme.shape}</span>
					<span class="h-2 w-2 rounded-full" style="background-color: {theme.accent};"></span>
					<span>{theme.label}</span>
					<span class="text-on-surface">→</span>
					<strong class="text-on-surface">{dirLabels[dir].label} ({dir})</strong>
				</span>
			{/each}
			<span class="inline-flex items-center gap-1 px-2 py-1 rounded-md border border-outline-variant/50 bg-surface-container text-on-surface-variant">
				Absent → <strong class="text-on-surface">Skip (S)</strong>
			</span>
		</div>
	</div>

	{#if highlightedInfo}
		<div class="flex items-center justify-between px-4 py-2.5 rounded-lg border border-outline-variant/60 bg-surface-container-low">
			<div class="flex items-center gap-3">
				<div
					class="h-7 w-7 rounded flex items-center justify-center font-mono font-bold text-sm border"
					style="background-color: {colorThemes[highlightedInfo.color].fillHover}; border-color: {colorThemes[highlightedInfo.color].stroke}; color: {colorThemes[highlightedInfo.color].accent};"
				>
					{highlightedInfo.char}
				</div>
				<div class="text-xs">
					<span class="text-on-surface-variant">Located in</span>
					<span class="font-bold uppercase ml-1" style="color: {colorThemes[highlightedInfo.color].accent};">
						{colorThemes[highlightedInfo.color].label} Bucket
					</span>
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
				Located in <strong class="text-on-surface">Decoy / Absent</strong> (character <strong class="text-on-surface">{highlightedChar}</strong> not present)
			</div>
			<div class="flex items-center gap-2 font-mono text-xs">
				<span class="text-outline">Direction:</span>
				<span class="px-2 py-0.5 rounded font-bold text-primary bg-primary/10 border border-primary/30">
					Skip (S)
				</span>
			</div>
		</div>
	{/if}

	<div class="relative overflow-hidden rounded-xl border border-outline-variant/60 bg-[#090b0a] text-[#e2e3e0] die-pattern p-5 sm:p-7 shadow-2xl min-h-[450px] flex items-center justify-center">
		{#if activeView === 'honeycomb'}
			<div class="w-full flex flex-col items-center justify-center space-y-2 select-none overflow-x-auto py-1">
				<div class="text-[10px] uppercase font-mono tracking-[0.22em] text-outline mb-2">
					Hexagonal Lattice • 64-Character 1P* Array
				</div>

				<div class="flex flex-col items-center mx-auto px-4">
					{#each honeycombRows as row, rowIdx}
						<div
							class="flex items-center justify-center gap-[2px] {rowIdx % 2 === 1 ? 'translate-x-[27px]' : ''}"
							style="margin-top: {rowIdx > 0 ? '-13px' : '0'};"
						>
							{#each row as item}
								{@const matched = isMatch(item.char)}
								{@const theme = colorThemes[item.color]}

								<div
									class="relative group cursor-pointer transition-transform duration-200 shrink-0"
									style="width: 54px; height: 60px;"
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
											stroke-opacity={matched ? '1' : '0.6'}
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
					Radial Quadrant Compass • Dynamic Round Legend
				</div>

				<div class="relative w-[440px] h-[440px] max-w-full aspect-square rounded-full border border-outline-variant/60 bg-surface-container-lowest shadow-2xl flex items-center justify-center">
					<div class="absolute inset-4 rounded-full border border-outline-variant/30"></div>
					<div class="absolute inset-16 rounded-full border border-outline-variant/30"></div>
					<div class="absolute inset-28 rounded-full border border-outline-variant/40"></div>
					<div class="absolute inset-x-0 top-1/2 h-px bg-outline-variant/40"></div>
					<div class="absolute inset-y-0 left-1/2 w-px bg-outline-variant/40"></div>

					<span class="absolute top-4 left-6 text-[10px] font-mono font-bold tracking-wider" style="color: {colorThemes.red.accent};">{dirLabels[activeLegend.red].short}</span>
					<span class="absolute top-4 right-6 text-[10px] font-mono font-bold tracking-wider" style="color: {colorThemes.yellow.accent};">{dirLabels[activeLegend.yellow].short}</span>
					<span class="absolute bottom-4 left-6 text-[10px] font-mono font-bold tracking-wider" style="color: {colorThemes.blue.accent};">{dirLabels[activeLegend.blue].short}</span>
					<span class="absolute bottom-4 right-6 text-[10px] font-mono font-bold tracking-wider" style="color: {colorThemes.green.accent};">{dirLabels[activeLegend.green].short}</span>

					<div class="relative z-20 h-16 w-16 rounded-full border border-primary/30 bg-surface-container p-2.5 flex items-center justify-center shadow-2xl overflow-hidden">
						<img src={logo} alt="Humbled Core" class="h-full w-full object-contain brightness-125" />
					</div>

					<svg viewBox="0 0 440 440" class="absolute inset-0 w-full h-full pointer-events-auto">
						{#each allItems as item, idx}
							{@const matched = isMatch(item.char)}
							{@const theme = colorThemes[item.color]}
							{@const quadBase = item.color === 'red' ? Math.PI : item.color === 'yellow' ? 1.5 * Math.PI : item.color === 'blue' ? 0.5 * Math.PI : 0}
							{@const bucketIndex = idx % 16}
							{@const ringRadius = 75 + (bucketIndex % 4) * 34}
							{@const angleOffset = 0.18 + Math.floor(bucketIndex / 4) * 0.32}
							{@const angle = quadBase + angleOffset}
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
									stroke-width={matched ? '2.5' : '1.2'}
									stroke-opacity={matched ? '1' : '0.7'}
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
					<div class="absolute w-[120px] h-[120px] rounded-full border" style="border-color: {hexToRgba(colorThemes.red.stroke, 0.25)};"></div>
					<div class="absolute w-[210px] h-[210px] rounded-full border" style="border-color: {hexToRgba(colorThemes.blue.stroke, 0.25)};"></div>
					<div class="absolute w-[300px] h-[300px] rounded-full border" style="border-color: {hexToRgba(colorThemes.green.stroke, 0.25)};"></div>
					<div class="absolute w-[390px] h-[390px] rounded-full border" style="border-color: {hexToRgba(colorThemes.yellow.stroke, 0.25)};"></div>

					<div class="h-12 w-12 rounded-full bg-surface-container border border-primary/30 p-2 flex items-center justify-center shadow-lg overflow-hidden">
						<img src={logo} alt="Humbled Core" class="h-full w-full object-contain brightness-125" />
					</div>

					<svg viewBox="0 0 440 440" class="absolute inset-0 w-full h-full pointer-events-auto">
						{#each allItems as item, idx}
							{@const matched = isMatch(item.char)}
							{@const theme = colorThemes[item.color]}
							{@const ringRadii = { red: 60, blue: 105, green: 150, yellow: 195 }}
							{@const radius = ringRadii[item.color]}
							{@const bucketIndex = idx % 16}
							{@const angle = (bucketIndex / 16) * 2 * Math.PI - Math.PI / 2}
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
									stroke-width={matched ? '2.5' : '1.2'}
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
							{@const theme = colorThemes[item.color]}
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
									stroke-width={matched ? '2.5' : '1.2'}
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
					Quadrant Matrix Division • Dynamic Round Mapping
				</div>

				<div class="grid grid-cols-1 sm:grid-cols-2 gap-3.5">
					{#each SLOT_ORDER as key}
						{@const theme = colorThemes[key]}
						{@const chars = buckets[key] || []}
						{@const dir = activeLegend[key]}

						<div class="rounded-lg border bg-surface-container-low p-3.5 shadow-md" style="border-color: {hexToRgba(theme.stroke, 0.35)};">
							<div class="flex items-center justify-between mb-3 border-b border-outline-variant/40 pb-2">
								<div class="flex items-center gap-2">
									<span class="text-xs" style="color: {theme.accent};">{theme.shape}</span>
									<div class="h-2 w-2 rounded-full" style="background-color: {theme.accent};"></div>
									<span class="font-mono text-xs font-bold uppercase tracking-wider text-on-surface">
										{theme.label}
									</span>
								</div>
								<span
									class="text-[10px] font-mono px-2 py-0.5 rounded border font-bold"
									style="background-color: {theme.fill}; border-color: {hexToRgba(theme.stroke, 0.4)}; color: {theme.text};"
								>
									{dirLabels[dir].full}
								</span>
							</div>

							<div class="grid grid-cols-8 gap-1.5">
								{#each chars as char}
									{@const matched = isMatch(char)}
									<button
										type="button"
										class="h-8 w-8 rounded font-mono font-bold text-xs flex items-center justify-center transition-all duration-150 cursor-pointer select-none
										{matched
											? 'bg-primary text-on-primary ring-2 ring-primary scale-110 shadow-lg z-10'
											: 'bg-surface-container-lowest hover:bg-surface-container-high text-on-surface border border-outline-variant/40 hover:border-primary/40'}"
										onmouseenter={() => (hoveredChar = char)}
										onmouseleave={() => (hoveredChar = null)}
									>
										{char}
									</button>
								{/each}
							</div>
						</div>
					{/each}
				</div>
			</div>
		{/if}
	</div>

	{#if hoveredInfo}
		<div class="flex items-center justify-between px-4 py-2 rounded-lg bg-surface-container-low border border-outline-variant/60 text-xs font-mono">
			<div class="flex items-center gap-2.5">
				<span class="text-outline">Character:</span>
				<span class="text-on-surface font-bold text-sm px-2 py-0.5 rounded bg-surface-container border border-outline-variant/60">{hoveredInfo.char}</span>
				<span class="text-outline">Unicode: <span class="text-on-surface-variant">U+{hoveredInfo.char.charCodeAt(0).toString(16).toUpperCase().padStart(4, '0')}</span></span>
			</div>
			<div class="flex items-center gap-2">
				<span class="text-outline">Route:</span>
				<span class="font-bold uppercase" style="color: {colorThemes[hoveredInfo.color].accent};">
					{colorThemes[hoveredInfo.color].label} → {hoveredInfo.label} ({hoveredInfo.direction})
				</span>
			</div>
		</div>
	{/if}
</div>
