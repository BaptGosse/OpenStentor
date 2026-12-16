<script lang="ts">
	import type { CheckState } from '#lib/campaign/types.ts';

	let { state }: { state: CheckState } = $props();
</script>

<svg class={state} viewBox="0 0 12 12" width="12" height="12" aria-hidden="true">
	{#if state === 'failed'}
		<path d="M2 2l8 8M10 2l-8 8" />
	{:else}
		<rect x="1.5" y="1.5" width="9" height="9" rx="2.6" />
	{/if}
</svg>

<style>
	svg {
		display: block;
		flex: none;
		fill: none;
		stroke: var(--edge);
		stroke-width: 1.25;
	}

	.passed {
		fill: var(--passed);
		stroke: var(--passed);
	}

	.failed {
		stroke: var(--failed);
		stroke-width: 3;
	}
</style>
