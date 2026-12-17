<script lang="ts">
	import Meta from '#lib/components/Meta.svelte';
	import { DOCS } from '#lib/docs.ts';
	import { docPath } from '#lib/lang/paths.ts';
	import { href } from '#lib/lang/resolve.ts';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const text = $derived(data.words);
	const titles = $derived(Object.fromEntries(data.pages.map((item) => [item.slug, item.title])));
</script>

<Meta title={text.title} description={text.description} />

<h1>{text.heading}</h1>
<h2>{text.guides}</h2>
<dl>
	{#each data.guideList as item (item.id)}
		<dt><a href={href(item.path)}>{item.title}</a></dt>
		<dd>{item.summary}</dd>
	{/each}
</dl>
<h2>{text.using}</h2>
<dl>
	{#each DOCS as id (id)}
		<dt><a href={href(docPath(data.lang, id))}>{titles[id]}</a></dt>
		<dd>{text.pages[id].summary}</dd>
	{/each}
</dl>

<style>
	h2 {
		margin-top: 2.5rem;
		font-size: 1.5rem;
	}

	dl {
		margin-top: 1.25rem;
		border-top: 1px solid var(--line);
	}

	dt {
		padding-top: 1rem;
		font-size: 1.1875rem;
		font-weight: 600;
	}

	dd {
		margin: 0;
		padding: 0.25rem 0 1rem;
		border-bottom: 1px solid var(--line);
		max-width: none;
		color: var(--ink-2);
	}
</style>
