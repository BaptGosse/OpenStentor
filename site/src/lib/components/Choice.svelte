<script lang="ts" generics="T extends string">
	interface Props {
		legend: string;
		options: { value: T; label: string; count?: number }[];
		value: T;
		/** Shows the legend above the options. */
		titled?: boolean;
	}

	let { legend, options, value = $bindable(), titled = false }: Props = $props();
	const name = $props.id();
</script>

<fieldset>
	<legend class={titled ? '' : 'visually-hidden'}>{legend}</legend>
	<div>
		{#each options as option (option.value)}
			<label>
				<input type="radio" {name} value={option.value} bind:group={value} />
				<span>{option.label}</span>
				{#if option.count !== undefined}<span class="count">{option.count}</span>{/if}
			</label>
		{/each}
	</div>
</fieldset>

<style>
	fieldset {
		min-width: 0;
		margin: 0;
		padding: 0;
		border: 0;
	}

	legend {
		margin-bottom: 0.5rem;
		padding: 0;
		font-weight: 600;
	}

	div {
		display: flex;
		flex-wrap: wrap;
		gap: 0.375rem;
	}

	label {
		position: relative;
		display: flex;
		gap: 0.4375rem;
		align-items: baseline;
		padding: 0.4375rem 1rem;
		border-radius: 99px;
		background: var(--mist);
		color: var(--ink-2);
		font-size: 0.9375rem;
		cursor: pointer;
		transition:
			background-color var(--os-duration-key),
			color var(--os-duration-key);
	}

	label:hover {
		background: var(--raised);
		color: var(--ink);
	}

	label:has(:checked) {
		background: var(--ink);
		color: var(--ground);
	}

	label:has(:focus-visible) {
		outline: 3px solid var(--link);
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
	}
</style>
