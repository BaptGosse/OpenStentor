<script lang="ts">
	import { page } from '$app/state';
	import Meta from '#lib/components/Meta.svelte';
	import { SOURCE } from '#lib/config.ts';
	import { KINDS } from '#lib/credits.ts';
	import { typo } from '#lib/i18n.ts';
	import { DEFAULT } from '#lib/lang/languages.ts';
	import { href } from '#lib/lang/resolve.ts';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const text = $derived(data.credits);
	const lang = $derived(data.lang);
	const groups = $derived(KINDS.map((kind) => ({ kind, works: data.works.filter((work) => work.kind === kind) })).filter(({ works }) => works.length > 0));
	const list = SOURCE.file('CREDITS.md');
	const shown = (address: string) => address.replace(/^https:\/\/(www\.)?/, '').replace(/\b([0-9a-f]{7})[0-9a-f]{33}\b/, '$1');
</script>

<Meta title={text.title} description={text.description} />

<div class="page credits">
	<h1>{typo(text.heading, lang)}</h1>
	<p class="lead">{typo(text.lead, lang)}</p>
	<div class="file">
		<a class="action" href={href('/licences.txt')} download="licences.txt" type="text/plain">
			<svg viewBox="0 0 16 16" width="18" height="18" aria-hidden="true"><path d="M8 2v8M4.5 7 8 10.5 11.5 7M3 13.5h10" /></svg>
			{typo(text.download, lang)}
		</a>
		<p>{typo(text.downloadText, lang)}</p>
	</div>

	{#each groups as { kind, works } (kind)}
		<section aria-labelledby={kind}>
			<h2 id={kind}>{typo(text.kinds[kind], lang)} <span>{works.length}</span></h2>
			<ul>
				{#each works as work (work.id)}
					<li id={work.id}>
						<div class="what">
							<h3 translate="no">{work.name}</h3>
							<p>{typo(text.uses[work.id], lang)}</p>
						</div>
						<dl>
							<div><dt>{typo(text.version, lang)}</dt><dd translate="no"><code>{work.version}</code></dd></div>
							<div><dt>{typo(text.author, lang)}</dt><dd translate="no">{work.author}</dd></div>
							<div><dt>{typo(text.licence, lang)}</dt><dd translate="no">{work.licence}</dd></div>
							<div><dt>{typo(text.source, lang)}</dt><dd><a href={work.source} rel="noopener">{shown(work.source)}</a></dd></div>
						</dl>
						<details>
							<summary>{typo(text.read, lang)}</summary>
							<pre lang="en" translate="no">{work.text}</pre>
						</details>
					</li>
				{/each}
			</ul>
		</section>
	{/each}

	{#if list}
		<p class="app">{typo(text.app, lang)} <a href={list}>CREDITS.md</a>{lang === DEFAULT ? '' : ` (${page.data.chrome.english})`}.</p>
	{/if}
</div>

<style>
	.credits :global(:is(h1, h2, h3, p, li)) {
		hyphens: manual;
	}

	h1 {
		max-width: 18ch;
	}

	.file {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.75rem 1.25rem;
		margin-top: 2rem;
	}

	.file .action {
		gap: 0.5rem;
		padding: 0.625rem 1.25rem;
	}

	.file svg {
		fill: none;
		stroke: currentColor;
		stroke-width: 1.8;
		stroke-linecap: round;
		stroke-linejoin: round;
	}

	.file p {
		color: var(--ink-2);
		font-size: 0.9375rem;
	}

	section {
		margin-top: clamp(3.5rem, 8vw, 5.5rem);
	}

	h2 span {
		color: var(--ink-2);
		font-weight: 400;
	}

	ul {
		margin-top: 1.25rem;
		padding: 0;
		list-style: none;
		border-bottom: 1px solid var(--line);
	}

	li {
		display: grid;
		grid-template-columns: minmax(0, 1fr) minmax(0, 1.5fr);
		gap: 0.75rem clamp(2rem, 5vw, 5rem);
		padding-block: 1.5rem;
		border-top: 1px solid var(--line);
		scroll-margin-top: calc(var(--bar) + 1rem);
	}

	h3 {
		font-size: 1.375rem;
	}

	.what p {
		margin-top: 0.375rem;
		color: var(--ink-2);
	}

	dl {
		display: grid;
		gap: 0.25rem;
		margin: 0;
		font-size: 0.9375rem;
	}

	dl > div {
		display: grid;
		grid-template-columns: 6.5rem minmax(0, 1fr);
		gap: 1rem;
	}

	dt {
		color: var(--ink-2);
	}

	dd {
		margin: 0;
		overflow-wrap: anywhere;
	}

	dd code {
		font-size: 0.875rem;
	}

	details {
		grid-column: 2;
		font-size: 0.9375rem;
	}

	summary {
		width: fit-content;
		color: var(--link);
		cursor: pointer;
	}

	summary:hover {
		text-decoration: underline;
	}

	pre {
		max-height: 26rem;
		margin-top: 0.75rem;
		overflow: auto;
		font-size: 0.8125rem;
		line-height: 1.55;
		white-space: pre-wrap;
		overflow-wrap: anywhere;
	}

	.app {
		margin-top: 3.5rem;
		color: var(--ink-2);
	}

	@media (max-width: 46rem) {
		li {
			grid-template-columns: minmax(0, 1fr);
		}

		details {
			grid-column: 1;
		}

		dl > div {
			grid-template-columns: 5.5rem minmax(0, 1fr);
		}
	}
</style>
