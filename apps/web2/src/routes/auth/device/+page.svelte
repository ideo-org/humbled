<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';

	onMount(() => {
		goto(`/oauth/device${page.url.search}`, { replaceState: true });
	});
</script>

<div class="max-w-md mx-auto py-16 text-center font-mono text-xs text-on-surface-variant">
	Redirecting to device authorization...
</div>
