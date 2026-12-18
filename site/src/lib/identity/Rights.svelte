<script lang="ts">
	import { page } from '$app/state';
	import type { BrandCopy } from '#lib/lang/types.ts';
	import { SOURCE } from '#lib/config.ts';
	import { typo } from '#lib/i18n.ts';
	import { DEFAULT } from '#lib/lang/languages.ts';
	import { pathOf } from '#lib/lang/links.ts';
	import { href } from '#lib/lang/resolve.ts';

	let { text, lang }: { text: BrandCopy['rights']; lang: string } = $props();

	const full = SOURCE.file('TRADEMARKS.md');
	const licence = $derived(href(pathOf('licence', lang, page.data.offered)));
</script>

<section aria-labelledby="rights">
	<h2 id="rights">{typo(text.title, lang)}</h2>
	<p class="text">{typo(text.text, lang)}</p>
	<div>
		{#each [text.may, text.ask] as { title, items } (title)}
			<div>
				<h3>{typo(title, lang)}</h3>
				<ul>
					{#each items as item (item)}<li>{typo(item, lang)}</li>{/each}
				</ul>
			</div>
		{/each}
	</div>
	<ul class="more">
		<li><a href={licence}>{typo(text.licence, lang)}</a></li>
		{#if full}<li><a href={full}>{typo(text.more, lang)}</a>{#if lang !== DEFAULT}{` (${page.data.chrome.english})`}{/if}</li>{/if}
	</ul>
</section>

<style>
	section {
		padding: 0 max(var(--gutter), (100% - var(--wide)) / 2) clamp(5rem, 11vw, 9rem);
	}

	h2 {
		font-size: clamp(2rem, 1.4rem + 2.2vw, 3.25rem);
		line-height: 1.05;
	}

	.text {
		margin-top: 1.25rem;
		color: var(--ink-2);
		font-size: 1.1875rem;
	}

	div {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 2.5rem clamp(2rem, 5vw, 5rem);
		margin-top: 2.5rem;
	}

	div > div {
		display: block;
		margin: 0;
	}

	ul {
		margin-top: 1rem;
		padding: 0;
		list-style: none;
	}

	li {
		padding-block: 0.875rem;
		border-top: 1px solid var(--line);
	}

	.more {
		display: flex;
		flex-wrap: wrap;
		gap: 0.5rem 2rem;
		margin-top: 2rem;
	}

	.more li {
		padding: 0;
		border: 0;
	}

	@media (max-width: 46rem) {
		div {
			grid-template-columns: minmax(0, 1fr);
		}
	}
</style>
