<script lang="ts">
	import type { InstallOption } from '#lib/install.ts';

	let { options }: { options: InstallOption[] } = $props();

	const name = $props.id();
	let copied = $state<string | null>(null);

	async function copy(option: InstallOption) {
		await navigator.clipboard.writeText(option.commands);
		copied = option.system;
		setTimeout(() => (copied = null), 2000);
	}
</script>

<div class="install" id="install">
	<fieldset>
		<legend>Install on</legend>
		{#each options as option, index (option.system)}
			<label><input type="radio" {name} value={index} checked={index === 0} />{option.system}</label>
		{/each}
	</fieldset>
	{#each options as option (option.system)}
		<div class="commands">
			<pre><code>{option.commands}</code></pre>
			<button type="button" onclick={() => copy(option)}>{copied === option.system ? 'Copied' : 'Copy'}</button>
		</div>
	{/each}
</div>

<style>
	fieldset {
		display: flex;
		flex-wrap: wrap;
		gap: 0 1rem;
		margin: 0;
		padding: 0;
		border: 0;
		font-size: 0.9375rem;
	}

	legend {
		float: left;
		margin-inline-end: 0;
		padding: 0.25rem 0;
		font-weight: 600;
	}

	label {
		position: relative;
		padding: 0.25rem 0;
		border-bottom: 2px solid transparent;
		color: var(--ink-2);
		cursor: pointer;
	}

	label:hover {
		color: var(--ink);
	}

	label:has(:checked) {
		border-color: var(--ink);
		color: var(--ink);
	}

	label:has(:focus-visible) {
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

	.commands {
		display: none;
		position: relative;
		margin-top: 0.5rem;
	}

	.install:has(label:nth-of-type(1) :checked) .commands:nth-of-type(1),
	.install:has(label:nth-of-type(2) :checked) .commands:nth-of-type(2),
	.install:has(label:nth-of-type(3) :checked) .commands:nth-of-type(3),
	.install:has(label:nth-of-type(4) :checked) .commands:nth-of-type(4) {
		display: block;
	}

	pre {
		padding: 0.625rem 0.875rem 2.5rem;
		font-size: 0.8125rem;
		white-space: pre-wrap;
		overflow-wrap: anywhere;
	}

	button {
		position: absolute;
		right: 0.375rem;
		bottom: 0.375rem;
		min-width: 4.5rem;
		padding: 0.1875rem 0.75rem;
		border: 0;
		border-radius: 3px;
		background: var(--key);
		font-size: 0.875rem;
	}

	button:hover {
		background: var(--raised);
	}
</style>
