<script lang="ts">
	import { page } from '$app/state';
	import { NAME } from '#lib/brand.ts';
	import { generated } from '#lib/generated.ts';
	import { typo } from '#lib/i18n.ts';
	import { DEFAULT, language, LANGUAGES } from '#lib/lang/languages.ts';
	import { basePath } from '#lib/lang/resolve.ts';
	import { address, jsonLd } from '#lib/seo.ts';

	interface Props {
		title: string;
		description: string;
		/** The language of the page: the one of its address when not given. */
		lang?: string;
		type?: 'website' | 'article';
		/** Stays out of the results of search engines, and still lets them follow its links. */
		noindex?: boolean;
		/** Structured data of the page. */
		data?: object[];
	}

	let { title, description, lang = page.data.lang, type = 'website', noindex = false, data = [] }: Props = $props();

	const base = basePath();
	const full = $derived(typo(title.includes(NAME) ? title : `${title} | ${NAME}`, lang));
	const summary = $derived(typo(description, lang));
	const url = $derived(address(page.url.pathname.slice(base.length) || '/'));
	/** The same page in each language that has it. */
	const versions = $derived(LANGUAGES.filter(({ code }) => page.data.alternates?.[code]));
	const here = $derived(language(lang));
	const picture = $derived(page.data.social);
	const image = $derived(picture ? address(generated(`stills/social-${picture}.jpg`)) : '');
</script>

<svelte:head>
	<title>{full}</title>
	<meta name="description" content={summary} />
	{#if noindex}<meta name="robots" content="noindex,follow" />{/if}
	<link rel="canonical" href={url} />
	{#if versions.length > 1}
		{#each versions as { code, tag } (code)}
			<link rel="alternate" hreflang={tag} href={address(page.data.alternates?.[code] ?? '/')} />
		{/each}
		{#if page.data.alternates?.[DEFAULT]}<link rel="alternate" hreflang="x-default" href={address(page.data.alternates[DEFAULT])} />{/if}
	{/if}
	<meta property="og:site_name" content={NAME} />
	<meta property="og:title" content={full} />
	<meta property="og:description" content={summary} />
	<meta property="og:type" content={type} />
	<meta property="og:url" content={url} />
	<meta property="og:locale" content={here.locale} />
	{#each versions.filter(({ code }) => code !== lang) as { code, locale } (code)}<meta property="og:locale:alternate" content={locale} />{/each}
	{#if picture}
		<meta property="og:image" content={image} />
		<meta property="og:image:type" content="image/jpeg" />
		<meta property="og:image:width" content="1200" />
		<meta property="og:image:height" content="630" />
		<meta property="og:image:alt" content={page.data.chrome.social} />
		<meta name="twitter:card" content="summary_large_image" />
		<meta name="twitter:title" content={full} />
		<meta name="twitter:description" content={summary} />
		<meta name="twitter:image" content={image} />
		<meta name="twitter:image:alt" content={page.data.chrome.social} />
	{/if}
	{#each data as item, index (index)}
		<!-- eslint-disable-next-line svelte/no-at-html-tags -- structured data built here, `<` escaped -->
		{@html `<script type="application/ld+json">${jsonLd(item)}</script>`}
	{/each}
</svelte:head>
