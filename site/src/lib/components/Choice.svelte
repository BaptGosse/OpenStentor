<script lang="ts" generics="T extends string">
	interface Props {
		legend: string;
		options: { value: T; label: string; count?: number }[];
		value: T;
	}

	let { legend, options, value = $bindable() }: Props = $props();
	const name = $props.id();
</script>

<fieldset>
	<legend class="visually-hidden">{legend}</legend>
	{#each options as option (option.value)}
		<label>
			<input type="radio" {name} value={option.value} bind:group={value} />
			<span>{option.label}</span>
			{#if option.count !== undefined}<span class="count">{option.count}</span>{/if}
		</label>
	{/each}
</fieldset>

<style>
	fieldset {
		display: flex;
		flex-wrap: wrap;
		margin: 0;
		padding: 0;
		border: 0;
	}

	label {
		position: relative;
		display: flex;
		gap: 0.375rem;
		align-items: baseline;
		padding: 0.375rem 0.75rem;
		border: 1px solid var(--edge);
		margin-inline-end: -1px;
		margin-block-end: -1px;
		background: var(--plate);
		font-size: 0.9375rem;
		cursor: pointer;
	}

	label:first-of-type {
		border-start-start-radius: 4px;
		border-end-start-radius: 4px;
	}

	label:last-of-type {
		border-start-end-radius: 4px;
		border-end-end-radius: 4px;
	}

	label:hover {
		background: var(--raised);
	}

	label:has(:checked) {
		background: var(--ink);
		color: var(--ground);
	}

	label:has(:focus-visible) {
		z-index: 1;
		outline: 2px solid var(--focus);
		outline-offset: 2px;
	}

	input {
		position: absolute;
		inset: 0;
		margin: 0;
		opacity: 0;
		cursor: pointer;
	}

	.count {
		font-size: 0.8125rem;
		font-variant-numeric: tabular-nums;
		opacity: 0.8;
	}
</style>
