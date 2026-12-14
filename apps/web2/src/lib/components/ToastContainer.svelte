<script lang="ts">
	import { fly } from 'svelte/transition';
	import { cubicOut } from 'svelte/easing';
	import Icon from './Icon.svelte';
	import { toast, type ToastVariant } from '#lib/stores/toast.svelte.js';

	function variantClasses(variant: ToastVariant): string {
		if (variant === 'error') {
			return 'border-error/40 bg-surface-container-high/95 text-error';
		}
		if (variant === 'success') {
			return 'border-primary/40 bg-surface-container-high/95 text-primary';
		}
		return 'border-outline-variant/60 bg-surface-container-high/95 text-on-surface';
	}

	function iconName(variant: ToastVariant): 'warning' | 'verified' | 'shield' {
		if (variant === 'error') return 'warning';
		if (variant === 'success') return 'verified';
		return 'shield';
	}
</script>

{#if toast.items.length > 0}
	<div
		class="fixed top-3 right-3 left-3 sm:left-auto z-50 flex flex-col gap-2 sm:w-full sm:max-w-sm pointer-events-none"
		aria-live="polite"
	>
		{#each toast.items as item (item.id)}
			<div
				role={item.variant === 'error' ? 'alert' : 'status'}
				transition:fly={{ x: 280, duration: 220, easing: cubicOut }}
				class="pointer-events-auto rounded-xl border backdrop-blur-md px-3.5 py-2.5 shadow-lg flex items-start gap-2.5 {variantClasses(item.variant)}"
			>
				<Icon name={iconName(item.variant)} class="w-4 h-4 shrink-0 mt-0.5" />
				<p class="font-mono text-xs flex-1 leading-snug break-words">{item.message}</p>
				<button
					type="button"
					onclick={() => toast.dismiss(item.id)}
					aria-label="Dismiss notification"
					class="text-on-surface-variant hover:text-on-surface transition-colors shrink-0 cursor-pointer"
				>
					<Icon name="close" class="w-3.5 h-3.5" />
				</button>
			</div>
		{/each}
	</div>
{/if}
