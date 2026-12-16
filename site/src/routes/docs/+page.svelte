<script lang="ts">
	import { COMPATIBLE, NAME } from '#lib/brand.ts';
	import { link } from '#lib/link.ts';
	import Meta from '#lib/components/Meta.svelte';
	import { guide, GUIDES } from '#lib/guides/index.ts';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
</script>

<Meta title={`${NAME} help: guides, installation and automation`} description={`Guides for the ${COMPATIBLE} on Linux, how to install and use ${NAME}, automation, and the values that RØDE documents for the console.`} />

<h1>Help</h1>
<h2>Guides</h2>
<dl>
	{#each GUIDES as id (id)}
		{@const item = guide('en', id)}
		<dt><a href={link('/guides/[slug]', { slug: item.slug })}>{item.title}</a></dt>
		<dd>{item.summary}</dd>
	{/each}
</dl>
<h2>Reference</h2>
<dl>
	{#each data.pages as item (item.slug)}
		<dt><a href={link('/docs/[...slug]', { slug: item.slug })}>{item.title}</a></dt>
		<dd>{item.summary}</dd>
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
