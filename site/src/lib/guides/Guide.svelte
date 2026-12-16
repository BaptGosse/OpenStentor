<script lang="ts">
	import { link } from '#lib/link.ts';
	import Meta from '#lib/components/Meta.svelte';
	import { typo } from '#lib/i18n.ts';
	import type { Language } from '#lib/seo.ts';
	import { article, breadcrumbs } from '#lib/structured.ts';
	import Inline from './Inline.svelte';
	import { guide, guidePath, GUIDES, indexPath, plain, words, type GuideId } from './index.ts';

	let { lang, id }: { lang: Language; id: GuideId } = $props();

	const page = $derived(guide(lang, id));
	const text = $derived(words(lang));
	const path = $derived(guidePath(lang, id));
	const other = $derived<Language>(lang === 'fr' ? 'en' : 'fr');
	const others = $derived(GUIDES.filter((candidate) => candidate !== id));
	const href = (code: Language, guideId: GuideId) => link(code === 'fr' ? '/fr/guides/[slug]' : '/guides/[slug]', { slug: guide(code, guideId).slug });
	const list = $derived(link(lang === 'fr' ? '/fr/guides' : '/guides'));
	const home = $derived(link(lang === 'fr' ? '/fr' : '/'));
	const seoTitle = $derived(typo(page.seoTitle, lang));
	const description = $derived(typo(page.description, lang));
	const modified = $derived(new Intl.DateTimeFormat(lang === 'fr' ? 'fr-FR' : 'en-GB', { dateStyle: 'long' }).format(new Date(page.modified)));
</script>

<Meta
	title={seoTitle}
	{description}
	{lang}
	type="article"
	alternates={{ en: guidePath('en', id), fr: guidePath('fr', id) }}
	data={[
		article(lang, page.title, page.description, path, page.published, page.modified),
		breadcrumbs([
			{ name: text.home, path: lang === 'fr' ? '/fr/' : '/' },
			{ name: text.guides, path: indexPath(lang) },
			{ name: page.title, path }
		])
	]}
/>

<div class="page">
	<article>
		<nav class="crumbs" aria-label={lang === 'fr' ? 'Fil d’Ariane' : 'Breadcrumb'}>
			<a href={home}>{text.home}</a><span aria-hidden="true">/</span><a href={list}>{text.guides}</a>
		</nav>
		<h1>{typo(page.title, lang)}</h1>
		<p class="lead"><Inline text={page.lead} {lang} /></p>
		<p class="meta">{typo(`${text.checked}${lang === 'fr' ? ' :' : ':'}`, lang)} <time datetime={page.modified}>{modified}</time>.
			<a href={href(other, id)} hreflang={other} lang={other}>{other === 'fr' ? 'Français' : 'English'}</a></p>

		<nav class="contents" aria-label={text.onThisPage}>
			<ul>
				{#each page.sections as section (section.id)}
					<li><a href={`#${section.id}`}>{typo(section.title, lang)}</a></li>
				{/each}
				<li><a href="#questions">{text.questions}</a></li>
			</ul>
		</nav>

		<div class="content">
			{#each page.sections as section (section.id)}
				<section aria-labelledby={section.id}>
					<h2 id={section.id}>{typo(section.title, lang)}</h2>
					{#each section.blocks as block, index (index)}
						{#if 'p' in block}
							<p><Inline text={block.p} {lang} /></p>
						{:else if 'ul' in block}
							<ul>{#each block.ul as item, i (i)}<li><Inline text={item} {lang} /></li>{/each}</ul>
						{:else if 'ol' in block}
							<ol>{#each block.ol as item, i (i)}<li><Inline text={item} {lang} /></li>{/each}</ol>
						{:else if 'code' in block}
							<pre><code>{block.code}</code></pre>
						{:else if 'note' in block}
							<p class="note"><Inline text={block.note} {lang} /></p>
						{:else}
							<div class="scroll">
								<table>
									<thead>
										<tr>{#each block.table.head as cell (cell)}<th scope="col">{typo(cell, lang)}</th>{/each}</tr>
									</thead>
									<tbody>
										{#each block.table.rows as row, r (r)}
											<tr>
												{#each row as cell, c (c)}
													{#if c === 0}<th scope="row"><Inline text={cell} {lang} /></th>{:else}<td><Inline text={cell} {lang} /></td>{/if}
												{/each}
											</tr>
										{/each}
									</tbody>
								</table>
							</div>
						{/if}
					{/each}
				</section>
			{/each}

			<section aria-labelledby="questions">
				<h2 id="questions">{text.questions}</h2>
				<dl>
					{#each page.questions as [question, answer] (question)}
						<dt>{typo(question, lang)}</dt>
						<dd><Inline text={answer} {lang} /></dd>
					{/each}
				</dl>
			</section>

			<section aria-labelledby="related">
				<h2 id="related">{text.related}</h2>
				<ul class="related">
					{#each others as other_id (other_id)}
						<li><a href={href(lang, other_id)}>{typo(guide(lang, other_id).title, lang)}</a> <span>{typo(guide(lang, other_id).summary, lang)}</span></li>
					{/each}
					<li><a href={list}>{text.back}</a></li>
				</ul>
				<p>{typo(text.moreText, lang)} <a href={link('/docs')}>{lang === 'fr' ? 'Aide (en anglais)' : 'Help'}</a>, <a href={link('/features')}>{lang === 'fr' ? 'Fonctions (en anglais)' : 'Features'}</a>.</p>
			</section>
		</div>

		<p class="status">{typo(text.status, lang)}</p>
		<p class="independence">{typo(text.independence, lang)}</p>
	</article>
</div>

<style>
	article {
		max-width: 50rem;
	}

	.crumbs {
		display: flex;
		gap: 0.5rem;
		margin-bottom: 1.5rem;
		color: var(--ink-2);
		font-size: 0.9375rem;
	}

	.crumbs a {
		color: var(--ink-2);
	}

	h1 {
		font-size: clamp(2rem, 1.4rem + 2.6vw, 3.25rem);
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
		padding-block: 0.125rem;
	}

	.content {
		margin-top: 1rem;
	}

	section {
		margin-top: 3rem;
	}

	section > * + * {
		margin-top: 1rem;
	}

	section > h2 + * {
		margin-top: 1.125rem;
	}

	ul,
	ol {
		max-width: 68ch;
		padding-inline-start: 1.25rem;
	}

	li + li {
		margin-top: 0.5rem;
	}

	.related {
		padding: 0;
		list-style: none;
	}

	.related span {
		display: block;
		color: var(--ink-2);
		font-size: 0.9375rem;
	}

	table :global(code) {
		white-space: nowrap;
	}

	th[scope='row'] {
		font-weight: 500;
	}

	.note {
		padding: 1rem 1.25rem;
		border-inline-start: 3px solid var(--link);
		border-radius: 4px;
		background: var(--mist);
	}

	dt {
		margin-top: 1.5rem;
		font-weight: 600;
	}

	dd {
		margin: 0.25rem 0 0;
		max-width: 68ch;
	}

	.status {
		margin-top: 3.5rem;
		padding-top: 1.25rem;
		border-top: 1px solid var(--line);
		color: var(--ink-2);
		font-size: 0.9375rem;
	}

	.independence {
		margin-top: 0.75rem;
		color: var(--ink-2);
		font-size: 0.9375rem;
	}
</style>
