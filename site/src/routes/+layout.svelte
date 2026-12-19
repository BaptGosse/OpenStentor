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
	import { SOURCE } from '#lib/config.ts';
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
	const licence = $derived(href(pathOf('licence', lang, offered)));
	const at = (name: string) => href(pathOf(name, lang, offered));
	/** The links of the footer, in four groups: the application, its help, the project, and what the law and the licences say. */
	const groups = $derived([
		{ title: text.footer.app, links: [{ href: at('features'), label: text.features }, { href: at('tour'), label: text.tour }, { href: at('downloads'), label: text.download }] },
		{
			title: text.footer.docs,
			links: [{ href: at('docs'), label: text.docs }, ...(offered.guides ? [{ href: guides, label: text.guides }] : []), { href: href(page.data.linux), label: text.linux }]
		},
		{ title: text.footer.project, links: [...(SOURCE.url ? [{ href: SOURCE.url, label: text.source }] : []), { href: at('tests'), label: text.tests }, { href: brand, label: text.brand }] },
		{
			title: text.footer.legal,
			links: [{ href: licence, label: text.licencePage }, { href: at('credits'), label: text.thirdParty }, ...(page.data.legal ? [{ href: href(page.data.legal), label: text.legalNotice }] : [])]
		}
	]);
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
	<div class="top">
		<p class="logo"><img src={href('/icon.svg')} alt="" width="40" height="40" />{NAME}</p>
		<nav aria-label={text.more} class="groups">
			{#each groups as group (group.title)}
				<div>
					<h2>{group.title}</h2>
					<ul>
						{#each group.links as link (link.href)}<li><a href={link.href}>{link.label}</a></li>{/each}
					</ul>
				</div>
			{/each}
		</nav>
	</div>
	<nav aria-label={text.languages} class="languages"><LanguageList /></nav>
	<div class="fine">
		<p>{text.legal}</p>
		<p>
			{text.licence[0]} <a href={licence}>{text.licence[1]}</a>.
			{#if SOURCE.open}<a href={SOURCE.file('TRADEMARKS.md')}>{text.reserved}</a>{:else}{text.reserved} {text.sourceSoon ?? 'The source code will be published with the first version.'}{/if}
		</p>
	</div>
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
		padding: clamp(3rem, 6vw, 4.5rem) max(var(--gutter), (100% - var(--wide)) / 2) 3.5rem;
		background: var(--mist);
		color: var(--ink-2);
		font-size: 0.9375rem;
	}

	footer a {
		color: inherit;
	}

	.top {
		display: grid;
		grid-template-columns: minmax(0, 1fr) minmax(0, 3.2fr);
		gap: 2.5rem clamp(2rem, 4vw, 4rem);
		align-items: start;
	}

	.logo {
		display: flex;
		align-items: center;
		gap: 0.625rem;
		color: var(--ink);
		font-size: 1.5rem;
		font-weight: 700;
		letter-spacing: -0.025em;
		line-height: 1;
	}

	.groups {
		display: grid;
		grid-template-columns: repeat(4, minmax(0, 1fr));
		gap: 2rem clamp(1.25rem, 2.4vw, 2.5rem);
	}

	.groups h2 {
		margin-bottom: 0.875rem;
		color: var(--ink);
		font-size: 0.9375rem;
		font-weight: 600;
		letter-spacing: 0;
		line-height: 1.3;
	}

	.groups ul {
		display: grid;
		gap: 0.625rem;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.groups a {
		display: inline-block;
		line-height: 1.35;
		text-wrap: pretty;
	}

	.groups a:hover {
		color: var(--ink);
		text-decoration: underline;
	}

	.languages {
		display: block;
		margin-top: clamp(2.5rem, 5vw, 3.5rem);
		padding-block: 1rem;
		border-block: 1px solid var(--line);
		font-size: 0.875rem;
	}

	.languages :global(ul) {
		gap: 0 1.125rem;
	}

	.languages :global(a) {
		gap: 0.4375rem;
		color: var(--ink-2);
		text-decoration: none;
	}

	.languages :global(.flag) {
		width: 1.125rem;
	}

	.languages :global(a:hover) {
		color: var(--ink);
		text-decoration: underline;
	}

	.languages :global(a[aria-current]) {
		color: var(--ink);
	}

	.fine {
		display: grid;
		gap: 0.75rem;
		margin-top: 1.5rem;
		font-size: 0.8125rem;
		line-height: 1.6;
	}

	.fine p {
		max-width: 80ch;
	}

	@media (max-width: 60rem) {
		.top {
			grid-template-columns: minmax(0, 1fr);
		}
	}

	@media (max-width: 40rem) {
		.groups {
			grid-template-columns: repeat(2, minmax(0, 1fr));
			gap: 2rem 1.25rem;
		}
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
