<script lang="ts">
	export type IconName =
		| 'terminal'
		| 'bolt'
		| 'code'
		| 'lock'
		| 'warning'
		| 'laptop_mac'
		| 'memory'
		| 'visibility_off'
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
		| 'window'
		| 'extension'
		| 'fork_right'
		| 'star'
		| 'verified_user'
		| 'security'
		| 'expand_more'
		| 'menu'
		| 'close'
		| 'open_in_new'
		| 'arrow_back'
		| 'chevron_left'
		| 'chevron_right'
		| 'shuffle'
		| 'photo_camera'
		| 'videocam'
		| 'mail'
		| 'bluetooth'
		| 'arrow_forward';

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
	{:else if name === 'visibility_off'}
		<path d="M17.94 17.94A10.07 10.07 0 0 1 12 20c-7 0-11-8-11-8a18.45 18.45 0 0 1 5.06-5.94" />
		<path d="M9.9 4.24A9.12 9.12 0 0 1 12 4c7 0 11 8 11 8a18.5 18.5 0 0 1-2.16 3.19" />
		<line x1="1" y1="1" x2="23" y2="23" />
	{:else if name === 'verified' || name === 'verified_user'}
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
	{:else if name === 'tune'}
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
	{:else if name === 'update'}
		<polyline points="23 4 23 10 17 10" />
		<path d="M20.49 15a9 9 0 1 1-2.12-9.36L23 10" />
	{:else if name === 'shield' || name === 'security'}
		<path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10Z" />
	{:else if name === 'query_stats'}
		<polyline points="3 17 9 11 13 15 21 7" />
		<polyline points="16 7 21 7 21 12" />
	{:else if name === 'window'}
		<rect x="3" y="3" width="8" height="8" rx="1" />
		<rect x="13" y="3" width="8" height="8" rx="1" />
		<rect x="3" y="13" width="8" height="8" rx="1" />
		<rect x="13" y="13" width="8" height="8" rx="1" />
	{:else if name === 'extension'}
		<path d="M14 4a2 2 0 0 1 2 2v2h2a2 2 0 0 1 2 2v3h-2a2 2 0 0 0 0 4h2v3a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2v-3h2a2 2 0 0 0 0-4H4V10a2 2 0 0 1 2-2h2V6a2 2 0 0 1 2-2h4Z" />
	{:else if name === 'fork_right'}
		<circle cx="6" cy="6" r="2" />
		<circle cx="18" cy="6" r="2" />
		<circle cx="12" cy="18" r="2" />
		<path d="M6 8v2a4 4 0 0 0 4 4h2m6-6v2a4 4 0 0 1-4 4h-2v2" />
	{:else if name === 'star'}
		<polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2" />
	{:else if name === 'expand_more'}
		<polyline points="6 9 12 15 18 9" />
	{:else if name === 'menu'}
		<line x1="4" y1="6" x2="20" y2="6" />
		<line x1="4" y1="12" x2="20" y2="12" />
		<line x1="4" y1="18" x2="20" y2="18" />
	{:else if name === 'close'}
		<line x1="18" y1="6" x2="6" y2="18" />
		<line x1="6" y1="6" x2="18" y2="18" />
	{:else if name === 'open_in_new'}
		<path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6" />
		<polyline points="15 3 21 3 21 9" />
		<line x1="10" y1="14" x2="21" y2="3" />
	{:else if name === 'arrow_back'}
		<line x1="19" y1="12" x2="5" y2="12" />
		<polyline points="12 19 5 12 12 5" />
	{:else if name === 'chevron_left'}
		<polyline points="15 18 9 12 15 6" />
	{:else if name === 'chevron_right'}
		<polyline points="9 18 15 12 9 6" />
	{:else if name === 'shuffle'}
		<polyline points="16 3 21 3 21 8" />
		<line x1="4" y1="20" x2="21" y2="3" />
		<polyline points="21 16 21 21 16 21" />
		<line x1="15" y1="15" x2="21" y2="21" />
		<line x1="4" y1="4" x2="9" y2="9" />
	{:else if name === 'photo_camera'}
		<path d="M23 19a2 2 0 0 1-2 2H3a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h4l2-3h6l2 3h4a2 2 0 0 1 2 2z" />
		<circle cx="12" cy="13" r="4" />
	{:else if name === 'videocam'}
		<polygon points="23 7 16 12 23 17 23 7" />
		<rect x="1" y="5" width="15" height="14" rx="2" ry="2" />
	{:else if name === 'mail'}
		<rect x="2" y="4" width="20" height="16" rx="2" />
		<path d="m22 7-8.97 5.7a1.94 1.94 0 0 1-2.06 0L2 7" />
	{:else if name === 'bluetooth'}
		<polyline points="6.5 6.5 17.5 17.5 12 23 12 1 17.5 6.5 6.5 17.5" />
	{:else if name === 'arrow_forward'}
		<line x1="5" y1="12" x2="19" y2="12" />
		<polyline points="12 5 19 12 12 19" />
	{/if}
</svg>
