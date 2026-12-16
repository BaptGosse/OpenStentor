<script lang="ts">
	import { page } from '$app/state';
	import { SITE_URL } from '#lib/config.ts';

	let { title, description }: { title: string; description: string } = $props();

	const full = $derived(title === 'OpenCaster' ? title : `${title} | OpenCaster`);
	const url = $derived(`${new URL(SITE_URL).origin}${page.url.pathname}`);
</script>

<svelte:head>
	<title>{full}</title>
	<meta name="description" content={description} />
	<meta property="og:title" content={full} />
	<meta property="og:description" content={description} />
	<meta property="og:type" content="website" />
	<meta property="og:url" content={url} />
	<link rel="canonical" href={url} />
</svelte:head>
