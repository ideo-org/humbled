<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';

	onMount(() => {
		goto('/settings/esp32', { replaceState: true });
	});
</script>

<div class="max-w-lg mx-auto py-16 text-center space-y-3">
	<p class="text-xs font-mono uppercase tracking-[0.2em] text-primary">Redirecting</p>
	<h2 class="text-lg font-semibold text-on-surface">Opening ESP32 Bridge Settings...</h2>
	<p class="text-xs text-on-surface-variant">
		If navigation does not advance automatically, continue to
		<a href="/settings/esp32" class="text-primary underline font-mono">/settings/esp32</a>.
	</p>
</div>
