<script lang="ts">
	import { page } from '$app/state';
	import { switchTo } from '#lib/lang/switch.ts';
	import { LANGUAGES } from '#lib/lang/languages.ts';
	import { homePath } from '#lib/lang/paths.ts';
	import { href } from '#lib/lang/resolve.ts';
	import Flag from './Flag.svelte';

	const items = $derived(
		LANGUAGES.filter(({ code }) => page.data.live.includes(code)).map((entry) => ({ ...entry, to: href(page.data.alternates?.[entry.code] ?? homePath(entry.code)) }))
	);
</script>

{#if items.length > 1}
	<ul>
		{#each items as item (item.code)}
			<li>
				<a href={item.to} lang={item.tag} hreflang={item.tag} aria-current={item.code === page.data.lang ? 'true' : undefined} data-sveltekit-reload onclick={(event) => switchTo(item.code, event)}>
					<Flag name={item.flag} />{item.name}
				</a>
			</li>
		{/each}
	</ul>
{/if}

<style>
	ul {
		display: flex;
		flex-wrap: wrap;
		gap: 0.25rem 1.25rem;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	a {
		display: inline-flex;
		align-items: center;
		gap: 0.5rem;
		min-height: 2rem;
	}

	a[aria-current] {
		color: var(--ink);
		font-weight: 600;
		text-decoration: none;
	}
</style>
