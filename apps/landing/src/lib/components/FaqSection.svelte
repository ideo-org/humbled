<script lang="ts">
	import Icon from '#lib/components/Icon.svelte';
	import { FAQ_ITEMS } from '#lib/data/landing.js';
</script>

<section id="faq" class="w-full bg-surface py-space-xl lg:py-24 border-b border-outline-variant/30">
	<div class="max-w-4xl mx-auto px-margin lg:px-margin-desktop">
		<div class="text-center mb-space-xl">
			<div class="font-mono-sm text-mono-sm text-primary uppercase tracking-wider mb-2">
				SYSTEM FAQS
			</div>
			<h2 class="font-headline-lg text-headline-lg text-on-surface font-semibold tracking-tight">
				Frequently Answered Inquiries
			</h2>
			<p class="font-body-md text-body-md text-on-surface-variant mt-2">
				Technical status, simulation scope, and operational details for Humbled.
			</p>
		</div>

		<div class="space-y-space-md">
			{#each FAQ_ITEMS as item, index (item.question)}
				<details
					open={index === 0}
					class="group p-space-md rounded-xl bg-surface-container-lowest border border-outline-variant/50"
				>
					<summary
						class="w-full text-left flex justify-between items-center gap-space-md cursor-pointer select-none"
					>
						<span class="font-headline-sm text-headline-sm text-on-surface font-medium">
							{item.question}
						</span>
						<Icon
							name="expand_more"
							class="w-5 h-5 text-primary shrink-0 transition-transform duration-200 group-open:rotate-180"
						/>
					</summary>

					<div
						class="mt-space-sm pt-space-sm border-t border-outline-variant/30 text-on-surface-variant font-body-md text-body-md leading-relaxed"
					>
						{item.answer}
					</div>
				</details>
			{/each}
		</div>
	</div>
</section>
