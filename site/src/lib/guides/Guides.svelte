<script lang="ts">
	import { page } from '$app/state';
	import Meta from '#lib/components/Meta.svelte';
	import { typo } from '#lib/i18n.ts';
	import { guidePath, homePath, guidesPath } from '#lib/lang/paths.ts';
	import { href } from '#lib/lang/resolve.ts';
	import { breadcrumbs } from '#lib/structured.ts';
	import Inline from './Inline.svelte';
	import { GUIDES } from './index.ts';

	let { lang }: { lang: string } = $props();

	const bundle = $derived(page.data.guides);
	const chrome = $derived(page.data.chrome);
</script>

{#if bundle}
	{@const text = bundle.words}
	<Meta
		title={typo(bundle.indexTitle, lang)}
		description={text.guidesIntro}
		{lang}
		data={[breadcrumbs([{ name: text.home, path: homePath(lang) }, { name: text.guides, path: guidesPath(lang) }])]}
	/>

	<div class="page">
		<h1>{text.guides}</h1>
		<p class="lead">{typo(text.guidesIntro, lang)}</p>
		<dl>
			{#each GUIDES as id (id)}
				{@const item = bundle.library[id]}
				<dt><a href={href(guidePath(lang, item.slug))}>{typo(item.title, lang)}</a></dt>
				<dd>{typo(item.summary, lang)}</dd>
			{/each}
		</dl>
		<p class="more">{typo(text.moreText, lang)} <Inline text={`[${chrome.docs}](docs), [${chrome.features}](features).`} {lang} /></p>
		<p class="more">{typo(text.independence, lang)}</p>
	</div>
{/if}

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
