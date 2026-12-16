<script lang="ts">
	import type { InstallOption } from '#lib/install.ts';

	let { options }: { options: InstallOption[] } = $props();
	const group = $props.id();
</script>

<div class="install">
	{#each options as option, index (option.system)}
		<details name={group} open={index === 0}>
			<summary>{option.system}</summary>
			<pre><code>{option.commands}</code></pre>
		</details>
	{/each}
</div>

<style>
	details {
		border-top: 1px solid var(--line);
	}

	details:last-child {
		border-bottom: 1px solid var(--line);
	}

	summary {
		padding-block: 0.75rem;
		font-weight: 600;
		cursor: pointer;
	}

	summary:hover {
		text-decoration: underline;
		text-underline-offset: 0.2em;
	}

	pre {
		margin-bottom: 1rem;
	}
</style>
