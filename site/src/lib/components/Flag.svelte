<script lang="ts">
	const flags = import.meta.glob<string>('../../../../assets/flags/*.svg', { eager: true, query: '?url', import: 'default' });

	let { name }: { name: string | undefined } = $props();

	const source = $derived(name ? flags[`../../../../assets/flags/${name}.svg`] : undefined);
</script>

{#if source}<img class="flag" src={source} alt="" width="22" height="16" />{/if}

<style>
	.flag {
		flex: none;
		width: 1.375rem;
		height: auto;
		aspect-ratio: 36 / 26;
		border-radius: 2px;
		outline: 1px solid color-mix(in srgb, var(--ink) 22%, transparent);
		outline-offset: -1px;
	}
</style>
