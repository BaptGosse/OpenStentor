<script lang="ts">
	import { link } from '#lib/link.ts';
	import Meta from '#lib/components/Meta.svelte';
	import { typo } from '#lib/i18n.ts';
	import type { Language } from '#lib/seo.ts';
	import { breadcrumbs } from '#lib/structured.ts';
	import { guide, GUIDES, indexPath, words } from './index.ts';

	let { lang }: { lang: Language } = $props();

	const text = $derived(words(lang));
	const title = $derived(lang === 'fr' ? 'Guides : la RØDECaster Pro II sur l’ordinateur' : 'Guides: the RØDECaster Pro II on your computer');
	const description = $derived(typo(text.guidesIntro, lang));
</script>

<Meta
	title={typo(title, lang)}
	{description}
	{lang}
	alternates={{ en: indexPath('en'), fr: indexPath('fr') }}
	data={[breadcrumbs([{ name: text.home, path: lang === 'fr' ? '/fr/' : '/' }, { name: text.guides, path: indexPath(lang) }])]}
/>

<div class="page">
	<h1>{text.guides}</h1>
	<p class="lead">{typo(text.guidesIntro, lang)}</p>
	<dl>
		{#each GUIDES as id (id)}
			{@const item = guide(lang, id)}
			<dt><a href={link(lang === 'fr' ? '/fr/guides/[slug]' : '/guides/[slug]', { slug: item.slug })}>{typo(item.title, lang)}</a></dt>
			<dd>{typo(item.summary, lang)}</dd>
		{/each}
	</dl>
	<p class="more">{typo(text.moreText, lang)} <a href={link('/docs')}>{lang === 'fr' ? 'Aide (en anglais)' : 'Help'}</a>, <a href={link('/features')}>{lang === 'fr' ? 'Fonctions (en anglais)' : 'Features'}</a>.</p>
	<p class="more">{typo(text.independence, lang)}</p>
</div>

<style>
	dl {
		margin-top: 2.5rem;
		border-top: 1px solid var(--line);
	}

	dt {
		padding-top: 1.125rem;
		font-size: 1.3125rem;
		font-weight: 600;
	}

	dd {
		margin: 0.25rem 0 0;
		padding-bottom: 1.125rem;
		border-bottom: 1px solid var(--line);
		max-width: none;
		color: var(--ink-2);
	}

	.more {
		margin-top: 2rem;
		color: var(--ink-2);
		font-size: 0.9375rem;
	}
</style>
