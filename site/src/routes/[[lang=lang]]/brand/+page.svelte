<script lang="ts">
	import Aside from '#lib/identity/Aside.svelte';
	import Colours from '#lib/identity/Colours.svelte';
	import Files from '#lib/identity/Files.svelte';
	import Rights from '#lib/identity/Rights.svelte';
	import Rules from '#lib/identity/Rules.svelte';
	import Story from '#lib/identity/Story.svelte';
	import Typeface from '#lib/identity/Typeface.svelte';
	import Meta from '#lib/components/Meta.svelte';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const text = $derived(data.brand);
</script>

<Meta title={text.title} description={text.description} />

<div class="brand">
	<Story {text} lang={data.lang} weight={data.weights.archive} />
	<Aside text={text.aside} lang={data.lang} />
	<Colours text={text.colours} lang={data.lang} />
	<Typeface text={text.typeface} lang={data.lang} />
	<Files text={text.files} lang={data.lang} weights={data.weights} />
	<Rules text={text.rules} lang={data.lang} />
	<Rights text={text.rights} lang={data.lang} />
</div>

<style>
	/* A page about a name does not cut it at the end of a line. */
	.brand :global(:is(h1, h2, h3, p, li)) {
		hyphens: manual;
	}
</style>
