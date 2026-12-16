<script lang="ts">
	import { link } from '#lib/link.ts';
	import Meta from '#lib/components/Meta.svelte';
	import Inline from '#lib/guides/Inline.svelte';
	import { typo } from '#lib/i18n.ts';
	import type { Language } from '#lib/seo.ts';
	import { legalPath, MODIFIED, notice } from './index.ts';

	let { lang }: { lang: Language } = $props();

	const page = $derived(notice(lang));
	const other = $derived<Language>(lang === 'fr' ? 'en' : 'fr');
	const modified = $derived(new Intl.DateTimeFormat(lang === 'fr' ? 'fr-FR' : 'en-GB', { dateStyle: 'long' }).format(new Date(MODIFIED)));
</script>

<Meta title={page.seoTitle} description={page.description} {lang} alternates={{ en: legalPath('en'), fr: legalPath('fr') }} />

<div class="page">
	<article>
		<nav class="crumbs" aria-label={lang === 'fr' ? 'Fil d’Ariane' : 'Breadcrumb'}>
			<a href={link(lang === 'fr' ? '/fr' : '/')}>{page.home}</a>
		</nav>
		<h1>{page.title}</h1>
		<p class="lead">{typo(page.lead, lang)}</p>
		<p class="meta">{typo(lang === 'fr' ? `${page.updated} :` : `${page.updated}:`, lang)} <time datetime={MODIFIED}>{modified}</time>.
			<a href={link(other === 'fr' ? '/fr/mentions-legales' : '/legal')} hreflang={other} lang={other}>{other === 'fr' ? 'Français' : 'English'}</a></p>

		<nav class="contents" aria-label={page.onThisPage}>
			<ul>
				{#each page.sections as section (section.id)}
					<li><a href={`#${section.id}`}>{typo(section.title, lang)}</a></li>
				{/each}
			</ul>
		</nav>

		{#each page.sections as section (section.id)}
			<section aria-labelledby={section.id}>
				<h2 id={section.id}>{typo(section.title, lang)}</h2>
				{#each section.blocks as block, index (index)}
					{#if 'p' in block}
						<p><Inline text={block.p} {lang} /></p>
					{:else if 'ul' in block}
						<ul>{#each block.ul as item, i (i)}<li><Inline text={item} {lang} /></li>{/each}</ul>
					{:else}
						<dl>
							{#each block.facts as [term, text] (term)}
								<div><dt>{typo(term, lang)}</dt><dd><Inline {text} {lang} /></dd></div>
							{/each}
						</dl>
					{/if}
				{/each}
			</section>
		{/each}

		<p class="languages">{typo(page.languages, lang)}</p>
	</article>
</div>

<style>
	article {
		max-width: 50rem;
	}

	.crumbs {
		margin-bottom: 1.5rem;
		font-size: 0.9375rem;
	}

	.crumbs a {
		color: var(--ink-2);
	}

	h1 {
		font-size: clamp(2rem, 1.4rem + 2.6vw, 3.25rem);
	}

	h2 {
		font-size: clamp(1.375rem, 1.2rem + 0.7vw, 1.75rem);
	}

	.meta {
		margin-top: 1rem;
		color: var(--ink-2);
		font-size: 0.9375rem;
	}

	.contents ul {
		columns: 2 16rem;
		margin: 2rem 0 0;
		padding: 1.125rem 1.375rem;
		border-radius: 14px;
		background: var(--mist);
		list-style: none;
		font-size: 0.9375rem;
	}

	.contents li {
		margin: 0;
		padding-block: 0.125rem;
	}

	section {
		margin-top: 2.75rem;
	}

	section > * + * {
		margin-top: 1rem;
	}

	section ul {
		max-width: 68ch;
		padding-inline-start: 1.25rem;
	}

	li + li {
		margin-top: 0.5rem;
	}

	dl > div {
		display: grid;
		grid-template-columns: 12rem 1fr;
		gap: 0.125rem 1.25rem;
		padding-block: 0.625rem;
		border-top: 1px solid var(--line);
	}

	dt {
		font-weight: 600;
	}

	dd {
		margin: 0;
		overflow-wrap: anywhere;
	}

	section :global(code) {
		white-space: nowrap;
	}

	.languages {
		margin-top: 3.5rem;
		padding-top: 1.25rem;
		border-top: 1px solid var(--line);
		color: var(--ink-2);
		font-size: 0.9375rem;
	}

	@media (max-width: 40rem) {
		dl > div {
			grid-template-columns: 1fr;
		}
	}
</style>
