<script lang="ts">
	import { COMPATIBLE, NAME } from '#lib/brand.ts';
	import { resolve } from '$app/paths';
	import Meta from '#lib/components/Meta.svelte';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
</script>

<Meta title="Docs" description={`Installing and using ${NAME}, and what is known about the ${COMPATIBLE} protocol.`} />

<h1>Docs</h1>
<dl>
	{#each data.pages as item (item.slug)}
		<dt><a href={resolve('/docs/[...slug]', { slug: item.slug })}>{item.title}</a></dt>
		<dd>{item.summary}</dd>
	{/each}
</dl>

<style>
	dl {
		margin-top: 2rem;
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
