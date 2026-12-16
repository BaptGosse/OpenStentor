<script lang="ts">
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import { NAME } from '#lib/brand.ts';
	import { generated } from '#lib/generated.ts';
	import { typo } from '#lib/i18n.ts';
	import { address, jsonLd, SOCIAL_ALT, type Language } from '#lib/seo.ts';

	interface Props {
		title: string;
		description: string;
		lang?: Language;
		/** The same page in each language, as paths of the site. */
		alternates?: Partial<Record<Language, string>>;
		type?: 'website' | 'article';
		/** Stays out of the results of search engines, and still lets them follow its links. */
		noindex?: boolean;
		/** Structured data of the page. */
		data?: object[];
	}

	let { title, description, lang = 'en', alternates, type = 'website', noindex = false, data = [] }: Props = $props();

	const base = resolve('/').replace(/\/$/, '');
	const full = $derived(typo(title.includes(NAME) ? title : `${title} | ${NAME}`, lang));
	const summary = $derived(typo(description, lang));
	const url = $derived(address(page.url.pathname.slice(base.length) || '/'));
	const languages = $derived((['en', 'fr'] as const).filter((code) => alternates?.[code]));
	const image = $derived(address(generated(`stills/social-${lang}.jpg`)));
</script>

<svelte:head>
	<title>{full}</title>
	<meta name="description" content={summary} />
	{#if noindex}<meta name="robots" content="noindex,follow" />{/if}
	<link rel="canonical" href={url} />
	{#each languages as code (code)}
		<link rel="alternate" hreflang={code} href={address(alternates?.[code] ?? '/')} />
	{/each}
	{#if alternates?.en}<link rel="alternate" hreflang="x-default" href={address(alternates.en)} />{/if}
	<meta property="og:site_name" content={NAME} />
	<meta property="og:title" content={full} />
	<meta property="og:description" content={summary} />
	<meta property="og:type" content={type} />
	<meta property="og:url" content={url} />
	<meta property="og:locale" content={lang === 'fr' ? 'fr_FR' : 'en_GB'} />
	{#if alternates?.[lang === 'fr' ? 'en' : 'fr']}<meta property="og:locale:alternate" content={lang === 'fr' ? 'en_GB' : 'fr_FR'} />{/if}
	{#if page.data['social']}
		<meta property="og:image" content={image} />
		<meta property="og:image:type" content="image/jpeg" />
		<meta property="og:image:width" content="1200" />
		<meta property="og:image:height" content="630" />
		<meta property="og:image:alt" content={SOCIAL_ALT[lang]} />
		<meta name="twitter:card" content="summary_large_image" />
		<meta name="twitter:title" content={full} />
		<meta name="twitter:description" content={summary} />
		<meta name="twitter:image" content={image} />
		<meta name="twitter:image:alt" content={SOCIAL_ALT[lang]} />
	{/if}
	{#each data as item, index (index)}
		<!-- eslint-disable-next-line svelte/no-at-html-tags -- structured data built here, `<` escaped -->
		{@html `<script type="application/ld+json">${jsonLd(item)}</script>`}
	{/each}
</svelte:head>
