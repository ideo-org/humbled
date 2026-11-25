<script lang="ts">
	import type { ColorBuckets, Direction } from '../types/protocol.js';
	import logo from '#lib/assets/logo.png';

	interface Props {
		buckets: ColorBuckets;
		secretChar?: string | null;
	}

	let { buckets, secretChar = null }: Props = $props();

	type ViewMode = 'honeycomb' | 'radar' | 'orbital' | 'spiral' | 'matrix';

	let activeView = $state<ViewMode>('honeycomb');
	let searchInput = $state<string>('');
	let hoveredChar = $state<string | null>(null);

	// Normalize all characters into an ordered list with bucket metadata
	const allItems = $derived.by(() => {
		const items: { char: string; color: keyof ColorBuckets; direction: Direction; label: string }[] = [];
		const mapping: { key: keyof ColorBuckets; dir: Direction; label: string }[] = [
			{ key: 'yellow', dir: 'U', label: 'Up' },
			{ key: 'green', dir: 'D', label: 'Down' },
			{ key: 'blue', dir: 'R', label: 'Right' },
			{ key: 'red', dir: 'L', label: 'Left' }
		];

		for (const m of mapping) {
			const list = buckets[m.key] || [];
			for (const c of list) {
				items.push({ char: c, color: m.key, direction: m.dir, label: m.label });
			}
		}
		return items;
	});

	// Find active highlight char (search takes precedence, then secretChar)
	const highlightedChar = $derived(
		(searchInput.trim() ? Array.from(searchInput.trim()).pop() : null) || secretChar || null
	);

	// Get info for the highlighted character
	const highlightedInfo = $derived.by(() => {
		if (!highlightedChar) return null;
		return (
			allItems.find(
				(item) =>
					item.char === highlightedChar ||
					item.char.toLowerCase() === highlightedChar.toLowerCase() ||
					item.char.toUpperCase() === highlightedChar.toUpperCase()
			) || null
		);
	});

	// Get info for the currently hovered character
	const hoveredInfo = $derived.by(() => {
		if (!hoveredChar) return null;
		return allItems.find((item) => item.char === hoveredChar) || null;
	});

	// Luxury color themes for the 4 hardware buckets
	const colorThemes = {
		red: {
			label: 'Crimson',
			dir: 'L',
			dirName: 'Left (L / A / ←)',
			accent: '#f87171',
			border: 'border-red-500/30',
			borderActive: 'border-red-400',
			bg: 'bg-red-950/20',
			bgSolid: '#450a0a',
			glow: 'shadow-red-500/20',
			badge: 'bg-red-500/10 text-red-300 border-red-500/30',
			stroke: '#ef4444',
			fill: 'rgba(239, 68, 68, 0.08)',
			fillHover: 'rgba(239, 68, 68, 0.25)',
			text: '#fca5a5'
		},
		green: {
			label: 'Emerald',
			dir: 'D',
			dirName: 'Down (D / S / ↓)',
			accent: '#34d399',
			border: 'border-emerald-500/30',
			borderActive: 'border-emerald-400',
			bg: 'bg-emerald-950/20',
			bgSolid: '#064e3b',
			glow: 'shadow-emerald-500/20',
			badge: 'bg-emerald-500/10 text-emerald-300 border-emerald-500/30',
			stroke: '#10b981',
			fill: 'rgba(16, 185, 129, 0.08)',
			fillHover: 'rgba(16, 185, 129, 0.25)',
			text: '#6ee7b7'
		},
		blue: {
			label: 'Cobalt',
			dir: 'R',
			dirName: 'Right (R / D / →)',
			accent: '#38bdf8',
			border: 'border-sky-500/30',
			borderActive: 'border-sky-400',
			bg: 'bg-sky-950/20',
			bgSolid: '#082f49',
			glow: 'shadow-sky-500/20',
			badge: 'bg-sky-500/10 text-sky-300 border-sky-500/30',
			stroke: '#0284c7',
			fill: 'rgba(2, 132, 199, 0.08)',
			fillHover: 'rgba(2, 132, 199, 0.25)',
			text: '#7dd3fc'
		},
		yellow: {
			label: 'Champagne',
			dir: 'U',
			dirName: 'Up (U / W / ↑)',
			accent: '#fbbf24',
			border: 'border-amber-500/30',
			borderActive: 'border-amber-400',
			bg: 'bg-amber-950/20',
			bgSolid: '#451a03',
			glow: 'shadow-amber-500/20',
			badge: 'bg-amber-500/10 text-amber-300 border-amber-500/30',
			stroke: '#d97706',
			fill: 'rgba(217, 119, 6, 0.08)',
			fillHover: 'rgba(217, 119, 6, 0.25)',
			text: '#fde68a'
		}
	} as const;

	const SVG_FONT_STACK =
		"'JetBrains Mono', ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, 'Segoe UI Emoji', 'Noto Color Emoji', 'Apple Color Emoji', 'Segoe UI Symbol', 'Noto Sans CJK SC', 'PingFang SC', 'Microsoft YaHei', sans-serif";

	function isMatch(char: string) {
		if (!highlightedChar) return false;
		return (
			char === highlightedChar ||
			char.toLowerCase() === highlightedChar.toLowerCase() ||
			char.toUpperCase() === highlightedChar.toUpperCase()
		);
	}
</script>

<div class="space-y-4">
	<!-- Control Bar: View Switcher & Quick Pinpoint Search -->
	<div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3 bg-[#0d0f17]/90 border border-white/[0.08] rounded-2xl p-2.5 sm:px-4 backdrop-blur-xl shadow-2xl">
		<!-- View Mode Pills -->
		<div class="flex items-center gap-1 overflow-x-auto pb-1 sm:pb-0" role="tablist" aria-label="Visual Display Layouts">
			<button
				type="button"
				class="px-3 py-1.5 rounded-xl text-xs font-medium tracking-wide flex items-center gap-1.5 transition-all cursor-pointer select-none
				{activeView === 'honeycomb'
					? 'bg-white/10 text-white border border-white/20 shadow-inner'
					: 'text-zinc-400 hover:text-zinc-200 hover:bg-white/[0.04]'}"
				onclick={() => (activeView = 'honeycomb')}
				role="tab"
				aria-selected={activeView === 'honeycomb'}
			>
				<span class="text-sm">⬡</span>
				<span>Honeycomb</span>
			</button>

			<button
				type="button"
				class="px-3 py-1.5 rounded-xl text-xs font-medium tracking-wide flex items-center gap-1.5 transition-all cursor-pointer select-none
				{activeView === 'radar'
					? 'bg-white/10 text-white border border-white/20 shadow-inner'
					: 'text-zinc-400 hover:text-zinc-200 hover:bg-white/[0.04]'}"
				onclick={() => (activeView = 'radar')}
				role="tab"
				aria-selected={activeView === 'radar'}
			>
				<span class="text-sm">◴</span>
				<span>Radar Dial</span>
			</button>

			<button
				type="button"
				class="px-3 py-1.5 rounded-xl text-xs font-medium tracking-wide flex items-center gap-1.5 transition-all cursor-pointer select-none
				{activeView === 'orbital'
					? 'bg-white/10 text-white border border-white/20 shadow-inner'
					: 'text-zinc-400 hover:text-zinc-200 hover:bg-white/[0.04]'}"
				onclick={() => (activeView = 'orbital')}
				role="tab"
				aria-selected={activeView === 'orbital'}
			>
				<span class="text-sm">◉</span>
				<span>Orbital</span>
			</button>

			<button
				type="button"
				class="px-3 py-1.5 rounded-xl text-xs font-medium tracking-wide flex items-center gap-1.5 transition-all cursor-pointer select-none
				{activeView === 'spiral'
					? 'bg-white/10 text-white border border-white/20 shadow-inner'
					: 'text-zinc-400 hover:text-zinc-200 hover:bg-white/[0.04]'}"
				onclick={() => (activeView = 'spiral')}
				role="tab"
				aria-selected={activeView === 'spiral'}
			>
				<span class="text-sm">🌀</span>
				<span>Spiral</span>
			</button>

			<button
				type="button"
				class="px-3 py-1.5 rounded-xl text-xs font-medium tracking-wide flex items-center gap-1.5 transition-all cursor-pointer select-none
				{activeView === 'matrix'
					? 'bg-white/10 text-white border border-white/20 shadow-inner'
					: 'text-zinc-400 hover:text-zinc-200 hover:bg-white/[0.04]'}"
				onclick={() => (activeView = 'matrix')}
				role="tab"
				aria-selected={activeView === 'matrix'}
			>
				<span class="text-sm">⊞</span>
				<span>Matrix</span>
			</button>
		</div>

		<!-- Quick Pinpoint Input -->
		<div class="relative flex items-center min-w-[200px]">
			<svg class="absolute left-3 w-3.5 h-3.5 text-zinc-500 pointer-events-none" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
				<circle cx="11" cy="11" r="8"></circle>
				<line x1="21" y1="21" x2="16.65" y2="16.65"></line>
			</svg>
			<input
				type="text"
				placeholder="Pinpoint character..."
				bind:value={searchInput}
				maxlength={16}
				class="w-full pl-8 pr-7 py-1.5 bg-black/40 border border-white/[0.08] focus:border-white/20 rounded-xl text-xs font-mono text-zinc-200 placeholder:text-zinc-600 focus:outline-none transition-colors"
			/>
			{#if searchInput}
				<button
					type="button"
					onclick={() => (searchInput = '')}
					class="absolute right-2.5 text-zinc-500 hover:text-zinc-300 text-xs cursor-pointer"
					title="Clear filter"
				>
					×
				</button>
			{/if}
		</div>
	</div>

	<!-- Live Match / Secret Character Indicator Banner -->
	{#if highlightedInfo}
		<div class="flex items-center justify-between px-4 py-2.5 rounded-xl border border-white/[0.1] bg-gradient-to-r from-white/[0.03] via-white/[0.05] to-transparent backdrop-blur-md shadow-sm">
			<div class="flex items-center gap-3">
				<div
					class="h-7 w-7 rounded-lg flex items-center justify-center font-mono font-bold text-sm border shadow-lg"
					style="background-color: {colorThemes[highlightedInfo.color].fillHover}; border-color: {colorThemes[highlightedInfo.color].stroke}; color: {colorThemes[highlightedInfo.color].accent};"
				>
					{highlightedInfo.char}
				</div>
				<div class="text-xs">
					<span class="text-zinc-400">Located in</span>
					<span class="font-bold text-white uppercase ml-1" style="color: {colorThemes[highlightedInfo.color].accent};">
						{colorThemes[highlightedInfo.color].label} Bucket
					</span>
				</div>
			</div>
			<div class="flex items-center gap-2 font-mono text-xs">
				<span class="text-zinc-500">Direction:</span>
				<span class="px-2 py-0.5 rounded-md font-bold text-white bg-white/10 border border-white/20">
					{highlightedInfo.label} ({highlightedInfo.direction})
				</span>
			</div>
		</div>
	{/if}

	<!-- MAIN VISUAL STAGE -->
	<div class="relative overflow-hidden rounded-3xl border border-white/[0.08] bg-gradient-to-b from-[#0a0c13] via-[#08090d] to-[#050608] p-5 sm:p-7 backdrop-blur-2xl shadow-2xl min-h-[460px] flex items-center justify-center">
		<!-- Subtle Precision Background Grid -->
		<div class="absolute inset-0 bg-[radial-gradient(ellipse_at_top,_var(--tw-gradient-stops))] from-white/[0.03] via-transparent to-transparent pointer-events-none"></div>
		<div class="absolute inset-0 bg-[linear-gradient(to_right,#ffffff04_1px,transparent_1px),linear-gradient(to_bottom,#ffffff04_1px,transparent_1px)] bg-[size:32px_32px] pointer-events-none"></div>

		<!-- 1. HONEYCOMB VIEW -->
		{#if activeView === 'honeycomb'}
			<div class="w-full flex flex-col items-center justify-center space-y-2 select-none">
				<div class="text-[10px] uppercase font-mono tracking-[0.25em] text-zinc-500 mb-2">
					Hexagonal Lattice Topology • 64-Cell Monospace Array
				</div>

				<div class="flex flex-wrap justify-center max-w-[640px] mx-auto" style="gap: 2px;">
					{#each allItems as item, idx}
						{@const isEven = Math.floor(idx / 8) % 2 === 0}
						{@const matched = isMatch(item.char)}
						{@const theme = colorThemes[item.color]}

						<div
							class="relative group cursor-pointer transition-transform duration-200 {isEven ? '' : 'ml-[26px]'}"
							style="width: 54px; height: 60px; margin-top: {idx >= 8 ? '-14px' : '0'};"
							onmouseenter={() => (hoveredChar = item.char)}
							onmouseleave={() => (hoveredChar = null)}
							role="button"
							tabindex="0"
						>
							<svg viewBox="0 0 100 115" class="w-full h-full overflow-visible transition-all duration-200 {matched ? 'scale-125 z-30 filter drop-shadow-[0_0_12px_rgba(255,255,255,0.4)]' : 'hover:scale-115 hover:z-20'}">
								<polygon
									points="50,5 95,30 95,85 50,110 5,85 5,30"
									fill={matched ? theme.fillHover : theme.fill}
									stroke={matched ? '#ffffff' : theme.stroke}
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
			</div>

		<!-- 2. RADAR / PIZZA DIAL VIEW -->
		{:else if activeView === 'radar'}
			<div class="w-full flex flex-col items-center justify-center select-none py-2">
				<div class="text-[10px] uppercase font-mono tracking-[0.25em] text-zinc-500 mb-4">
					Radial Quadrant Compass • Directional Target Matrix
				</div>

				<div class="relative w-[440px] h-[440px] max-w-full aspect-square rounded-full border border-white/[0.1] bg-[#090b10] shadow-2xl flex items-center justify-center">
					<!-- Concentric Radar Rings -->
					<div class="absolute inset-4 rounded-full border border-white/[0.04]"></div>
					<div class="absolute inset-16 rounded-full border border-white/[0.04]"></div>
					<div class="absolute inset-28 rounded-full border border-white/[0.06]"></div>

					<!-- Crosshair Axes -->
					<div class="absolute inset-x-0 top-1/2 h-px bg-white/[0.08]"></div>
					<div class="absolute inset-y-0 left-1/2 w-px bg-white/[0.08]"></div>

					<!-- Quadrant Corner Badges -->
					<span class="absolute top-4 left-6 text-[10px] font-mono font-bold tracking-wider text-red-400">UP (U)</span>
					<span class="absolute top-4 right-6 text-[10px] font-mono font-bold tracking-wider text-amber-400">RIGHT (R)</span>
					<span class="absolute bottom-4 left-6 text-[10px] font-mono font-bold tracking-wider text-sky-400">LEFT (L)</span>
					<span class="absolute bottom-4 right-6 text-[10px] font-mono font-bold tracking-wider text-emerald-400">DOWN (D)</span>

					<!-- Center Luxury Security Emblem -->
					<div class="relative z-20 h-16 w-16 rounded-full border border-white/20 bg-gradient-to-b from-zinc-900 to-black p-2.5 flex items-center justify-center shadow-2xl overflow-hidden group">
						<img src={logo} alt="Humbled Chip" class="h-full w-full object-contain filter brightness-125 drop-shadow-[0_0_8px_rgba(255,255,255,0.25)] transition-transform group-hover:scale-110" />
					</div>

					<!-- Characters Placed in Radial Sectors -->
					<svg viewBox="0 0 440 440" class="absolute inset-0 w-full h-full pointer-events-auto">
						{#each allItems as item, idx}
							{@const matched = isMatch(item.char)}
							{@const theme = colorThemes[item.color]}
							<!-- Quadrant angle ranges: Red (180-270), Yellow (270-360), Blue (90-180), Green (0-90) -->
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
									stroke={matched ? '#ffffff' : theme.stroke}
									stroke-width={matched ? '2.5' : '1.2'}
									stroke-opacity={matched ? '1' : '0.7'}
									class="transition-all duration-200 {matched ? 'filter drop-shadow-[0_0_8px_rgba(255,255,255,0.5)]' : 'hover:scale-125'}"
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

		<!-- 3. ORBITAL VIEW -->
		{:else if activeView === 'orbital'}
			<div class="w-full flex flex-col items-center justify-center select-none py-2">
				<div class="text-[10px] uppercase font-mono tracking-[0.25em] text-zinc-500 mb-4">
					Concentric Orbital Rings • Radial Frequency Map
				</div>

				<div class="relative w-[440px] h-[440px] max-w-full aspect-square flex items-center justify-center">
					<!-- Rings -->
					<div class="absolute w-[120px] h-[120px] rounded-full border border-red-500/20"></div>
					<div class="absolute w-[210px] h-[210px] rounded-full border border-sky-500/20"></div>
					<div class="absolute w-[300px] h-[300px] rounded-full border border-emerald-500/20"></div>
					<div class="absolute w-[390px] h-[390px] rounded-full border border-amber-500/20"></div>

					<!-- Center Core -->
					<div class="h-12 w-12 rounded-full bg-black/60 border border-white/20 p-2 flex items-center justify-center shadow-lg overflow-hidden">
						<img src={logo} alt="Humbled Core" class="h-full w-full object-contain filter brightness-125" />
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
									stroke={matched ? '#ffffff' : theme.stroke}
									stroke-width={matched ? '2.5' : '1.2'}
									class="transition-all duration-200 {matched ? 'filter drop-shadow-[0_0_8px_rgba(255,255,255,0.6)]' : 'hover:scale-125'}"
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

		<!-- 4. SPIRAL VIEW -->
		{:else if activeView === 'spiral'}
			<div class="w-full flex flex-col items-center justify-center select-none py-2">
				<div class="text-[10px] uppercase font-mono tracking-[0.25em] text-zinc-500 mb-4">
					Archimedean Golden Spiral • Topological Trajectory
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
									stroke={matched ? '#ffffff' : theme.stroke}
									stroke-width={matched ? '2.5' : '1.2'}
									class="transition-all duration-200 {matched ? 'filter drop-shadow-[0_0_8px_rgba(255,255,255,0.6)]' : 'hover:scale-125'}"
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

		<!-- 5. MATRIX VIEW (LUXURY MINIMALIST SWISS GRID) -->
		{:else if activeView === 'matrix'}
			<div class="w-full space-y-4 select-none">
				<div class="text-[10px] uppercase font-mono tracking-[0.25em] text-zinc-500 text-center">
					Monochrome Matrix Division • Quadrant Vector Layout
				</div>

				<div class="grid grid-cols-1 sm:grid-cols-2 gap-3.5">
					{#each (['red', 'green', 'blue', 'yellow'] as const) as key}
						{@const theme = colorThemes[key]}
						{@const chars = buckets[key] || []}

						<div class="rounded-2xl border {theme.border} bg-[#0c0e15]/80 p-3.5 backdrop-blur-md transition-all duration-200 shadow-md">
							<div class="flex items-center justify-between mb-3 border-b border-white/[0.06] pb-2">
								<div class="flex items-center gap-2">
									<div class="h-2 w-2 rounded-full" style="background-color: {theme.accent};"></div>
									<span class="font-mono text-xs font-bold uppercase tracking-wider text-white">
										{theme.label}
									</span>
								</div>
								<span class="text-[10px] font-mono px-2 py-0.5 rounded border {theme.badge} font-bold">
									{theme.dirName}
								</span>
							</div>

							<div class="grid grid-cols-8 gap-1.5">
								{#each chars as char}
									{@const matched = isMatch(char)}
									<button
										type="button"
										class="h-8 w-8 rounded-lg font-mono font-bold text-xs flex items-center justify-center transition-all duration-150 cursor-pointer select-none
										{matched
											? 'bg-white text-black ring-2 ring-white scale-110 shadow-lg z-10'
											: 'bg-white/[0.03] hover:bg-white/[0.1] text-zinc-300 border border-white/[0.05] hover:border-white/20'}"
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

	<!-- Interactive Character Inspector HUD (Minimalist Floating Tooltip) -->
	{#if hoveredInfo}
		<div class="flex items-center justify-between px-4 py-2 rounded-xl bg-white/[0.04] border border-white/[0.08] backdrop-blur-md text-xs font-mono">
			<div class="flex items-center gap-2.5">
				<span class="text-zinc-500">Character:</span>
				<span class="text-white font-bold text-base px-2 py-0.5 rounded bg-white/10 border border-white/20">{hoveredInfo.char}</span>
				<span class="text-zinc-500">Unicode: <span class="text-zinc-300">U+{hoveredInfo.char.charCodeAt(0).toString(16).toUpperCase().padStart(4, '0')}</span></span>
			</div>
			<div class="flex items-center gap-2">
				<span class="text-zinc-500">Mapped Bucket:</span>
				<span class="font-bold uppercase" style="color: {colorThemes[hoveredInfo.color].accent};">
					{colorThemes[hoveredInfo.color].label} → {hoveredInfo.label} ({hoveredInfo.direction})
				</span>
			</div>
		</div>
	{/if}
</div>
