<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';

	onMount(() => {
		goto('/sandbox', { replaceState: true });
	});
</script>

<div class="max-w-lg mx-auto py-16 text-center space-y-3">
	<p class="text-xs font-mono uppercase tracking-[0.2em] text-primary">Opening Sandbox.app</p>
	<h2 class="text-lg font-semibold text-on-surface">Loading Interactive 1P* Sandbox…</h2>
	<p class="text-xs text-on-surface-variant">
		If navigation does not advance automatically, continue to
		<a href="/sandbox" class="text-primary underline font-mono">/sandbox</a>.
	</p>
</div>
