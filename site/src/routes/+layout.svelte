<script lang="ts">
	import '../app.css';
	import type { Snippet } from 'svelte';
	import { afterNavigate } from '$app/navigation';
	import { page } from '$app/state';
	import LanguageList from '#lib/components/LanguageList.svelte';
	import LanguageMenu from '#lib/components/LanguageMenu.svelte';
	import ThemeMenu from '#lib/components/ThemeMenu.svelte';
	import Motto from '#lib/components/Motto.svelte';
	import { NAME } from '#lib/brand.ts';
	import { LICENCE_URL, SOURCE } from '#lib/config.ts';
	import { generated } from '#lib/generated.ts';
	import script from '#lib/lang/inline.txt?raw';
	import { dressLinks, followLinks, keepLanguage, showNeutral } from '#lib/lang/bar.ts';
	import { DEFAULT } from '#lib/lang/languages.ts';
	import { ownHref } from '#lib/lang/here.ts';
	import { pathOf } from '#lib/lang/links.ts';
	import { tell } from '#lib/lang/neutral.ts';
	import { guidesPath, homePath } from '#lib/lang/paths.ts';
	import { basePath, href } from '#lib/lang/resolve.ts';
	import { theme } from '#lib/theme.svelte.ts';

	let { children }: { children: Snippet } = $props();

	const lang = $derived(page.data.lang);
	const text = $derived(page.data.chrome);
	const offered = $derived(page.data.offered);
	const home = $derived(href(homePath(lang)));
	const guides = $derived(href(guidesPath(lang)));
	const links = $derived(
		[
			{ path: pathOf('features', lang, offered), label: text.features },
			{ path: pathOf('docs', lang, offered), label: text.docs },
			{ path: pathOf('tests', lang, offered), label: text.tests }
		].map(({ path, label }) => ({ href: href(path), label }))
	);
	const brand = $derived(href(pathOf('brand', lang, offered)));
	const fonts = $derived(page.data.fonts ? generated(`fonts/${lang}`) : '');

	/** What the script of the head must know: the site's base, the languages that have this page when it is a neutral one (and where), and on a home page the first picture. It runs once, as the page is read. */
	const told = (() => {
		const { data } = page;
		const offered = data.missing ? data.live.filter((code) => code !== DEFAULT).join(',') : data.lang === DEFAULT ? tell(data.alternates ?? {}, DEFAULT) : '';
		return { base: basePath(), offered, opening: data.stills?.['opening'] ? generated('stills/opening.webp') : '', missing: data.missing ? '1' : '' };
	})();
	const first = `<script ${Object.entries(told).map(([name, value]) => (value || name === 'base' ? `data-${name}="${value}"` : '')).filter(Boolean).join(' ')}>${script}</${'script'}>`;

	const isCurrent = (target: string) => ownHref().startsWith(target.replace(/\/$/, ''));

	afterNavigate(({ type }) => {
		if (type !== 'enter') return;
		showNeutral();
		dressLinks();
	});
</script>

<svelte:head>
	<!-- eslint-disable-next-line svelte/no-at-html-tags -- the script is made by campaign/language.ts, and its hash is in the policy -->
	{@html first}
	<link rel="icon" href={href('/icon.svg')} type="image/svg+xml" />
	{#if fonts}
		<link rel="preload" href={`${fonts}.woff2`} as="font" type="font/woff2" crossorigin="anonymous" />
		<link rel="stylesheet" href={`${fonts}.css`} />
	{/if}
</svelte:head>

<svelte:document {@attach theme.listen} {@attach followLinks} />
<svelte:window onpageshow={keepLanguage} />

{#if page.data.missing}
	{@render children()}
{:else}
<a class="skip" href="#content">{text.skip}</a>

<header>
	<a class="home" href={home}><img src={href('/icon.svg')} alt="" width="26" height="26" /><span>{NAME}</span></a>
	<nav aria-label={text.main}>
		{#each links as link (link.href)}
			<a href={link.href} aria-current={isCurrent(link.href) ? 'page' : undefined}>{link.label}</a>
		{/each}
	</nav>
	<div class="prefs">
		<LanguageMenu label={text.language} />
		<ThemeMenu label={text.theme} names={text.themes} />
	</div>
	<a class="action get" href={`${home}#downloads`}>
		<svg viewBox="0 0 16 16" width="18" height="18" aria-hidden="true"><path d="M8 2v8M4.5 7 8 10.5 11.5 7M3 13.5h10" /></svg>
		<span>{text.download}</span>
	</a>
</header>

<main id="content" tabindex="-1">
	{@render children()}
</main>

<Motto motto={text.motto} story={text.story} link={isCurrent(brand) ? undefined : { href: brand, label: text.brandStory }} />

<footer>
	<p class="logo"><img src={href('/icon.svg')} alt="" width="44" height="44" />{NAME}</p>
	<nav aria-label={text.more}>
		{#each links as link (link.href)}<a href={link.href}>{link.label}</a>{/each}
		{#if offered.guides}<a href={guides}>{text.guides}</a>{/if}
		<a href={href(page.data.linux)}>{text.linux}</a>
		<a href={brand}>{text.brand}</a>
		{#if page.data.legal}<a href={href(page.data.legal)}>{text.legalNotice}</a>{/if}
		{#if SOURCE.url}<a href={SOURCE.url}>{text.source}</a>{/if}
		<a href={href('/licences.txt')}>{text.thirdParty}</a>
	</nav>
	<nav aria-label={text.languages} class="languages"><LanguageList /></nav>
	<p>{text.legal}</p>
	<p>
		{text.licence[0]} <a href={SOURCE.file('LICENSE') ?? LICENCE_URL}>{text.licence[1]}</a>.
		{#if SOURCE.open}<a href={SOURCE.file('TRADEMARKS.md')}>{text.reserved}</a>{:else}{text.reserved} {text.sourceSoon ?? 'The source code will be published with the first version.'}{/if}
	</p>
</footer>
{/if}

<style>
	.skip {
		position: absolute;
		left: var(--gutter);
		top: -4rem;
		z-index: 12;
		padding: 0.5rem 1rem;
		border-radius: 99px;
		background: var(--ink);
		color: var(--ground);
	}

	.skip:focus {
		top: 0.5rem;
	}

	header {
		position: sticky;
		top: 0;
		z-index: 10;
		display: flex;
		align-items: center;
		gap: clamp(1rem, 2.4vw, 2rem);
		height: var(--bar);
		margin-bottom: calc(-1 * var(--bar));
		padding-inline: max(var(--gutter), (100% - var(--wide)) / 2);
		background: var(--under-bar, var(--ground));
		font-size: 0.9375rem;
	}

	@media (prefers-reduced-motion: no-preference) {
		header {
			transition: translate 0.28s cubic-bezier(0.3, 0, 0.2, 1);
		}
	}

	/* Someone who uses the bar, with the keyboard or a menu, keeps it. */
	header:global([data-away]):not(:focus-within, :has(:popover-open)) {
		translate: 0 -100%;
	}

	header:has(:global(~ main > .journey)) {
		background: var(--under-bar, var(--stage));
	}

	header ~ main {
		padding-top: var(--bar);
	}

	.home {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		margin-inline-end: auto;
		color: var(--ink);
		font-size: 1.1875rem;
		font-weight: 700;
		letter-spacing: -0.02em;
		text-decoration: none;
	}

	footer nav {
		flex-wrap: wrap;
	}

	.get svg {
		display: none;
		fill: none;
		stroke: currentColor;
		stroke-width: 1.8;
		stroke-linecap: round;
		stroke-linejoin: round;
	}

	.prefs {
		display: flex;
		align-items: center;
		gap: 0.25rem;
	}

	.languages {
		display: block;
	}

	nav {
		display: flex;
		gap: clamp(1rem, 2.4vw, 2rem);
	}

	nav a {
		color: var(--ink-2);
		text-decoration: none;
	}

	nav a:hover,
	nav a[aria-current] {
		color: var(--ink);
	}

	main {
		display: block;
	}

	main:focus {
		outline: none;
	}

	footer {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: 1.125rem;
		padding: 3.5rem max(var(--gutter), (100% - var(--wide)) / 2) 4rem;
		background: var(--mist);
		color: var(--ink-2);
		font-size: 0.875rem;
	}

	footer p {
		max-width: 78ch;
	}

	footer a {
		color: inherit;
	}

	.logo {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		margin-bottom: 0.5rem;
		color: var(--ink);
		font-size: min(1.875rem, 11vw);
		font-weight: 700;
		letter-spacing: -0.025em;
	}

	@media (max-width: 44rem) {
		header nav {
			display: none;
		}
	}

	@media (max-width: 54rem) {
		header {
			gap: 0.75rem;
		}

		header nav {
			gap: 0.875rem;
		}

		.prefs {
			gap: 0;
		}
	}

	@media (max-width: 26rem) {
		header {
			gap: 0.375rem;
			padding-inline: 0.75rem;
		}

		.home {
			gap: 0.375rem;
			font-size: 1.0625rem;
		}
	}

	/* Where the links or the preferences need the room, the word of the button leaves, out of sight but not out of reach of a screen reader. */
	@media (max-width: 32rem), (44rem < width <= 49rem) {
		.get {
			flex: none;
			width: min(2.5rem, 44px);
			height: min(2.5rem, 44px);
			padding: 0;
		}

		.get svg {
			display: block;
		}

		.get span {
			position: absolute;
			width: 1px;
			height: 1px;
			overflow: hidden;
			clip-path: inset(50%);
			white-space: nowrap;
		}
	}

	@media (44rem < width <= 49rem) {
		header nav {
			gap: 0.5rem;
		}
	}

	/* The mark alone: its name is in the first words of the page. */
	@media (max-width: 23rem) {
		.home span {
			position: absolute;
			width: 1px;
			height: 1px;
			overflow: hidden;
			clip-path: inset(50%);
			white-space: nowrap;
		}
	}
</style>
