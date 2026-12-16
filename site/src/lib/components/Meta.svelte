<script lang="ts">
	import { page } from '$app/state';
	import { NAME } from '#lib/brand.ts';
	import { generated } from '#lib/generated.ts';
	import { SITE_URL } from '#lib/config.ts';

	let { title, description, lang = 'en' }: { title: string; description: string; lang?: 'en' | 'fr' } = $props();

	const full = $derived(title.startsWith(NAME) ? title : `${title} | ${NAME}`);
	const origin = new URL(SITE_URL).origin;
	const url = $derived(`${origin}${page.url.pathname}`);
</script>

<svelte:head>
	<title>{full}</title>
	<meta name="description" content={description} />
	<meta property="og:title" content={full} />
	<meta property="og:description" content={description} />
	<meta property="og:type" content="website" />
	<meta property="og:url" content={url} />
	<meta property="og:locale" content={lang === 'fr' ? 'fr_FR' : 'en_GB'} />
	{#if page.data['social']}
		<meta property="og:image" content={`${origin}${generated(`stills/social-${lang}.jpg`)}`} />
		<meta name="twitter:card" content="summary_large_image" />
	{/if}
	<link rel="canonical" href={url} />
</svelte:head>
