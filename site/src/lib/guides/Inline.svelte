<script lang="ts">
	import { link } from '#lib/link.ts';
	import { typo } from '#lib/i18n.ts';
	import type { Language } from '#lib/seo.ts';
	import { guide, pieces, GUIDES, type GuideId } from './index.ts';

	let { text, lang }: { text: string; lang: Language } = $props();

	/** A target of the guides: an address, another guide, or a page of the site, each with an optional anchor. */
	function target(href: string): string {
		if (/^(https?:|mailto:|#)/.test(href)) return href;
		const [name = '', anchor] = href.split('#');
		const hash = anchor ? `#${anchor}` : '';
		if (name.startsWith('guide:')) {
			const id = name.slice(6) as GuideId;
			const slug = GUIDES.includes(id) ? guide(lang, id).slug : '';
			return `${link(lang === 'fr' ? '/fr/guides/[slug]' : '/guides/[slug]', { slug })}${hash}`;
		}
		if (name.startsWith('docs:')) return `${link('/docs/[...slug]', { slug: name.slice(5) })}${hash}`;
		const pages = { features: link('/features'), downloads: link('/downloads'), docs: link('/docs'), tests: link('/tests'), licences: link('/licences.txt') } as Record<string, string>;
		return `${pages[name] ?? link('/')}${hash}`;
	}

	/** The pages that exist in English only: a French page says so on the link. */
	const english = (href: string) => lang === 'fr' && /^(features|downloads|docs|tests|licences)(:|#|$)/.test(href);

	const parts = $derived(pieces(text));
</script>

{#each parts as part, index (index)}
	{#if part.kind === 'code'}<code>{part.text}</code>
	{:else if part.kind === 'strong'}<strong>{typo(part.text, lang)}</strong>
	{:else if part.kind === 'link'}<a href={target(part.href)} rel={part.href.startsWith('http') ? 'noopener' : undefined} hreflang={english(part.href) ? 'en' : undefined}>{typo(part.text, lang)}{#if english(part.href)} (en anglais){/if}</a>
	{:else}{typo(part.text, lang)}{/if}
{/each}
