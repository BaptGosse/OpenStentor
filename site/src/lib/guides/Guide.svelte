<script lang="ts">
	import { page } from '$app/state';
	import Meta from '#lib/components/Meta.svelte';
	import { typo } from '#lib/i18n.ts';
	import { language } from '#lib/lang/languages.ts';
	import { fill } from '#lib/lang/plural.ts';
	import { guidePath, guidesPath, homePath } from '#lib/lang/paths.ts';
	import { href } from '#lib/lang/resolve.ts';
	import { article, breadcrumbs } from '#lib/structured.ts';
	import Inline from './Inline.svelte';
	import Sections from './Sections.svelte';
	import { GUIDES, type GuideId } from './index.ts';

	let { lang, id }: { lang: string; id: GuideId } = $props();

	const library = $derived(page.data.guides?.library);
	const text = $derived(page.data.guides?.words);
	const chrome = $derived(page.data.chrome);
	const guide = $derived(library?.[id]);
	const others = $derived(GUIDES.filter((candidate) => candidate !== id));
	const modified = $derived(guide ? new Intl.DateTimeFormat(language(lang).formats, { dateStyle: 'long' }).format(new Date(guide.modified)) : '');
</script>

{#if guide && library && text}
	<Meta
		title={typo(guide.seoTitle, lang)}
		description={guide.description}
		{lang}
		type="article"
		data={[
			article(lang, guide.title, guide.description, guidePath(lang, guide.slug), guide.published ?? guide.modified, guide.modified),
			breadcrumbs([
				{ name: text.home, path: homePath(lang) },
				{ name: text.guides, path: guidesPath(lang) },
				{ name: guide.title, path: guidePath(lang, guide.slug) }
			])
		]}
	/>

	<div class="page">
		<article>
			<nav class="crumbs" aria-label={chrome.breadcrumb}>
				<a href={href(homePath(lang))}>{text.home}</a><span aria-hidden="true">/</span><a href={href(guidesPath(lang))}>{text.guides}</a>
			</nav>
			<h1>{typo(guide.title, lang)}</h1>
			<p class="lead"><Inline text={guide.lead} {lang} /></p>
			<p class="meta"><time datetime={guide.modified}>{typo(fill(text.checkedOn, { date: modified }), lang)}</time></p>
			{#if guide.credit}<p class="credit">{typo(guide.credit, lang)}</p>{/if}

			<nav class="contents" aria-label={text.onThisPage}>
				<ul>
					{#each guide.sections as section (section.id)}
						<li><a href={`#${section.id}`}>{typo(section.title, lang)}</a></li>
					{/each}
					<li><a href="#questions">{text.questions}</a></li>
				</ul>
			</nav>

			<div class="content">
				<Sections sections={guide.sections} {lang} />

				<section aria-labelledby="questions">
					<h2 id="questions">{text.questions}</h2>
					<dl>
						{#each guide.questions as [question, answer] (question)}
							<dt>{typo(question, lang)}</dt>
							<dd><Inline text={answer} {lang} /></dd>
						{/each}
					</dl>
				</section>

				<section aria-labelledby="related">
					<h2 id="related">{text.related}</h2>
					<ul class="related">
						{#each others as other (other)}
							<li><a href={href(guidePath(lang, library[other].slug))}>{typo(library[other].title, lang)}</a> <span>{typo(library[other].summary, lang)}</span></li>
						{/each}
						<li><a href={href(guidesPath(lang))}>{text.back}</a></li>
					</ul>
					<p>{typo(text.moreText, lang)} <Inline text={`[${chrome.docs}](docs), [${chrome.features}](features).`} {lang} /></p>
				</section>
			</div>

			<p class="status">{typo(text.status, lang)}</p>
			<p class="independence">{typo(text.independence, lang)}</p>
		</article>
	</div>
{/if}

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

	.credit {
		margin-top: 0.5rem;
		color: var(--ink-2);
		font-size: 0.9375rem;
		max-width: 68ch;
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

	ul {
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
