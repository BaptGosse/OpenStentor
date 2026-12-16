<script lang="ts">
	import type { FeatureState } from '#lib/parity.ts';

	let { state }: { state: FeatureState } = $props();
</script>

<svg class={state} viewBox="0 0 14 14" width="14" height="14" aria-hidden="true">
	{#if state === 'available'}
		<circle cx="7" cy="7" r="6" fill="currentColor" />
	{:else if state === 'partial'}
		<circle cx="7" cy="7" r="5.25" />
		<path d="M7 1.75a5.25 5.25 0 0 0 0 10.5z" fill="currentColor" />
	{:else if state === 'planned'}
		<circle cx="7" cy="7" r="5.25" />
	{:else}
		<path d="M2.5 7h9" />
	{/if}
</svg>

<style>
	svg {
		flex: none;
		fill: none;
		stroke: currentColor;
		stroke-width: 1.5;
		color: var(--ink-2);
	}

	.available {
		color: var(--passed);
	}

	.partial {
		color: light-dark(#5b3ea8, #b9a8ff);
	}
</style>
