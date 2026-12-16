<script lang="ts">
	let { code, copy, copied }: { code: string; copy: string; copied: string } = $props();

	let done = $state(false);

	async function take() {
		await navigator.clipboard.writeText(code);
		done = true;
		setTimeout(() => (done = false), 2000);
	}
</script>

<div>
	<pre><code>{code}</code></pre>
	<button type="button" onclick={take}><span aria-live="polite">{done ? copied : copy}</span></button>
</div>

<style>
	div {
		display: flex;
		align-items: flex-start;
		gap: 0.5rem;
		border-radius: 14px;
		background: var(--mist);
		text-align: start;
	}

	pre {
		flex: 1;
		min-width: 0;
		padding-inline-end: 0;
		background: none;
		white-space: pre-wrap;
		overflow-wrap: anywhere;
	}

	code {
		overflow-wrap: anywhere;
	}

	button {
		flex: none;
		min-width: 5rem;
		margin: 0.625rem;
		padding: 0.375rem 0.875rem;
		border: 0;
		border-radius: 99px;
		background: var(--raised);
		font-size: 0.875rem;
		font-weight: 600;
	}

	button:hover {
		background: var(--line);
	}
</style>
