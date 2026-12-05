<script lang="ts">
	export type IconName =
		| 'terminal'
		| 'bolt'
		| 'code'
		| 'lock'
		| 'warning'
		| 'laptop_mac'
		| 'memory'
		| 'verified'
		| 'usb'
		| 'touch_app'
		| 'tune'
		| 'content_copy'
		| 'check'
		| 'developer_board'
		| 'play_arrow'
		| 'key'
		| 'layers'
		| 'pin'
		| 'update'
		| 'shield'
		| 'query_stats'
		| 'security'
		| 'menu'
		| 'close'
		| 'refresh'
		| 'settings'
		| 'arrow_right'
		| 'arrow_back'
		| 'bluetooth'
		| 'open_in_new'
		| 'power'
		| 'compass'
		| 'book'
		| 'sliders'
		| 'sparkles'
		| 'sun'
		| 'moon';

	interface Props {
		name: IconName;
		class?: string;
	}

	let { name, class: className = 'w-5 h-5' }: Props = $props();
</script>

<svg
	class={className}
	viewBox="0 0 24 24"
	fill="none"
	stroke="currentColor"
	stroke-width="1.8"
	stroke-linecap="round"
	stroke-linejoin="round"
	aria-hidden="true"
>
	{#if name === 'terminal'}
		<polyline points="4 17 10 11 4 5" />
		<line x1="12" y1="19" x2="20" y2="19" />
	{:else if name === 'bolt'}
		<polygon points="13 2 3 14 12 14 11 22 21 10 12 10 13 2" />
	{:else if name === 'code'}
		<polyline points="16 18 22 12 16 6" />
		<polyline points="8 6 2 12 8 18" />
	{:else if name === 'lock'}
		<rect x="4" y="11" width="16" height="10" rx="2" />
		<path d="M8 11V7a4 4 0 0 1 8 0v4" />
	{:else if name === 'warning'}
		<path d="M10.29 3.86 1.82 18a2 2 0 0 0 1.71 3h16.94a2 2 0 0 0 1.71-3L13.71 3.86a2 2 0 0 0-3.42 0Z" />
		<line x1="12" y1="9" x2="12" y2="13" />
		<line x1="12" y1="17" x2="12.01" y2="17" />
	{:else if name === 'laptop_mac'}
		<rect x="3" y="4" width="18" height="12" rx="2" />
		<line x1="2" y1="20" x2="22" y2="20" />
	{:else if name === 'memory' || name === 'developer_board'}
		<rect x="6" y="6" width="12" height="12" rx="1.5" />
		<rect x="9.5" y="9.5" width="5" height="5" />
		<path d="M9 2v4M15 2v4M9 18v4M15 18v4M2 9h4M2 15h4M18 9h4M18 15h4" />
	{:else if name === 'verified'}
		<path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10Z" />
		<polyline points="9 12 11 14 15 10" />
	{:else if name === 'usb'}
		<circle cx="12" cy="18" r="2" />
		<path d="M12 16V4m0 0-3 3m3-3 3 3" />
		<path d="M12 12H7v-2m5 0h5v2" />
		<rect x="5.5" y="8" width="3" height="2" />
		<circle cx="17" cy="12" r="1.5" />
	{:else if name === 'touch_app'}
		<path d="M9 11V5a2 2 0 1 1 4 0v6" />
		<path d="M13 10a2 2 0 1 1 4 0v4" />
		<path d="M17 12a2 2 0 1 1 4 0v3a7 7 0 0 1-7 7h-2a6 6 0 0 1-4.8-2.4L5 16a2 2 0 0 1 3-2.5L9 15" />
	{:else if name === 'tune' || name === 'settings'}
		<line x1="4" y1="7" x2="20" y2="7" />
		<circle cx="9" cy="7" r="2" fill="currentColor" />
		<line x1="4" y1="17" x2="20" y2="17" />
		<circle cx="15" cy="17" r="2" fill="currentColor" />
	{:else if name === 'content_copy'}
		<rect x="9" y="9" width="11" height="11" rx="2" />
		<path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1" />
	{:else if name === 'check'}
		<polyline points="20 6 9 17 4 12" />
	{:else if name === 'play_arrow'}
		<polygon points="6 4 20 12 6 20 6 4" fill="currentColor" />
	{:else if name === 'key'}
		<circle cx="7.5" cy="15.5" r="4.5" />
		<path d="m11 12 9-9m-3 3 2.5 2.5" />
	{:else if name === 'layers'}
		<polygon points="12 2 2 7 12 12 22 7 12 2" />
		<polyline points="2 12 12 17 22 12" />
		<polyline points="2 17 12 22 22 17" />
	{:else if name === 'pin'}
		<rect x="3" y="5" width="18" height="14" rx="2" />
		<path d="M7 10h2m2 0h2m2 0h2M7 14h10" />
	{:else if name === 'update' || name === 'refresh'}
		<polyline points="23 4 23 10 17 10" />
		<path d="M20.49 15a9 9 0 1 1-2.12-9.36L23 10" />
	{:else if name === 'shield' || name === 'security'}
		<path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10Z" />
	{:else if name === 'query_stats'}
		<polyline points="3 17 9 11 13 15 21 7" />
		<polyline points="16 7 21 7 21 12" />
	{:else if name === 'menu'}
		<line x1="4" y1="6" x2="20" y2="6" />
		<line x1="4" y1="12" x2="20" y2="12" />
		<line x1="4" y1="18" x2="20" y2="18" />
	{:else if name === 'close'}
		<line x1="18" y1="6" x2="6" y2="18" />
		<line x1="6" y1="6" x2="18" y2="18" />
	{:else if name === 'arrow_right'}
		<line x1="5" y1="12" x2="19" y2="12" />
		<polyline points="12 5 19 12 12 19" />
	{:else if name === 'arrow_back'}
		<line x1="19" y1="12" x2="5" y2="12" />
		<polyline points="12 19 5 12 12 5" />
	{:else if name === 'bluetooth'}
		<polyline points="6.5 6.5 17.5 17.5 12 23 12 1 17.5 6.5 6.5 17.5" />
	{:else if name === 'open_in_new'}
		<path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6" />
		<polyline points="15 3 21 3 21 9" />
		<line x1="10" y1="14" x2="21" y2="3" />
	{:else if name === 'power'}
		<path d="M18.36 6.64a9 9 0 1 1-12.73 0" />
		<line x1="12" y1="2" x2="12" y2="12" />
	{:else if name === 'compass'}
		<circle cx="12" cy="12" r="9.5" />
		<polygon points="15.5 8.5 13.5 13.5 8.5 15.5 10.5 10.5 15.5 8.5" />
	{:else if name === 'book'}
		<path d="M4 19.5v-15A2.5 2.5 0 0 1 6.5 2H20v20H6.5a2.5 2.5 0 0 1 0-5H20" />
	{:else if name === 'sliders'}
		<line x1="4" y1="6" x2="20" y2="6" />
		<circle cx="8" cy="6" r="2" fill="currentColor" />
		<line x1="4" y1="12" x2="20" y2="12" />
		<circle cx="16" cy="12" r="2" fill="currentColor" />
		<line x1="4" y1="18" x2="20" y2="18" />
		<circle cx="11" cy="18" r="2" fill="currentColor" />
	{:else if name === 'sparkles'}
		<path d="m12 3 1.8 4.2L18 9l-4.2 1.8L12 15l-1.8-4.2L6 9l4.2-1.8L12 3Z" />
		<path d="M19 15l.9 2.1L22 18l-2.1.9L19 21l-.9-2.1L16 18l2.1-.9L19 15Z" />
	{:else if name === 'sun'}
		<circle cx="12" cy="12" r="4" />
		<path d="M12 2v2M12 20v2M4.93 4.93l1.41 1.41M17.66 17.66l1.41 1.41M2 12h2M20 12h2M6.34 17.66l-1.41 1.41M19.07 4.93l-1.41 1.41" />
	{:else if name === 'moon'}
		<path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79Z" />
	{/if}
</svg>
