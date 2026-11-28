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

	const highlightedChar = $derived(
		(searchInput.trim() ? Array.from(searchInput.trim()).pop() : null) || secretChar || null
	);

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

	const hoveredInfo = $derived.by(() => {
		if (!hoveredChar) return null;
		return allItems.find((item) => item.char === hoveredChar) || null;
	});

	const colorThemes = {
		red: {
			label: 'Crimson',
			dir: 'L',
			dirName: 'Left (L / A / ←)',
			accent: '#f87171',
			border: 'border-red-500/30',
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
			badge: 'bg-sky-500/10 text-sky-300 border-sky-500/30',
			stroke: '#0284c7',
			fill: 'rgba(2, 132, 199, 0.08)',
			fillHover: 'rgba(2, 132, 199, 0.25)',
			text: '#7dd3fc'
		},
		yellow: {
			label: 'Amber',
			dir: 'U',
			dirName: 'Up (U / W / ↑)',
			accent: '#fbbf24',
			border: 'border-amber-500/30',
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
	{/if}

	<div class="relative overflow-hidden rounded-xl border border-outline-variant/60 bg-surface-container-lowest die-pattern p-5 sm:p-7 shadow-2xl min-h-[450px] flex items-center justify-center">
		{#if activeView === 'honeycomb'}
			<div class="w-full flex flex-col items-center justify-center space-y-2 select-none">
				<div class="text-[10px] uppercase font-mono tracking-[0.22em] text-outline mb-2">
					Hexagonal Lattice • 64-Character Quadrant Array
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
			</div>
		{:else if activeView === 'radar'}
			<div class="w-full flex flex-col items-center justify-center select-none py-2">
				<div class="text-[10px] uppercase font-mono tracking-[0.22em] text-outline mb-4">
					Radial Quadrant Compass • Directional Matrix
				</div>

				<div class="relative w-[440px] h-[440px] max-w-full aspect-square rounded-full border border-outline-variant/60 bg-surface-container-lowest shadow-2xl flex items-center justify-center">
					<div class="absolute inset-4 rounded-full border border-outline-variant/30"></div>
					<div class="absolute inset-16 rounded-full border border-outline-variant/30"></div>
					<div class="absolute inset-28 rounded-full border border-outline-variant/40"></div>
					<div class="absolute inset-x-0 top-1/2 h-px bg-outline-variant/40"></div>
					<div class="absolute inset-y-0 left-1/2 w-px bg-outline-variant/40"></div>

					<span class="absolute top-4 left-6 text-[10px] font-mono font-bold tracking-wider text-red-400">LEFT (L)</span>
					<span class="absolute top-4 right-6 text-[10px] font-mono font-bold tracking-wider text-amber-400">UP (U)</span>
					<span class="absolute bottom-4 left-6 text-[10px] font-mono font-bold tracking-wider text-sky-400">RIGHT (R)</span>
					<span class="absolute bottom-4 right-6 text-[10px] font-mono font-bold tracking-wider text-emerald-400">DOWN (D)</span>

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
					<div class="absolute w-[120px] h-[120px] rounded-full border border-red-500/20"></div>
					<div class="absolute w-[210px] h-[210px] rounded-full border border-sky-500/20"></div>
					<div class="absolute w-[300px] h-[300px] rounded-full border border-emerald-500/20"></div>
					<div class="absolute w-[390px] h-[390px] rounded-full border border-amber-500/20"></div>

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
					Quadrant Matrix Division
				</div>

				<div class="grid grid-cols-1 sm:grid-cols-2 gap-3.5">
					{#each (['yellow', 'green', 'blue', 'red'] as const) as key}
						{@const theme = colorThemes[key]}
						{@const chars = buckets[key] || []}

						<div class="rounded-lg border {theme.border} bg-surface-container-low p-3.5 shadow-md">
							<div class="flex items-center justify-between mb-3 border-b border-outline-variant/40 pb-2">
								<div class="flex items-center gap-2">
									<div class="h-2 w-2 rounded-full" style="background-color: {theme.accent};"></div>
									<span class="font-mono text-xs font-bold uppercase tracking-wider text-on-surface">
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
				<span class="text-outline">Direction:</span>
				<span class="font-bold uppercase" style="color: {colorThemes[hoveredInfo.color].accent};">
					{colorThemes[hoveredInfo.color].label} → {hoveredInfo.label} ({hoveredInfo.direction})
				</span>
			</div>
		</div>
	{/if}
</div>
