<script lang="ts">
	import { page } from '$app/state';
	import Meta from '#lib/components/Meta.svelte';
	import Inline from '#lib/guides/Inline.svelte';
	import { LICENCE_URL, SOURCE } from '#lib/config.ts';
	import { typo } from '#lib/i18n.ts';
	import { DEFAULT } from '#lib/lang/languages.ts';
	import { fill } from '#lib/lang/plural.ts';
	import { EXAMPLES, HOLDER, MPL_FAQ, type ExampleId, type Verdict } from '#lib/licence.ts';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const text = $derived(data.licence);
	const lang = $derived(data.lang);
	const english = $derived(lang === DEFAULT ? '' : ` (${page.data.chrome.english})`);
	const cases = Object.entries(EXAMPLES) as [ExampleId, Verdict][];
	const trademarks = SOURCE.file('TRADEMARKS.md');
	const texts = $derived([
		{ href: SOURCE.file('LICENSE') ?? LICENCE_URL, label: text.texts.licence },
		{ href: MPL_FAQ, label: text.texts.faq },
		...(trademarks ? [{ href: trademarks, label: text.texts.trademarks }] : [])
	]);
</script>

<Meta title={text.title} description={text.description} />

<div class="page licence">
	<h1>{typo(text.heading, lang)}</h1>
	<p class="lead">{typo(text.lead, lang)}</p>
	<p class="advice">{typo(text.advice, lang)}</p>

	<section aria-labelledby="mpl">
		<h2 id="mpl">{typo(text.mpl.title, lang)}</h2>
		<p class="text">{typo(text.mpl.text, lang)}</p>
		<div class="grid">
			<div>
				<h3>{typo(text.mpl.may.title, lang)}</h3>
				<ul class="rows">
					{#each text.mpl.may.items as item (item)}<li><Inline text={item} {lang} /></li>{/each}
				</ul>
			</div>
			<div>
				<h3>{typo(text.mpl.asks.title, lang)}</h3>
				<p class="note">{typo(text.mpl.asks.text, lang)}</p>
				<ul class="rows">
					{#each text.mpl.asks.items as item (item)}<li><Inline text={item} {lang} /></li>{/each}
				</ul>
			</div>
			<div class="whole">
				<h3>{typo(text.mpl.not.title, lang)}</h3>
				<ul class="rows two">
					{#each text.mpl.not.items as item (item)}<li><Inline text={item} {lang} /></li>{/each}
				</ul>
			</div>
		</div>
	</section>

	<section aria-labelledby="reserved">
		<h2 id="reserved">{typo(text.reserved.title, lang)}</h2>
		<p class="text"><Inline text={fill(text.reserved.text, { holder: HOLDER })} {lang} /></p>
		<ul class="signs">
			{#each text.reserved.items as item (item)}<li><Inline text={item} {lang} /></li>{/each}
		</ul>
		<p class="aside"><Inline text={text.reserved.tokens} {lang} /></p>
		<p class="aside">{typo(text.reserved.consoles, lang)}</p>
	</section>

	<section aria-labelledby="examples">
		<h2 id="examples">{typo(text.examples.title, lang)}</h2>
		<p class="text"><Inline text={text.examples.text} {lang} /></p>
		<ul class="cases">
			{#each cases as [id, verdict] (id)}
				<li>
					<p class={['verdict', verdict]}>
						<svg viewBox="0 0 14 14" width="14" height="14" aria-hidden="true">
							<rect x="1.5" y="1.5" width="11" height="11" rx="3" />
							{#if verdict === 'if'}<path d="M7 1.5H4.5a3 3 0 0 0-3 3v5a3 3 0 0 0 3 3H7z" />{/if}
						</svg>
						{typo(text.examples.verdicts[verdict], lang)}
					</p>
					<div>
						<h3>{typo(text.examples.cases[id].case, lang)}</h3>
						<p><Inline text={text.examples.cases[id].answer} {lang} /></p>
					</div>
				</li>
			{/each}
		</ul>
	</section>

	<section aria-labelledby="texts">
		<h2 id="texts">{typo(text.texts.title, lang)}</h2>
		<ul class="texts">
			{#each texts as link (link.href)}
				<li><a href={link.href}><Inline text={link.label} {lang} /></a>{english}</li>
			{/each}
		</ul>
		<p class="aside"><Inline text={text.texts.credits} {lang} /></p>
	</section>
</div>

<style>
	.licence :global(:is(h1, h2, h3, p, li)) {
		hyphens: manual;
	}

	h1 {
		max-width: 16ch;
	}

	.advice {
		margin-top: 1.5rem;
		padding-top: 1rem;
		border-top: 1px solid var(--line);
		max-width: 60ch;
		color: var(--ink-2);
		font-size: 0.9375rem;
	}

	section {
		margin-top: clamp(4rem, 9vw, 6.5rem);
	}

	.text {
		margin-top: 1rem;
		color: var(--ink-2);
		font-size: 1.1875rem;
	}

	h3 {
		font-size: 1.125rem;
	}

	.grid {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 3rem clamp(2rem, 5vw, 5rem);
		margin-top: 2.5rem;
	}

	.whole {
		grid-column: 1 / -1;
	}

	.note {
		margin-top: 0.5rem;
		color: var(--ink-2);
	}

	.rows {
		margin-top: 1rem;
		padding: 0;
		list-style: none;
	}

	.rows li {
		padding-block: 0.875rem;
		border-top: 1px solid var(--line);
	}

	.rows.two {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		column-gap: clamp(2rem, 5vw, 5rem);
	}

	.signs {
		margin-top: 2rem;
		padding: 0;
		list-style: none;
		border-bottom: 1px solid var(--line);
	}

	.signs li {
		padding-block: 0.875rem;
		border-top: 1px solid var(--line);
		font-size: clamp(1.1875rem, 1.05rem + 0.6vw, 1.5rem);
		font-weight: 600;
		letter-spacing: -0.01em;
		line-height: 1.3;
	}

	.signs :global(code) {
		font-size: 0.8em;
		font-weight: 400;
	}

	.aside {
		margin-top: 1.25rem;
		color: var(--ink-2);
	}

	.cases {
		margin-top: 2rem;
		padding: 0;
		list-style: none;
		border-bottom: 1px solid var(--line);
	}

	.cases li {
		display: grid;
		grid-template-columns: 10rem minmax(0, 1fr);
		gap: 0.375rem 2rem;
		padding-block: 1.25rem;
		border-top: 1px solid var(--line);
	}

	.cases h3 {
		font-size: 1.125rem;
		line-height: 1.3;
	}

	.cases h3 + p {
		margin-top: 0.375rem;
		color: var(--ink-2);
	}

	.verdict {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		height: fit-content;
		font-weight: 600;
		line-height: 1.3;
	}

	.verdict svg {
		flex: none;
		stroke-width: 1.4;
	}

	.yes rect {
		fill: var(--passed);
		stroke: var(--passed);
	}

	.if rect {
		fill: none;
		stroke: var(--passed);
	}

	.if path {
		fill: var(--passed);
	}

	.ask rect {
		fill: none;
		stroke: var(--edge);
	}

	.texts {
		margin-top: 1.5rem;
		padding: 0;
		list-style: none;
	}

	.texts li {
		padding-block: 0.75rem;
		border-top: 1px solid var(--line);
		color: var(--ink-2);
	}

	.texts li:last-child {
		border-bottom: 1px solid var(--line);
	}

	.texts a {
		font-size: 1.125rem;
		font-weight: 600;
	}

	@media (max-width: 46rem) {
		.grid,
		.rows.two {
			grid-template-columns: minmax(0, 1fr);
		}

		.cases li {
			grid-template-columns: minmax(0, 1fr);
		}
	}
</style>
