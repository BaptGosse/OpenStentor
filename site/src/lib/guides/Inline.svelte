<script lang="ts">
	import { page } from '$app/state';
	import { href } from '#lib/lang/resolve.ts';
	import { pathOf } from '#lib/lang/links.ts';
	import { guidePath } from '#lib/lang/paths.ts';
	import { typo } from '#lib/i18n.ts';
	import { GUIDES, pieces, type GuideId } from './index.ts';

	let { text, lang, offered = page.data.offered }: { text: string; lang: string; offered?: typeof page.data.offered } = $props();

	/** A target of the texts: an address, another guide, or a page of the site, each with an optional anchor. */
	function target(link: string): string {
		if (/^(https?:|mailto:|#)/.test(link)) return link;
		const [name = '', anchor] = link.split('#');
		const hash = anchor ? `#${anchor}` : '';
		if (name.startsWith('guide:')) {
			const id = name.slice(6) as GuideId;
			const { lang: reading, slugs } = page.data.guideLinks;
			return `${href(guidePath(reading, GUIDES.includes(id) ? slugs[id] : ''))}${hash}`;
		}
		return `${href(pathOf(name, lang, offered))}${hash}`;
	}

	const parts = $derived(pieces(text));
</script>

{#each parts as part, index (index)}
	{#if part.kind === 'code'}<code>{part.text}</code>
	{:else if part.kind === 'strong'}<strong>{typo(part.text, lang)}</strong>
	{:else if part.kind === 'link'}<a href={target(part.href)} rel={part.href.startsWith('http') ? 'noopener' : undefined}>{typo(part.text, lang)}</a>
	{:else}{typo(part.text, lang)}{/if}
{/each}
